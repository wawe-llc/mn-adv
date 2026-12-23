#include "vmu.h"
#include <dc/maple.h>
#include <dc/maple/vmu.h>
#include <dc/vmu_pkg.h>
#include <kos/fs.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define VMU_SAVE_PATH "/vmu/a1/MNADV_SAVE"

/* 48x32 1-bit VMU LCD badge: simple bordered mountain/wind crest */
static uint8_t g_vmu_lcd[48 * 32 / 8];
/* 32x32 4-bit 16-color palette icon for vmu_pkg_t */
static uint16_t g_vmu_pal[16] = {
    0xF141, /* dark brown-black border */
    0xFFEF, /* parchment cream */
    0xF247, /* MC2 cobalt blue */
    0xFDAA, /* gold highlight */
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
};
static uint8_t g_vmu_icon[512];

static void init_vmu_icons(void) {
    static int inited = 0;
    if (inited) return;
    inited = 1;

    memset(g_vmu_lcd, 0, sizeof(g_vmu_lcd));
    for (int y = 0; y < 32; y++) {
        for (int x = 0; x < 48; x++) {
            int on = (x == 1 || x == 46 || y == 1 || y == 30) ||
                     (x >= 10 && x <= 37 && (y == 10 || y == 21)) ||
                     (y >= 10 && y <= 21 && (x == 10 || x == 37 || x == 23)) ||
                     (y >= 14 && y <= 17 && x >= 15 && x <= 32);
            if (on) {
                int byte_idx = (y * 6) + (x >> 3);
                g_vmu_lcd[byte_idx] |= (uint8_t)(0x80 >> (x & 7));
            }
        }
    }

    for (int y = 0; y < 32; y++) {
        for (int x = 0; x < 32; x += 2) {
            uint8_t p0 = (x < 2 || y < 2 || y >= 30) ? 2 : ((x > 8 && x < 23 && y > 8 && y < 23) ? 3 : 1);
            uint8_t p1 = (x + 1 >= 30 || y < 2 || y >= 30) ? 2 : ((x + 1 > 8 && x + 1 < 23 && y > 8 && y < 23) ? 3 : 1);
            g_vmu_icon[y * 16 + (x >> 1)] = (uint8_t)((p0 << 4) | p1);
        }
    }
}

void vmu_draw_brand_lcd(void) {
    init_vmu_icons();
    maple_device_t *dev = maple_enum_type(0, MAPLE_FUNC_LCD);
    if (dev) {
        vmu_draw_lcd(dev, g_vmu_lcd);
    }
}

int vmu_has_save(void) {
    file_t fd = fs_open(VMU_SAVE_PATH, O_RDONLY | O_META);
    if (fd == FILEHND_INVALID) return 0;
    fs_close(fd);
    return 1;
}

int vmu_save(uint32_t locale, uint32_t node_id) {
    init_vmu_icons();

    DcVmuSave data;
    memcpy(data.magic, "MC2V", 4);
    data.version = 1;
    data.locale = locale;
    data.node_id = node_id;

    vmu_pkg_t pkg;
    memset(&pkg, 0, sizeof(pkg));
    strcpy(pkg.desc_short, "mn-adv Demo");
    strcpy(pkg.desc_long, "Mongolian Wind Stage 1 Save");
    strcpy(pkg.app_id, "MNADV_DC_DEMO");
    pkg.icon_cnt = 1;
    pkg.icon_anim_speed = 0;
    pkg.eyecatch_type = VMUPKG_EC_NONE;
    pkg.data_len = sizeof(data);
    memcpy(pkg.icon_pal, g_vmu_pal, sizeof(g_vmu_pal));
    pkg.icon_data = g_vmu_icon;
    pkg.data = (uint8_t *)&data;

    uint8_t *pkg_out = NULL;
    int pkg_size = 0;
    if (vmu_pkg_build(&pkg, &pkg_out, &pkg_size) != 0 || !pkg_out) {
        return -1;
    }

    fs_unlink(VMU_SAVE_PATH);
    file_t fd = fs_open(VMU_SAVE_PATH, O_WRONLY | O_TRUNC | O_CREAT | O_META);
    if (fd == FILEHND_INVALID) {
        free(pkg_out);
        return -1;
    }
    ssize_t wrote = fs_write(fd, pkg_out, (size_t)pkg_size);
    fs_close(fd);
    free(pkg_out);
    return (wrote == pkg_size) ? 0 : -1;
}

int vmu_load(uint32_t *out_locale, uint32_t *out_node_id) {
    file_t fd = fs_open(VMU_SAVE_PATH, O_RDONLY | O_META);
    if (fd == FILEHND_INVALID) return -1;

    ssize_t fsize = fs_total(fd);
    if (fsize <= 0 || fsize > 65536) {
        fs_close(fd);
        return -1;
    }
    uint8_t *buf = (uint8_t *)malloc((size_t)fsize);
    if (!buf) {
        fs_close(fd);
        return -1;
    }
    ssize_t rd = fs_read(fd, buf, (size_t)fsize);
    fs_close(fd);
    if (rd != fsize) {
        free(buf);
        return -1;
    }

    vmu_pkg_t pkg;
    if (vmu_pkg_parse(buf, (size_t)fsize, &pkg) != 0 || pkg.data_len < (int)sizeof(DcVmuSave)) {
        free(buf);
        return -1;
    }
    DcVmuSave save;
    memcpy(&save, pkg.data, sizeof(save));
    free(buf);

    if (memcmp(save.magic, "MC2V", 4) != 0 || save.version != 1) {
        return -1;
    }
    *out_locale = save.locale;
    *out_node_id = save.node_id;
    return 0;
}
