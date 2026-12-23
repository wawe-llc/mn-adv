#include "bram.h"
#include <eris/bkupmem.h>
#include <string.h>

#define BRAM_MAGIC      0x4D433246u /* "MC2F" */
#define BRAM_VERSION    1u
#define BRAM_SLOT_A     0x4000u
#define BRAM_SLOT_B     0x4200u

typedef struct __attribute__((packed)) {
    uint32_t magic;
    uint32_t version;
    uint32_t locale;
    uint32_t node_id;
    uint32_t crc32;
} BramSaveRecord;

static uint32_t calc_crc32(const uint8_t *data, uint32_t len) {
    uint32_t crc = 0xFFFFFFFFu;
    for (uint32_t i = 0; i < len; i++) {
        crc ^= data[i];
        for (int b = 0; b < 8; b++) {
            uint32_t mask = (uint32_t)(-(int32_t)(crc & 1u));
            crc = (crc >> 1) ^ (0xEDB88320u & mask);
        }
    }
    return ~crc;
}

static int read_slot(uint32_t addr, uint32_t *out_locale, uint32_t *out_node_id) {
    BramSaveRecord rec;
    memset(&rec, 0, sizeof(rec));
    eris_bkupmem_read(0, (uint8_t *)&rec, addr, sizeof(rec));
    if (rec.magic != BRAM_MAGIC || rec.version != BRAM_VERSION) {
        return -1;
    }
    uint32_t want = calc_crc32((const uint8_t *)&rec, sizeof(rec) - sizeof(uint32_t));
    if (rec.crc32 != want) {
        return -1;
    }
    if (out_locale) *out_locale = rec.locale;
    if (out_node_id) *out_node_id = rec.node_id;
    return 0;
}

void bram_init(void) {
    eris_bkupmem_set_access(0, 0);
}

int bram_has_save(void) {
    uint32_t loc = 0, nid = 0;
    return (bram_load(&loc, &nid) == 0) ? 1 : 0;
}

int bram_save(uint32_t locale, uint32_t node_id) {
    BramSaveRecord rec;
    rec.magic = BRAM_MAGIC;
    rec.version = BRAM_VERSION;
    rec.locale = locale;
    rec.node_id = node_id;
    rec.crc32 = calc_crc32((const uint8_t *)&rec, sizeof(rec) - sizeof(uint32_t));

    eris_bkupmem_set_access(1, 0);
    eris_bkupmem_write(0, (uint8_t *)&rec, BRAM_SLOT_A, sizeof(rec));
    eris_bkupmem_write(0, (uint8_t *)&rec, BRAM_SLOT_B, sizeof(rec));
    eris_bkupmem_set_access(0, 0);

    uint32_t chk_loc = 0, chk_nid = 0;
    if (read_slot(BRAM_SLOT_A, &chk_loc, &chk_nid) != 0) {
        return -1;
    }
    return (chk_loc == locale && chk_nid == node_id) ? 0 : -1;
}

int bram_load(uint32_t *out_locale, uint32_t *out_node_id) {
    if (read_slot(BRAM_SLOT_A, out_locale, out_node_id) == 0) {
        return 0;
    }
    return read_slot(BRAM_SLOT_B, out_locale, out_node_id);
}
