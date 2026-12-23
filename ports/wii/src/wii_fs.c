#include "wii_fs.h"

#include <fat.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>

static char g_data_root[128] = "sd:/apps/mn-adv/DATA";
static char g_save_path[160] = "sd:/apps/mn-adv/mnadv_save.bin";

static int dir_has_story(const char *dir) {
    char probe[192];
    snprintf(probe, sizeof(probe), "%s/STORY_JA.BIN", dir);
    struct stat st;
    return stat(probe, &st) == 0 && st.st_size > 0;
}

int wii_fs_init(void) {
    fatInitDefault();

    const char *candidates[] = {
        "sd:/apps/mn-adv/DATA",
        "usb:/apps/mn-adv/DATA",
        "/apps/mn-adv/DATA",
        "sd:/mn-adv/DATA",
        "usb:/mn-adv/DATA",
        "DATA",
        "/DATA",
    };
    const char *save_candidates[] = {
        "sd:/apps/mn-adv/mnadv_save.bin",
        "usb:/apps/mn-adv/mnadv_save.bin",
        "/apps/mn-adv/mnadv_save.bin",
        "sd:/mn-adv/mnadv_save.bin",
        "usb:/mn-adv/mnadv_save.bin",
        "mnadv_save.bin",
        "/mnadv_save.bin",
    };

    for (size_t i = 0; i < sizeof(candidates) / sizeof(candidates[0]); i++) {
        if (dir_has_story(candidates[i])) {
            snprintf(g_data_root, sizeof(g_data_root), "%s", candidates[i]);
            snprintf(g_save_path, sizeof(g_save_path), "%s", save_candidates[i]);
            printf("wii_fs: mounted data root %s\n", g_data_root);
            return 0;
        }
    }

    printf("wii_fs: STORY_JA.BIN not found (defaulting to %s)\n", g_data_root);
    return 0;
}

static void resolve_path(const char *path, char *out, size_t out_sz) {
    const char *rel = path;
    while (*rel == '/') rel++;
    if (strncmp(rel, "DATA/", 5) == 0) {
        rel += 5;
    }
    snprintf(out, out_sz, "%s/%s", g_data_root, rel);
}

int wii_fs_open(WiiFile *f, const char *path) {
    memset(f, 0, sizeof(*f));
    char full[256];
    resolve_path(path, full, sizeof(full));
    FILE *fp = fopen(full, "rb");
    if (!fp) {
        printf("wii_fs: open failed %s\n", full);
        return -1;
    }
    fseek(fp, 0, SEEK_END);
    long sz = ftell(fp);
    fseek(fp, 0, SEEK_SET);
    if (sz < 0) {
        fclose(fp);
        return -1;
    }
    f->valid = 1;
    f->fp = fp;
    f->size = (uint32_t)sz;
    f->pos = 0;
    return 0;
}

void wii_fs_close(WiiFile *f) {
    if (f && f->fp) {
        fclose(f->fp);
    }
    if (f) memset(f, 0, sizeof(*f));
}

uint32_t wii_fs_seek(WiiFile *f, uint32_t offset) {
    if (!f || !f->valid || !f->fp) return 0;
    if (offset > f->size) offset = f->size;
    fseek(f->fp, (long)offset, SEEK_SET);
    f->pos = offset;
    return f->pos;
}

int wii_fs_read(WiiFile *f, void *dst, uint32_t len) {
    if (!f || !f->valid || !f->fp || !dst) return -1;
    if (f->pos >= f->size || len == 0) return 0;
    if (len > f->size - f->pos) len = f->size - f->pos;
    size_t got = fread(dst, 1, len, f->fp);
    f->pos += (uint32_t)got;
    return (int)got;
}

int wii_fs_read_all(const char *path, void *dst, uint32_t max_bytes, uint32_t *out_size) {
    WiiFile f;
    if (wii_fs_open(&f, path) != 0) return -1;
    if (f.size > max_bytes) {
        wii_fs_close(&f);
        return -1;
    }
    int rd = wii_fs_read(&f, dst, f.size);
    if (out_size) *out_size = f.size;
    wii_fs_close(&f);
    return (rd == (int)f.size) ? 0 : -1;
}

const char *wii_fs_save_path(void) {
    return g_save_path;
}
