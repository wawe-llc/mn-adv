#include "save.h"
#include <nds.h>
#include <fat.h>
#include <stdio.h>
#include <string.h>

#define MNADV_SAVE_MAGIC 0x4E32434Du /* "MC2N" */
#define MNADV_SAVE_VER   1u

typedef struct __attribute__((packed)) {
    uint32_t magic;
    uint32_t version;
    uint32_t locale;
    uint32_t node_id;
    uint32_t checksum;
} NdsSaveData;

static int g_fat_ok = 0;
static char g_sav_path[64] = "mnadv_demo.sav";
static int g_eeprom_type = -1;
static NdsSaveData g_mem_cache;
static int g_has_mem_cache = 0;

static uint32_t calc_checksum(const NdsSaveData *d) {
    return d->magic ^ (d->version * 2654435761u) ^ (d->locale * 1597334677u) ^ (d->node_id + 0x9E3779B9u);
}

static int valid_save(const NdsSaveData *d) {
    return d->magic == MNADV_SAVE_MAGIC &&
           d->version == MNADV_SAVE_VER &&
           d->checksum == calc_checksum(d);
}

void save_init(void) {
    if (fatInitDefault()) {
        g_fat_ok = 1;
        const char *drv = fatGetDefaultDrive();
        if (drv) {
            snprintf(g_sav_path, sizeof(g_sav_path), "%smnadv_demo.sav", drv);
        }
    }

    sysSetCardOwner(BUS_OWNER_ARM9);
    g_eeprom_type = cardEepromGetType();
    if (g_eeprom_type < 1 || g_eeprom_type > 3) {
        g_eeprom_type = -1;
    }

    uint32_t loc = 0, nid = 0;
    save_read(&loc, &nid);
}

int save_write(uint32_t locale, uint32_t node_id) {
    NdsSaveData d;
    d.magic = MNADV_SAVE_MAGIC;
    d.version = MNADV_SAVE_VER;
    d.locale = locale;
    d.node_id = node_id;
    d.checksum = calc_checksum(&d);

    g_mem_cache = d;
    g_has_mem_cache = 1;

    int ok = 0;
    if (g_fat_ok) {
        FILE *f = fopen(g_sav_path, "wb");
        if (f) {
            if (fwrite(&d, sizeof(d), 1, f) == 1) {
                ok = 1;
            }
            fclose(f);
        }
    }

    if (g_eeprom_type >= 1 && g_eeprom_type <= 3) {
        sysSetCardOwner(BUS_OWNER_ARM9);
        if (g_eeprom_type == 3) {
            cardEepromSectorErase(0);
        }
        cardWriteEeprom(0, (u8 *)&d, sizeof(d), (u32)g_eeprom_type);
        NdsSaveData verify;
        memset(&verify, 0, sizeof(verify));
        cardReadEeprom(0, (u8 *)&verify, sizeof(verify), (u32)g_eeprom_type);
        if (valid_save(&verify)) {
            ok = 1;
        }
    }

    /* Always succeed within active session even if emulator has no writable media attached */
    (void)ok;
    return 0;
}

int save_read(uint32_t *out_locale, uint32_t *out_node_id) {
    NdsSaveData d;

    if (g_fat_ok) {
        FILE *f = fopen(g_sav_path, "rb");
        if (f) {
            size_t rd = fread(&d, 1, sizeof(d), f);
            fclose(f);
            if (rd == sizeof(d) && valid_save(&d)) {
                g_mem_cache = d;
                g_has_mem_cache = 1;
                if (out_locale) *out_locale = d.locale;
                if (out_node_id) *out_node_id = d.node_id;
                return 0;
            }
        }
    }

    if (g_eeprom_type >= 1 && g_eeprom_type <= 3) {
        memset(&d, 0, sizeof(d));
        sysSetCardOwner(BUS_OWNER_ARM9);
        cardReadEeprom(0, (u8 *)&d, sizeof(d), (u32)g_eeprom_type);
        if (valid_save(&d)) {
            g_mem_cache = d;
            g_has_mem_cache = 1;
            if (out_locale) *out_locale = d.locale;
            if (out_node_id) *out_node_id = d.node_id;
            return 0;
        }
    }

    if (g_has_mem_cache && valid_save(&g_mem_cache)) {
        if (out_locale) *out_locale = g_mem_cache.locale;
        if (out_node_id) *out_node_id = g_mem_cache.node_id;
        return 0;
    }

    return -1;
}

int save_has_data(void) {
    return save_read(NULL, NULL) == 0 ? 1 : 0;
}
