#include "save.h"

#include <psp2/io/fcntl.h>
#include <psp2/io/stat.h>
#include <string.h>

#define VITA_SAVE_MAGIC   0x4D4E3256u /* 'MN2V' */
#define VITA_SAVE_VERSION 1u
#define VITA_SAVE_DIR     "ux0:data/mn-adv"
#define VITA_SAVE_PATH    "ux0:data/mn-adv/save.bin"

typedef struct {
    uint32_t magic;
    uint32_t version;
    int32_t locale;
    uint32_t node_id;
    uint32_t checksum;
} VitaSaveData;

static uint32_t calc_checksum(const VitaSaveData *d) {
    return (d->magic ^ 0x69699696u) + (d->version * 31u) +
           ((uint32_t)d->locale * 131u) + (d->node_id * 17u);
}

int save_init(void) {
    sceIoMkdir(VITA_SAVE_DIR, 0777);
    return 0;
}

int save_has_data(void) {
    int loc = 0;
    uint32_t node = 0;
    return save_read(&loc, &node) == 0;
}

int save_write(int locale, uint32_t node_id) {
    VitaSaveData d;
    d.magic = VITA_SAVE_MAGIC;
    d.version = VITA_SAVE_VERSION;
    d.locale = (int32_t)locale;
    d.node_id = node_id;
    d.checksum = calc_checksum(&d);

    SceUID fd = sceIoOpen(VITA_SAVE_PATH, SCE_O_WRONLY | SCE_O_CREAT | SCE_O_TRUNC, 0777);
    if (fd < 0) return -1;
    int wr = sceIoWrite(fd, &d, sizeof(d));
    sceIoClose(fd);
    return (wr == (int)sizeof(d)) ? 0 : -1;
}

int save_read(int *out_locale, uint32_t *out_node_id) {
    SceUID fd = sceIoOpen(VITA_SAVE_PATH, SCE_O_RDONLY, 0);
    if (fd < 0) return -1;
    VitaSaveData d;
    memset(&d, 0, sizeof(d));
    int rd = sceIoRead(fd, &d, sizeof(d));
    sceIoClose(fd);
    if (rd != (int)sizeof(d)) return -1;
    if (d.magic != VITA_SAVE_MAGIC || d.version != VITA_SAVE_VERSION) return -1;
    if (d.checksum != calc_checksum(&d)) return -1;
    if (out_locale) *out_locale = (int)d.locale;
    if (out_node_id) *out_node_id = d.node_id;
    return 0;
}
