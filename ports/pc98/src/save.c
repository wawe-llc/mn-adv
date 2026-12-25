#include "save.h"

#include <stdio.h>
#include <string.h>

#define PC98_SAVE_MAGIC 0x4D4E3938UL /* 'MN98' */
#define PC98_SAVE_VER   1UL
#define PC98_SAVE_PATH  "SAVE.BIN"

typedef struct {
    u32 magic;
    u32 ver;
    u32 locale;
    u32 node_id;
    u32 sum;
} Pc98SaveData;

static u32 calc_sum(const Pc98SaveData *d) {
    return (d->magic ^ 0x5A3C9617UL) + (d->ver * 31UL) + (d->locale * 131UL) + (d->node_id * 17UL);
}

int save_has_data(void) {
    int loc = 0; u32 nid = 0;
    return save_read(&loc, &nid) == 0;
}

int save_write(int locale, u32 node_id) {
    Pc98SaveData d;
    FILE *fp;
    size_t wr;
    d.magic = PC98_SAVE_MAGIC;
    d.ver = PC98_SAVE_VER;
    d.locale = (u32)locale;
    d.node_id = node_id;
    d.sum = calc_sum(&d);
    fp = fopen(PC98_SAVE_PATH, "wb");
    if (!fp) return -1;
    wr = fwrite(&d, 1, sizeof(d), fp);
    fclose(fp);
    return (wr == sizeof(d)) ? 0 : -1;
}

int save_read(int *out_locale, u32 *out_node_id) {
    FILE *fp = fopen(PC98_SAVE_PATH, "rb");
    Pc98SaveData d;
    size_t rd;
    if (!fp) return -1;
    memset(&d, 0, sizeof(d));
    rd = fread(&d, 1, sizeof(d), fp);
    fclose(fp);
    if (rd != sizeof(d) || d.magic != PC98_SAVE_MAGIC || d.ver != PC98_SAVE_VER) return -1;
    if (d.sum != calc_sum(&d)) return -1;
    if (out_locale) *out_locale = (int)d.locale;
    if (out_node_id) *out_node_id = d.node_id;
    return 0;
}
