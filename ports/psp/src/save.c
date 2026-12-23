#include "save.h"
#include "paths.h"
#include <pspkernel.h>
#include <string.h>

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t version;
    uint32_t locale;
    uint32_t node_id;
    uint32_t checksum;
} PspSaveData;

static uint32_t calc_checksum(const PspSaveData *d) {
    return (d->version * 0x9E3779B9u) ^ (d->locale * 0x85EBCA6Bu) ^ (d->node_id * 0xC2B2AE35u) ^ 0x4D433250u;
}

int psp_save_exists(void) {
    uint32_t loc = 0, nid = 0;
    return psp_save_read(&loc, &nid) == 0 ? 1 : 0;
}

int psp_save_write(uint32_t locale, uint32_t node_id) {
    sceIoMkdir(MNADV_SAVE_DIR_PSP, 0777);
    sceIoMkdir(MNADV_SAVE_DIR_DATA, 0777);
    sceIoMkdir(MNADV_SAVE_DIR_GAME, 0777);

    PspSaveData d;
    memcpy(d.magic, "MC2S", 4);
    d.version = 1;
    d.locale = locale;
    d.node_id = node_id;
    d.checksum = calc_checksum(&d);

    SceUID fd = sceIoOpen(MNADV_SAVE_FILE, PSP_O_WRONLY | PSP_O_CREAT | PSP_O_TRUNC, 0777);
    if (fd < 0) return -1;
    int wr = sceIoWrite(fd, &d, sizeof(d));
    sceIoClose(fd);
    return (wr == (int)sizeof(d)) ? 0 : -1;
}

int psp_save_read(uint32_t *out_locale, uint32_t *out_node_id) {
    SceUID fd = sceIoOpen(MNADV_SAVE_FILE, PSP_O_RDONLY, 0);
    if (fd < 0) return -1;
    PspSaveData d;
    int rd = sceIoRead(fd, &d, sizeof(d));
    sceIoClose(fd);
    if (rd != (int)sizeof(d)) return -1;
    if (memcmp(d.magic, "MC2S", 4) != 0 || d.version != 1) return -1;
    if (d.checksum != calc_checksum(&d)) return -1;
    if (out_locale) *out_locale = d.locale;
    if (out_node_id) *out_node_id = d.node_id;
    return 0;
}
