#ifndef MNADV_GC_DVD_H
#define MNADV_GC_DVD_H

#include <stdint.h>
#include <stddef.h>

typedef struct {
    int valid;
    uint32_t disc_off;
    uint32_t size;
    uint32_t pos;
} GcFile;

int gc_dvd_init(void);
int gc_dvd_open(GcFile *f, const char *path);
void gc_dvd_close(GcFile *f);
uint32_t gc_dvd_seek(GcFile *f, uint32_t offset);
int gc_dvd_read(GcFile *f, void *dst, uint32_t len);
int gc_dvd_read_all(const char *path, void *dst, uint32_t max_bytes, uint32_t *out_size);

#endif
