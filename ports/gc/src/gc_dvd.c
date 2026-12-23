#include "gc_dvd.h"
#include <gccore.h>
#include <ogc/dvd.h>
#include <malloc.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>

#define DVD_BOUNCE_SIZE 65536u

typedef struct __attribute__((packed)) {
    uint32_t type_and_name;
    uint32_t offset_or_parent;
    uint32_t size_or_next;
} FstEntry;

static uint8_t *g_fst_buf = NULL;
static uint32_t g_fst_entries = 0;
static const FstEntry *g_entries = NULL;
static const char *g_str_table = NULL;
static dvdcmdblk g_cmdblk;
static uint8_t *g_bounce = NULL;

static int dvd_read_raw(void *buf, uint32_t len_aligned, uint32_t disc_off) {
    DCInvalidateRange(buf, len_aligned);
    s32 ret = DVD_ReadPrio(&g_cmdblk, buf, (u32)len_aligned, (s64)disc_off, 2);
    return (ret > 0) ? 0 : -1;
}

int gc_dvd_init(void) {
    DVD_Init();
    if (DVD_Mount() < 0) {
        printf("gc_dvd: DVD_Mount failed\n");
        return -1;
    }

    g_bounce = (uint8_t *)memalign(32, DVD_BOUNCE_SIZE);
    if (!g_bounce) return -1;

    uint8_t *boot = (uint8_t *)memalign(32, 0x440);
    if (!boot) return -1;
    if (dvd_read_raw(boot, 0x440, 0) != 0) {
        free(boot);
        printf("gc_dvd: failed to read boot.bin\n");
        return -1;
    }

    uint32_t fst_off = 0, fst_sz = 0;
    memcpy(&fst_off, boot + 0x0424, 4);
    memcpy(&fst_sz, boot + 0x0428, 4);
    free(boot);

    if (fst_off == 0 || fst_sz < 12 || fst_sz > (2u * 1024u * 1024u)) {
        printf("gc_dvd: invalid FST off=0x%lx sz=%lu\n", (unsigned long)fst_off, (unsigned long)fst_sz);
        return -1;
    }

    uint32_t fst_aligned = (fst_sz + 31u) & ~31u;
    g_fst_buf = (uint8_t *)memalign(32, fst_aligned);
    if (!g_fst_buf) return -1;

    if (dvd_read_raw(g_fst_buf, fst_aligned, fst_off) != 0) {
        printf("gc_dvd: failed to read FST\n");
        return -1;
    }

    g_entries = (const FstEntry *)g_fst_buf;
    g_fst_entries = g_entries[0].size_or_next;
    g_str_table = (const char *)(g_fst_buf + g_fst_entries * sizeof(FstEntry));
    printf("gc_dvd: FST mounted (%lu entries)\n", (unsigned long)g_fst_entries);
    return 0;
}

static int fst_lookup(const char *path, uint32_t *out_off, uint32_t *out_sz) {
    if (!g_entries || g_fst_entries == 0 || !path) return -1;
    while (*path == '/') path++;
    if (*path == '\0') return -1;

    uint32_t idx = 1;
    uint32_t dir_end = g_fst_entries;
    const char *p = path;

    while (*p) {
        const char *slash = strchr(p, '/');
        size_t seg_len = slash ? (size_t)(slash - p) : strlen(p);
        int want_dir = (slash != NULL);

        int found = 0;
        while (idx < dir_end) {
            uint8_t is_dir = (uint8_t)(g_entries[idx].type_and_name >> 24);
            uint32_t name_off = g_entries[idx].type_and_name & 0x00FFFFFFu;
            const char *name = g_str_table + name_off;

            if (strlen(name) == seg_len && strncasecmp(name, p, seg_len) == 0 && (int)is_dir == want_dir) {
                if (!want_dir) {
                    *out_off = g_entries[idx].offset_or_parent;
                    *out_sz  = g_entries[idx].size_or_next;
                    return 0;
                }
                dir_end = g_entries[idx].size_or_next;
                idx++;
                found = 1;
                break;
            }
            if (is_dir) {
                idx = g_entries[idx].size_or_next;
            } else {
                idx++;
            }
        }
        if (!found) return -1;
        p = slash + 1;
        while (*p == '/') p++;
    }
    return -1;
}

int gc_dvd_open(GcFile *f, const char *path) {
    memset(f, 0, sizeof(*f));
    uint32_t off = 0, sz = 0;
    if (fst_lookup(path, &off, &sz) != 0) {
        printf("gc_dvd: open failed %s\n", path);
        return -1;
    }
    f->valid = 1;
    f->disc_off = off;
    f->size = sz;
    f->pos = 0;
    return 0;
}

void gc_dvd_close(GcFile *f) {
    if (f) memset(f, 0, sizeof(*f));
}

uint32_t gc_dvd_seek(GcFile *f, uint32_t offset) {
    if (!f || !f->valid) return 0;
    if (offset > f->size) offset = f->size;
    f->pos = offset;
    return f->pos;
}

int gc_dvd_read(GcFile *f, void *dst, uint32_t len) {
    if (!f || !f->valid || !dst) return -1;
    if (f->pos >= f->size || len == 0) return 0;
    if (len > f->size - f->pos) len = f->size - f->pos;

    uint8_t *out = (uint8_t *)dst;
    uint32_t total = 0;

    while (len > 0) {
        uint32_t abs_off = f->disc_off + f->pos;
        uint32_t aligned_off = abs_off & ~31u;
        uint32_t skip = abs_off - aligned_off;

        if (skip == 0 && (((uintptr_t)out) & 31u) == 0 && len >= 32u) {
            uint32_t chunk = len & ~31u;
            if (dvd_read_raw(out, chunk, aligned_off) != 0) return -1;
            out += chunk;
            f->pos += chunk;
            total += chunk;
            len -= chunk;
            continue;
        }

        uint32_t avail = DVD_BOUNCE_SIZE - skip;
        uint32_t take = (len < avail) ? len : avail;
        uint32_t read_len = ((skip + take) + 31u) & ~31u;
        if (dvd_read_raw(g_bounce, read_len, aligned_off) != 0) return -1;
        memcpy(out, g_bounce + skip, take);
        out += take;
        f->pos += take;
        total += take;
        len -= take;
    }

    return (int)total;
}

int gc_dvd_read_all(const char *path, void *dst, uint32_t max_bytes, uint32_t *out_size) {
    GcFile f;
    if (gc_dvd_open(&f, path) != 0) return -1;
    if (f.size > max_bytes) {
        printf("gc_dvd: %s too large (%lu > %lu)\n", path, (unsigned long)f.size, (unsigned long)max_bytes);
        gc_dvd_close(&f);
        return -1;
    }
    int rd = gc_dvd_read(&f, dst, f.size);
    if (out_size) *out_size = f.size;
    gc_dvd_close(&f);
    return (rd == (int)f.size) ? 0 : -1;
}
