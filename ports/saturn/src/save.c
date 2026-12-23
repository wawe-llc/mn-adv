#include "save.h"

#include <string.h>
#include <yaul.h>

#define SAT_SAVE_MAGIC   0x4D4E3254u /* 'MN2T' */
#define SAT_SAVE_VERSION 1u
#define SAT_SAVE_NAME    "MNADV_SAVE"

typedef struct {
    uint32_t magic;
    uint32_t version;
    int32_t locale;
    uint32_t node_id;
    uint32_t checksum;
} SatSaveData;

static bup_t g_bup;
static int g_bup_ready = 0;

static uint32_t calc_checksum(const SatSaveData *d) {
    return (d->magic ^ 0x5A5AA55Au) + (d->version * 31u) +
           ((uint32_t)d->locale * 131u) + (d->node_id * 17u);
}

int save_init(void) {
    bup_devices_t devs;
    memset(&devs, 0, sizeof(devs));
    bup_init(&g_bup, &devs);
    if ((int)devs.internal.device == BUP_DEVICE_INTERNAL) {
        g_bup_ready = 1;
    }
    return 0;
}

int save_has_data(void) {
    int loc = 0;
    uint32_t node = 0;
    return save_read(&loc, &node) == 0;
}

int save_write(int locale, uint32_t node_id) {
    if (!g_bup_ready) return -1;
    SatSaveData d;
    d.magic = SAT_SAVE_MAGIC;
    d.version = SAT_SAVE_VERSION;
    d.locale = (int32_t)locale;
    d.node_id = node_id;
    d.checksum = calc_checksum(&d);

    bup_directory_t dir;
    memset(&dir, 0, sizeof(dir));
    strncpy(dir.filename, SAT_SAVE_NAME, sizeof(dir.filename) - 1);
    strncpy(dir.comment, "MNADV", sizeof(dir.comment) - 1);
    dir.language = BUP_LANG_JAPANESE;
    dir.data_size = sizeof(d);

    bup_status_t st = bup_write(BUP_DEVICE_INTERNAL, &dir, &d, BUP_WRITE_MODE_OVERWRITE);
    return (st == BUP_OK) ? 0 : -1;
}

int save_read(int *out_locale, uint32_t *out_node_id) {
    if (!g_bup_ready) return -1;
    SatSaveData d;
    memset(&d, 0, sizeof(d));
    bup_status_t st = bup_read(BUP_DEVICE_INTERNAL, SAT_SAVE_NAME, &d);
    if (st != BUP_OK) return -1;
    if (d.magic != SAT_SAVE_MAGIC || d.version != SAT_SAVE_VERSION) return -1;
    if (d.checksum != calc_checksum(&d)) return -1;
    if (out_locale) *out_locale = (int)d.locale;
    if (out_node_id) *out_node_id = d.node_id;
    return 0;
}
