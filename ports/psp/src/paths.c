#include "paths.h"
#include <pspkernel.h>
#include <stdio.h>
#include <string.h>

static char g_data_prefix[256] = "DATA";

static int file_exists(const char *path) {
    SceUID fd = sceIoOpen(path, PSP_O_RDONLY, 0);
    if (fd >= 0) {
        sceIoClose(fd);
        return 1;
    }
    return 0;
}

void psp_paths_init(const char *argv0) {
    char candidates[5][256];
    int count = 0;

    if (argv0 && argv0[0]) {
        const char *slash1 = strrchr(argv0, '/');
        const char *slash2 = strrchr(argv0, '\\');
        const char *slash = slash1 > slash2 ? slash1 : slash2;
        if (slash) {
            size_t dlen = (size_t)(slash - argv0);
            if (dlen > 0 && dlen < 220) {
                memcpy(candidates[count], argv0, dlen);
                candidates[count][dlen] = '\0';
                strncat(candidates[count], "/DATA", sizeof(candidates[count]) - strlen(candidates[count]) - 1);
                count++;
            }
        }
    }

    snprintf(candidates[count++], 256, "DATA");
    snprintf(candidates[count++], 256, "./DATA");
    snprintf(candidates[count++], 256, "ms0:/PSP/GAME/MC2FREE/DATA");
    snprintf(candidates[count++], 256, "disc0:/PSP_GAME/USRDIR/DATA");

    for (int i = 0; i < count; i++) {
        char probe[300];
        snprintf(probe, sizeof(probe), "%.240s/STORY_JA.BIN", candidates[i]);
        if (file_exists(probe)) {
            snprintf(g_data_prefix, sizeof(g_data_prefix), "%.255s", candidates[i]);
            return;
        }
    }
}

void psp_data_path(char *out, size_t out_sz, const char *rel) {
    if (rel && rel[0] == '/') rel++;
    snprintf(out, out_sz, "%s/%s", g_data_prefix, rel ? rel : "");
}
