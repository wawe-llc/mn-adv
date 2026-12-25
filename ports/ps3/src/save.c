#include "save.h"

#include <stdio.h>
#include <string.h>
#include <sys/stat.h>

#define PS3_SAVE_MAGIC   0x4D4E4133u /* 'MNA3' */
#define PS3_SAVE_VERSION 1u
#define PS3_SAVE_PRIMARY "/dev_hdd0/game/MNADVDEMO/USRDIR/save.bin"
#define PS3_SAVE_FALLBACK "./save.bin"

typedef struct {
    uint32_t magic;
    uint32_t version;
    int32_t locale;
    uint32_t node_id;
    uint32_t checksum;
} Ps3SaveData;

static uint32_t calc_checksum(const Ps3SaveData *d) {
    return (d->magic ^ 0x73D25A1Bu) + (d->version * 31u) +
           ((uint32_t)d->locale * 131u) + (d->node_id * 17u);
}

int save_init(void) {
    mkdir("/dev_hdd0/game/MNADVDEMO", 0777);
    mkdir("/dev_hdd0/game/MNADVDEMO/USRDIR", 0777);
    return 0;
}

int save_has_data(void) {
    int loc = 0; uint32_t node = 0;
    return save_read(&loc, &node) == 0;
}

int save_write(int locale, uint32_t node_id) {
    Ps3SaveData d;
    d.magic = PS3_SAVE_MAGIC;
    d.version = PS3_SAVE_VERSION;
    d.locale = (int32_t)locale;
    d.node_id = node_id;
    d.checksum = calc_checksum(&d);

    FILE *fp = fopen(PS3_SAVE_PRIMARY, "wb");
    if (!fp) fp = fopen(PS3_SAVE_FALLBACK, "wb");
    if (!fp) return -1;
    size_t wr = fwrite(&d, 1, sizeof(d), fp);
    fclose(fp);
    return (wr == sizeof(d)) ? 0 : -1;
}

int save_read(int *out_locale, uint32_t *out_node_id) {
    FILE *fp = fopen(PS3_SAVE_PRIMARY, "rb");
    if (!fp) fp = fopen(PS3_SAVE_FALLBACK, "rb");
    if (!fp) return -1;
    Ps3SaveData d;
    memset(&d, 0, sizeof(d));
    size_t rd = fread(&d, 1, sizeof(d), fp);
    fclose(fp);
    if (rd != sizeof(d)) return -1;
    if (d.magic != PS3_SAVE_MAGIC || d.version != PS3_SAVE_VERSION) return -1;
    if (d.checksum != calc_checksum(&d)) return -1;
    if (out_locale) *out_locale = (int)d.locale;
    if (out_node_id) *out_node_id = d.node_id;
    return 0;
}
