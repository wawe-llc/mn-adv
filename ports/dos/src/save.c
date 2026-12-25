#include "save.h"

#include <stdio.h>
#include <string.h>

#define DOS_SAVE_MAGIC 0x4D4E4144u /* 'MNAD' */
#define DOS_SAVE_VER   1u
#define DOS_SAVE_PATH  "SAVE.BIN"

typedef struct {
    uint32_t magic;
    uint32_t ver;
    int32_t locale;
    uint32_t node_id;
    uint32_t sum;
} DosSaveData;

static uint32_t calc_sum(const DosSaveData *d) {
    return (d->magic ^ 0x5A3C9617u) + (d->ver * 31u) + ((uint32_t)d->locale * 131u) + (d->node_id * 17u);
}

int save_has_data(void) {
    int loc = 0; uint32_t nid = 0;
    return save_read(&loc, &nid) == 0;
}

int save_write(int locale, uint32_t node_id) {
    DosSaveData d;
    d.magic = DOS_SAVE_MAGIC;
    d.ver = DOS_SAVE_VER;
    d.locale = (int32_t)locale;
    d.node_id = node_id;
    d.sum = calc_sum(&d);
    FILE *fp = fopen(DOS_SAVE_PATH, "wb");
    if (!fp) return -1;
    size_t wr = fwrite(&d, 1, sizeof(d), fp);
    fclose(fp);
    return (wr == sizeof(d)) ? 0 : -1;
}

int save_read(int *out_locale, uint32_t *out_node_id) {
    FILE *fp = fopen(DOS_SAVE_PATH, "rb");
    if (!fp) return -1;
    DosSaveData d;
    memset(&d, 0, sizeof(d));
    size_t rd = fread(&d, 1, sizeof(d), fp);
    fclose(fp);
    if (rd != sizeof(d) || d.magic != DOS_SAVE_MAGIC || d.ver != DOS_SAVE_VER) return -1;
    if (d.sum != calc_sum(&d)) return -1;
    if (out_locale) *out_locale = (int)d.locale;
    if (out_node_id) *out_node_id = d.node_id;
    return 0;
}
