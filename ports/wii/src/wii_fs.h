#ifndef MNADV_WII_FS_H
#define MNADV_WII_FS_H

#include <stdint.h>
#include <stdio.h>

typedef struct {
    int valid;
    FILE *fp;
    uint32_t size;
    uint32_t pos;
} WiiFile;

int wii_fs_init(void);
int wii_fs_open(WiiFile *f, const char *path);
void wii_fs_close(WiiFile *f);
uint32_t wii_fs_seek(WiiFile *f, uint32_t offset);
int wii_fs_read(WiiFile *f, void *dst, uint32_t len);
int wii_fs_read_all(const char *path, void *dst, uint32_t max_bytes, uint32_t *out_size);
const char *wii_fs_save_path(void);

#endif
