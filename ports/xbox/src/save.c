#include "save.h"

#include <stdio.h>
#include <string.h>
#include <windows.h>

#define XBOX_SAVE_MAGIC   0x4D4E4158u /* 'MNAX' */
#define XBOX_SAVE_VERSION 1u
#define XBOX_SAVE_DIR     "E:\\UDATA\\4D4E4144"
#define XBOX_SAVE_PRIMARY "E:\\UDATA\\4D4E4144\\save.bin"

typedef struct {
    uint32_t magic;
    uint32_t version;
    int32_t locale;
    uint32_t node_id;
    uint32_t checksum;
} XboxSaveData;

static uint32_t calc_checksum(const XboxSaveData *d) {
    return (d->magic ^ 0x51A8C32Fu) + (d->version * 31u) +
           ((uint32_t)d->locale * 131u) + (d->node_id * 17u);
}

int save_init(void) {
    CreateDirectoryA("E:\\UDATA", NULL);
    CreateDirectoryA(XBOX_SAVE_DIR, NULL);
    return 0;
}

int save_has_data(void) {
    int loc = 0; uint32_t node = 0;
    return save_read(&loc, &node) == 0;
}

int save_write(int locale, uint32_t node_id) {
    XboxSaveData d;
    d.magic = XBOX_SAVE_MAGIC;
    d.version = XBOX_SAVE_VERSION;
    d.locale = (int32_t)locale;
    d.node_id = node_id;
    d.checksum = calc_checksum(&d);

    FILE *fp = fopen(XBOX_SAVE_PRIMARY, "wb");
    if (!fp) return -1;
    size_t wr = fwrite(&d, 1, sizeof(d), fp);
    fclose(fp);
    return (wr == sizeof(d)) ? 0 : -1;
}

int save_read(int *out_locale, uint32_t *out_node_id) {
    FILE *fp = fopen(XBOX_SAVE_PRIMARY, "rb");
    if (!fp) return -1;
    XboxSaveData d;
    memset(&d, 0, sizeof(d));
    size_t rd = fread(&d, 1, sizeof(d), fp);
    fclose(fp);
    if (rd != sizeof(d)) return -1;
    if (d.magic != XBOX_SAVE_MAGIC || d.version != XBOX_SAVE_VERSION) return -1;
    if (d.checksum != calc_checksum(&d)) return -1;
    if (out_locale) *out_locale = (int)d.locale;
    if (out_node_id) *out_node_id = d.node_id;
    return 0;
}
