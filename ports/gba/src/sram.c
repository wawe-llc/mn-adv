#include "sram.h"
#include "gba_hw.h"

/* Standard GBA SRAM detection signature embedded in ROM */
__attribute__((used, aligned(4), section(".rodata.sram_id")))
const char g_gba_sram_id[12] = "SRAM_V113\0\0";

typedef struct {
    char magic[4];
    uint32_t version;
    uint32_t locale;
    uint32_t node_id;
    uint32_t checksum;
} GbaSaveRecord;

static uint32_t calc_chk(const GbaSaveRecord *r) {
    return (r->version ^ 0xA55A1234u) + (r->locale * 131u) + (r->node_id * 65599u);
}

static void sram_read_bytes(uint8_t *dst, uint32_t len) {
    volatile uint8_t *src = GBA_SRAM;
    for (uint32_t i = 0; i < len; i++) {
        dst[i] = src[i];
    }
}

static void sram_write_bytes(const uint8_t *src, uint32_t len) {
    volatile uint8_t *dst = GBA_SRAM;
    for (uint32_t i = 0; i < len; i++) {
        dst[i] = src[i];
    }
}

int sram_has_save(void) {
    uint32_t loc = 0, nid = 0;
    return sram_load(&loc, &nid) == 0;
}

int sram_save(uint32_t locale, uint32_t node_id) {
    if (g_gba_sram_id[0] != 'S') return -1;
    GbaSaveRecord rec;
    rec.magic[0] = 'M';
    rec.magic[1] = 'C';
    rec.magic[2] = '2';
    rec.magic[3] = 'V';
    rec.version = 1;
    rec.locale = locale;
    rec.node_id = node_id;
    rec.checksum = calc_chk(&rec);

    sram_write_bytes((const uint8_t *)&rec, sizeof(rec));

    GbaSaveRecord verify;
    sram_read_bytes((uint8_t *)&verify, sizeof(verify));
    if (verify.magic[0] != 'M' || verify.magic[1] != 'C' ||
        verify.magic[2] != '2' || verify.magic[3] != 'V' ||
        verify.checksum != rec.checksum) {
        return -1;
    }
    return 0;
}

int sram_load(uint32_t *out_locale, uint32_t *out_node_id) {
    GbaSaveRecord rec;
    sram_read_bytes((uint8_t *)&rec, sizeof(rec));
    if (rec.magic[0] != 'M' || rec.magic[1] != 'C' ||
        rec.magic[2] != '2' || rec.magic[3] != 'V' ||
        rec.version != 1) {
        return -1;
    }
    if (rec.checksum != calc_chk(&rec)) {
        return -1;
    }
    if (out_locale) *out_locale = rec.locale;
    if (out_node_id) *out_node_id = rec.node_id;
    return 0;
}
