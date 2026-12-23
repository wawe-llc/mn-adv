#include "memcard.h"
#include <gccore.h>
#include <ogc/card.h>
#include <malloc.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

#define MNADV_CARD_FILENAME "MNADV_SAVE"

typedef struct {
    char magic[4];
    uint32_t version;
    uint32_t locale;
    uint32_t node_id;
    uint32_t checksum;
} GcCardSave;

static u8 g_card_workarea[CARD_WORKAREA_SIZE] ATTRIBUTE_ALIGN(32);

static uint32_t calc_checksum(const GcCardSave *s) {
    uint32_t h = 2166136261u;
    const uint8_t *p = (const uint8_t *)s;
    for (size_t i = 0; i < sizeof(*s) - sizeof(uint32_t); i++) {
        h ^= p[i];
        h *= 16777619u;
    }
    return h;
}

static int card_mount_slot_a(u32 *out_sector_size) {
    s32 mem_sz = 0, sec_sz = 0;
    for (int tries = 0; tries < 40; tries++) {
        s32 probe = CARD_ProbeEx(CARD_SLOTA, &mem_sz, &sec_sz);
        if (probe == CARD_ERROR_READY) break;
        if (probe != CARD_ERROR_BUSY) {
            return -1;
        }
        usleep(1000);
    }

    s32 err = CARD_Mount(CARD_SLOTA, g_card_workarea, NULL);
    if (err < 0) {
        printf("memcard: CARD_Mount(A) failed (%ld)\n", (long)err);
        return -1;
    }

    u32 sector_size = 0;
    if (CARD_GetSectorSize(CARD_SLOTA, &sector_size) != CARD_ERROR_READY || sector_size == 0) {
        sector_size = (sec_sz > 0) ? (u32)sec_sz : 8192u;
    }
    *out_sector_size = sector_size;
    return 0;
}

void memcard_init(void) {
    CARD_Init("GM2E", "00");
}

int memcard_has_save(void) {
    u32 sector_size = 0;
    if (card_mount_slot_a(&sector_size) != 0) return 0;

    card_file cf;
    s32 err = CARD_Open(CARD_SLOTA, MNADV_CARD_FILENAME, &cf);
    int exists = 0;
    if (err == CARD_ERROR_READY) {
        u8 *buf = (u8 *)memalign(32, sector_size);
        if (buf) {
            memset(buf, 0, sector_size);
            if (CARD_Read(&cf, buf, sector_size, 0) == CARD_ERROR_READY) {
                GcCardSave s;
                memcpy(&s, buf, sizeof(s));
                if (memcmp(s.magic, "MC2G", 4) == 0 && s.version == 1 &&
                    s.checksum == calc_checksum(&s)) {
                    exists = 1;
                }
            }
            free(buf);
        }
        CARD_Close(&cf);
    }
    CARD_Unmount(CARD_SLOTA);
    return exists;
}

int memcard_save(uint32_t locale, uint32_t node_id) {
    u32 sector_size = 0;
    if (card_mount_slot_a(&sector_size) != 0) return -1;

    u8 *buf = (u8 *)memalign(32, sector_size);
    if (!buf) {
        CARD_Unmount(CARD_SLOTA);
        return -1;
    }
    memset(buf, 0, sector_size);

    GcCardSave s;
    memcpy(s.magic, "MC2G", 4);
    s.version = 1;
    s.locale = locale;
    s.node_id = node_id;
    s.checksum = calc_checksum(&s);
    memcpy(buf, &s, sizeof(s));
    DCFlushRange(buf, sector_size);

    card_file cf;
    s32 err = CARD_Open(CARD_SLOTA, MNADV_CARD_FILENAME, &cf);
    if (err == CARD_ERROR_NOFILE) {
        err = CARD_Create(CARD_SLOTA, MNADV_CARD_FILENAME, sector_size, &cf);
    } else if (err == CARD_ERROR_READY && (u32)cf.len < sector_size) {
        CARD_Close(&cf);
        CARD_Delete(CARD_SLOTA, MNADV_CARD_FILENAME);
        err = CARD_Create(CARD_SLOTA, MNADV_CARD_FILENAME, sector_size, &cf);
    }

    int ok = -1;
    if (err == CARD_ERROR_READY) {
        s32 werr = CARD_Write(&cf, buf, sector_size, 0);
        CARD_Close(&cf);
        if (werr == CARD_ERROR_READY) {
            ok = 0;
        } else {
            printf("memcard: CARD_Write failed (%ld)\n", (long)werr);
        }
    } else {
        printf("memcard: CARD_Open/Create failed (%ld)\n", (long)err);
    }

    free(buf);
    CARD_Unmount(CARD_SLOTA);
    return ok;
}

int memcard_load(uint32_t *out_locale, uint32_t *out_node_id) {
    u32 sector_size = 0;
    if (card_mount_slot_a(&sector_size) != 0) return -1;

    card_file cf;
    if (CARD_Open(CARD_SLOTA, MNADV_CARD_FILENAME, &cf) != CARD_ERROR_READY) {
        CARD_Unmount(CARD_SLOTA);
        return -1;
    }

    u8 *buf = (u8 *)memalign(32, sector_size);
    if (!buf) {
        CARD_Close(&cf);
        CARD_Unmount(CARD_SLOTA);
        return -1;
    }
    memset(buf, 0, sector_size);
    s32 rerr = CARD_Read(&cf, buf, sector_size, 0);
    CARD_Close(&cf);
    CARD_Unmount(CARD_SLOTA);

    if (rerr != CARD_ERROR_READY) {
        free(buf);
        return -1;
    }

    GcCardSave s;
    memcpy(&s, buf, sizeof(s));
    free(buf);

    if (memcmp(s.magic, "MC2G", 4) != 0 || s.version != 1 || s.checksum != calc_checksum(&s)) {
        return -1;
    }

    *out_locale = s.locale;
    *out_node_id = s.node_id;
    return 0;
}
