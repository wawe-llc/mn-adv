#include "save.h"
#include <libdragon.h>
#include <string.h>

#define MNADV_SAVE_MAGIC   0x4D43324Eu /* 'MC2N' */
#define MNADV_SAVE_VERSION 1u

typedef struct {
    uint32_t magic;
    uint32_t version;
    uint32_t locale;
    uint32_t node_id;
    uint32_t checksum;
    uint32_t reserved[3];
} Mc2N64Save;

static int g_sram_ok = 0;
static Mc2N64Save g_save_buf __attribute__((aligned(16)));

static uint32_t calc_checksum(const Mc2N64Save *s) {
    uint32_t h = s->magic ^ (s->version * 0x9E3779B1u) ^ (s->locale * 0x85EBCA77u) ^ (s->node_id * 0xC2B2AE3Du);
    return h ^ 0xA55AA55Au;
}

void save_init(void) {
    /* Probe Joybus EEPROM first so we never disturb PI save window unnecessarily. */
    eeprom_type_t et = eeprom_present();
    (void)et;
    sram_init();
    int sz = sram_detect();
    g_sram_ok = (sz > 0) ? 1 : 0;
}

int save_read(uint32_t *out_locale, uint32_t *out_node_id) {
    if (!g_sram_ok) return -1;
    memset(&g_save_buf, 0, sizeof(g_save_buf));
    sram_read(&g_save_buf, 0, sizeof(g_save_buf));
    if (g_save_buf.magic != MNADV_SAVE_MAGIC || g_save_buf.version != MNADV_SAVE_VERSION) {
        return -1;
    }
    if (g_save_buf.checksum != calc_checksum(&g_save_buf)) {
        return -1;
    }
    if (g_save_buf.locale > 1 || g_save_buf.node_id >= 4096) {
        return -1;
    }
    if (out_locale) *out_locale = g_save_buf.locale;
    if (out_node_id) *out_node_id = g_save_buf.node_id;
    return 0;
}

bool save_has_data(void) {
    return save_read(NULL, NULL) == 0;
}

int save_write(uint32_t locale, uint32_t node_id) {
    if (!g_sram_ok) return -1;
    memset(&g_save_buf, 0, sizeof(g_save_buf));
    g_save_buf.magic = MNADV_SAVE_MAGIC;
    g_save_buf.version = MNADV_SAVE_VERSION;
    g_save_buf.locale = locale;
    g_save_buf.node_id = node_id;
    g_save_buf.checksum = calc_checksum(&g_save_buf);
    sram_write(&g_save_buf, 0, sizeof(g_save_buf));
    return 0;
}
