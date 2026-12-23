#include "mc.h"
#include <libmc.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>

#define MC_DIR_PATH  "/MC2FREE"
#define MC_SAVE_PATH "/MC2FREE/save.bin"

static int g_mc_ready = 0;
static int g_ram_has_save = 0;
static Ps2SaveData g_ram_save;

void mc_init_system(void) {
    if (mcInit(MC_TYPE_MC) >= 0) {
        g_mc_ready = 1;
        int type = 0, free_blocks = 0, fmt = 0, ret = 0;
        mcGetInfo(0, 0, &type, &free_blocks, &fmt);
        mcSync(0, NULL, &ret);
        printf("mc: mcGetInfo ret=%d type=%d free=%d fmt=%d\n", ret, type, free_blocks, fmt);
    } else {
        printf("mc: mcInit failed, using RAM fallback\n");
    }
}

int mc_has_save(void) {
    if (g_mc_ready) {
        int ret = 0;
        mcOpen(0, 0, MC_SAVE_PATH, O_RDONLY);
        mcSync(0, NULL, &ret);
        if (ret >= 0) {
            int fhandle = ret;
            mcClose(fhandle);
            mcSync(0, NULL, &ret);
            return 1;
        }
    }
    return g_ram_has_save;
}

int mc_save(uint32_t locale, uint32_t node_id) {
    Ps2SaveData data;
    memcpy(data.magic, "MC2P", 4);
    data.version = 1;
    data.locale = locale;
    data.node_id = node_id;

    /* Always keep in-session backup in case host/emu lacks formatted mc0 */
    g_ram_save = data;
    g_ram_has_save = 1;

    if (!g_mc_ready) return 0;

    int ret = 0;
    mcMkDir(0, 0, MC_DIR_PATH);
    mcSync(0, NULL, &ret);

    mcOpen(0, 0, MC_SAVE_PATH, O_WRONLY | O_CREAT | O_TRUNC);
    mcSync(0, NULL, &ret);
    if (ret < 0) {
        /* Fallback via stdio mc0: */
        FILE *f = fopen("mc0:/MC2FREE/save.bin", "wb");
        if (f) {
            size_t w = fwrite(&data, 1, sizeof(data), f);
            fclose(f);
            if (w == sizeof(data)) return 0;
        }
        printf("mc_save: mcOpen failed (%d), kept session save\n", ret);
        return 0;
    }

    int fd = ret;
    mcWrite(fd, &data, sizeof(data));
    mcSync(0, NULL, &ret);
    int wrote = ret;
    mcClose(fd);
    mcSync(0, NULL, &ret);
    return (wrote == (int)sizeof(data)) ? 0 : -1;
}

int mc_load(uint32_t *out_locale, uint32_t *out_node_id) {
    if (g_mc_ready) {
        int ret = 0;
        mcOpen(0, 0, MC_SAVE_PATH, O_RDONLY);
        mcSync(0, NULL, &ret);
        if (ret >= 0) {
            int fd = ret;
            Ps2SaveData data;
            memset(&data, 0, sizeof(data));
            mcRead(fd, &data, sizeof(data));
            mcSync(0, NULL, &ret);
            int rd = ret;
            mcClose(fd);
            mcSync(0, NULL, &ret);
            if (rd == (int)sizeof(data) && memcmp(data.magic, "MC2P", 4) == 0 && data.version == 1) {
                *out_locale = data.locale;
                *out_node_id = data.node_id;
                return 0;
            }
        }
    }

    if (g_ram_has_save && memcmp(g_ram_save.magic, "MC2P", 4) == 0 && g_ram_save.version == 1) {
        *out_locale = g_ram_save.locale;
        *out_node_id = g_ram_save.node_id;
        return 0;
    }
    return -1;
}
