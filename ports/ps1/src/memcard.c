#include "memcard.h"
#include <psxapi.h>
#include <sys/fcntl.h>
#include <stdio.h>
#include <string.h>

#define MC_SAVE_PATH    "bu00:MC2FREE"
#define MC_MAGIC        0x4D433250u /* "MC2P" */
#define MC_VERSION      1u
#define MC_BLOCK_BYTES  512u        /* 4 * 128B sectors: SC header + icon + payload */

typedef struct __attribute__((packed)) {
    uint8_t sc_magic[2];        /* 'S', 'C' */
    uint8_t icon_flag;          /* 0x11 = 1 icon frame */
    uint8_t block_count;        /* 1 block = 8 KiB */
    uint8_t title_sjis[64];
    uint8_t reserved[28];
    uint16_t clut[16];
    uint8_t icon[128];
    uint32_t magic;
    uint32_t version;
    uint32_t locale;
    uint32_t node_id;
    uint32_t checksum;
    uint8_t pad[256 - 20];
} McSaveBlock;

static char g_mc_err[48] = "OK";
volatile uint32_t g_mc_dbg[6] = { 0, 0, 0, 0, 0, 0 };

const char *memcard_last_err(void) {
    return g_mc_err;
}

static uint32_t compute_crc(uint32_t locale, uint32_t node_id) {
    return MC_MAGIC ^ (MC_VERSION << 8) ^ (locale * 2654435761u) ^ (node_id * 2246822519u);
}

static void build_mc_header(McSaveBlock *blk) {
    memset(blk, 0, sizeof(*blk));
    blk->sc_magic[0] = 'S';
    blk->sc_magic[1] = 'C';
    blk->icon_flag = 0x11;
    blk->block_count = 1;
    static const uint8_t sjis_title[] = {
        0x82, 0x6C, 0x82, 0x62, 0x82, 0x51, 0x81, 0x40,
        0x82, 0x65, 0x82, 0x92, 0x82, 0x85, 0x82, 0x85
    };
    memcpy(blk->title_sjis, sjis_title, sizeof(sjis_title));

    blk->clut[0] = 0x0000;
    blk->clut[1] = 0x3D25;
    blk->clut[2] = 0x739E;
    blk->clut[3] = 0x18D9;
    for (int y = 0; y < 16; y++) {
        for (int x = 0; x < 16; x += 2) {
            uint8_t c0 = (y == 0 || y == 15 || x == 0) ? 1 : ((y == 1 || y == 14) ? 3 : 2);
            uint8_t c1 = (y == 0 || y == 15 || (x + 1) == 15) ? 1 : ((y == 1 || y == 14) ? 3 : 2);
            blk->icon[y * 8 + (x >> 1)] = (uint8_t)(c0 | (c1 << 4));
        }
    }
}

void memcard_init(void) {
    InitCARD(1);
    StartCARD();
    _bu_init();
}

int memcard_has_save(void) {
    uint32_t loc = 0, nid = 0;
    return (memcard_load(&loc, &nid) == 0) ? 1 : 0;
}

int memcard_save(uint32_t locale, uint32_t node_id) {
    g_mc_dbg[0] = 1;
    McSaveBlock blk;
    build_mc_header(&blk);
    blk.magic = MC_MAGIC;
    blk.version = MC_VERSION;
    blk.locale = locale;
    blk.node_id = node_id;
    blk.checksum = compute_crc(locale, node_id);

    int fd = open(MC_SAVE_PATH, FWRITE);
    g_mc_dbg[1] = (uint32_t)fd;
    if (fd < 0) {
        fd = open(MC_SAVE_PATH, FCREATE | FNBLOCKS(1));
        g_mc_dbg[2] = (uint32_t)fd;
        if (fd >= 0) {
            close(fd);
            fd = open(MC_SAVE_PATH, FWRITE);
            g_mc_dbg[3] = (uint32_t)fd;
        }
    }
    if (fd < 0) {
        snprintf(g_mc_err, sizeof(g_mc_err), "MC open err");
        g_mc_dbg[0] = 2;
        return -1;
    }

    int wr = write(fd, &blk, MC_BLOCK_BYTES);
    g_mc_dbg[4] = (uint32_t)wr;
    close(fd);
    if (wr != (int)MC_BLOCK_BYTES) {
        snprintf(g_mc_err, sizeof(g_mc_err), "MC write err %d", wr);
        g_mc_dbg[0] = 3;
        return -1;
    }
    g_mc_dbg[0] = 99;
    snprintf(g_mc_err, sizeof(g_mc_err), "OK");
    return 0;
}

int memcard_load(uint32_t *out_locale, uint32_t *out_node_id) {
    int fd = open(MC_SAVE_PATH, FREAD);
    if (fd < 0) {
        return -1;
    }
    McSaveBlock blk;
    memset(&blk, 0, sizeof(blk));
    int rd = read(fd, &blk, MC_BLOCK_BYTES);
    close(fd);
    if (rd != (int)MC_BLOCK_BYTES) {
        return -1;
    }
    if (blk.magic != MC_MAGIC || blk.version != MC_VERSION) {
        return -1;
    }
    if (blk.checksum != compute_crc(blk.locale, blk.node_id)) {
        return -1;
    }
    if (out_locale) *out_locale = blk.locale;
    if (out_node_id) *out_node_id = blk.node_id;
    return 0;
}
