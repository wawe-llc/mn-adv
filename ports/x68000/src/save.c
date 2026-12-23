#include "save.h"
#include <x68k/dos.h>
#include <stdio.h>
#include <string.h>

#define SAVE_PATH "MNADVSAV.DAT"

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t version;
    uint32_t locale;
    uint32_t node_id;
    uint32_t crc32;
} Mc2SaveRecord;

static uint32_t crc32_calc(const void *data, size_t len) {
    const uint8_t *p = (const uint8_t *)data;
    uint32_t crc = 0xFFFFFFFFu;
    for (size_t i = 0; i < len; i++) {
        crc ^= p[i];
        for (int b = 0; b < 8; b++) {
            uint32_t mask = (uint32_t)(-(int32_t)(crc & 1u));
            crc = (crc >> 1) ^ (0xEDB88320u & mask);
        }
    }
    return ~crc;
}

int save_has_valid(void) {
    uint32_t loc = 0, nid = 0;
    return save_read(&loc, &nid) == 0;
}

int save_write(uint32_t locale, uint32_t node_id) {
    Mc2SaveRecord rec;
    memcpy(rec.magic, "MC2X", 4);
    rec.version = 1;
    rec.locale = locale;
    rec.node_id = node_id;
    rec.crc32 = crc32_calc(&rec, sizeof(rec) - sizeof(uint32_t));

    FILE *f = fopen(SAVE_PATH, "wb");
    if (!f) return -1;
    size_t wr = fwrite(&rec, sizeof(rec), 1, f);
    fflush(f);
    fclose(f);
    _dos_fflush();
    return (wr == 1) ? 0 : -1;
}

int save_read(uint32_t *out_locale, uint32_t *out_node_id) {
    FILE *f = fopen(SAVE_PATH, "rb");
    if (!f) return -1;
    Mc2SaveRecord rec;
    size_t rd = fread(&rec, sizeof(rec), 1, f);
    fclose(f);
    if (rd != 1) return -1;
    if (memcmp(rec.magic, "MC2X", 4) != 0 || rec.version != 1) return -1;
    uint32_t expect = crc32_calc(&rec, sizeof(rec) - sizeof(uint32_t));
    if (rec.crc32 != expect) return -1;
    if (out_locale) *out_locale = rec.locale;
    if (out_node_id) *out_node_id = rec.node_id;
    return 0;
}
