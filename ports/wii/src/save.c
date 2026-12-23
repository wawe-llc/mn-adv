#include "save.h"
#include "wii_fs.h"

#include <stdio.h>
#include <string.h>

#define WII_SAVE_MAGIC   0x4D4E3257u /* 'MN2W' */
#define WII_SAVE_VERSION 1u

typedef struct {
    uint32_t magic;
    uint32_t version;
    int32_t locale;
    uint32_t node_id;
    uint32_t checksum;
} WiiSaveData;

static uint32_t calc_checksum(const WiiSaveData *d) {
    return (d->magic ^ 0xA55A5AA5u) + (d->version * 31u) +
           ((uint32_t)d->locale * 131u) + (d->node_id * 17u);
}

int save_init(void) {
    return 0;
}

int save_has_data(void) {
    int loc = 0;
    uint32_t node = 0;
    return save_read(&loc, &node) == 0;
}

int save_write(int locale, uint32_t node_id) {
    WiiSaveData d;
    d.magic = WII_SAVE_MAGIC;
    d.version = WII_SAVE_VERSION;
    d.locale = (int32_t)locale;
    d.node_id = node_id;
    d.checksum = calc_checksum(&d);

    FILE *fp = fopen(wii_fs_save_path(), "wb");
    if (!fp) return -1;
    size_t n = fwrite(&d, 1, sizeof(d), fp);
    fclose(fp);
    return (n == sizeof(d)) ? 0 : -1;
}

int save_read(int *out_locale, uint32_t *out_node_id) {
    FILE *fp = fopen(wii_fs_save_path(), "rb");
    if (!fp) return -1;
    WiiSaveData d;
    memset(&d, 0, sizeof(d));
    size_t n = fread(&d, 1, sizeof(d), fp);
    fclose(fp);
    if (n != sizeof(d)) return -1;
    if (d.magic != WII_SAVE_MAGIC || d.version != WII_SAVE_VERSION) return -1;
    if (d.checksum != calc_checksum(&d)) return -1;
    if (out_locale) *out_locale = (int)d.locale;
    if (out_node_id) *out_node_id = d.node_id;
    return 0;
}
