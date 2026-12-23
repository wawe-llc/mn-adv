#include "cdio.h"

#include <string.h>

static int ascii_eq_ci(const char *a, const char *b) {
    while (*a && *b) {
        char ca = (*a >= 'a' && *a <= 'z') ? (char)(*a - 32) : *a;
        char cb = (*b >= 'a' && *b <= 'z') ? (char)(*b - 32) : *b;
        if (ca != cb) return 0;
        a++;
        b++;
    }
    return *a == *b;
}

#define MAX_CD_ENTRIES 512

static cdfs_filelist_entry_t g_entries[MAX_CD_ENTRIES];
static cdfs_filelist_t g_filelist;
static uint8_t g_sector_tmp[CDFS_SECTOR_SIZE] __attribute__((aligned(4)));

int sat_cd_init(void) {
    cd_block_init();
    cdfs_init();
    cdfs_config_default_set();
    cdfs_filelist_init(&g_filelist, g_entries, MAX_CD_ENTRIES);
    cdfs_filelist_root_read(&g_filelist);
    return 0;
}

uint32_t sat_cd_entry_count(void) {
    return g_filelist.entries_count;
}

const cdfs_filelist_entry_t *sat_cd_find(const char *name) {
    if (!name) return NULL;
    for (uint32_t i = 0; i < g_filelist.entries_count; i++) {
        const cdfs_filelist_entry_t *e = &g_filelist.entries[i];
        if (e->type == CDFS_ENTRY_TYPE_FILE && ascii_eq_ci(e->name, name)) {
            return e;
        }
    }
    return NULL;
}

int sat_cd_read_all(const char *name, void *dst, uint32_t max_bytes, uint32_t *out_size) {
    const cdfs_filelist_entry_t *e = sat_cd_find(name);
    if (!e || e->size > max_bytes) {
        return -1;
    }

    uint8_t *out = (uint8_t *)dst;
    uint32_t remaining = (uint32_t)e->size;
    fad_t fad = e->starting_fad;

    while (remaining > 0) {
        if (remaining >= CDFS_SECTOR_SIZE) {
            uint32_t sectors = remaining / CDFS_SECTOR_SIZE;
            uint32_t bytes = sectors * CDFS_SECTOR_SIZE;
            cd_block_sectors_read(fad, out, bytes);
            out += bytes;
            remaining -= bytes;
            fad += sectors;
        } else {
            cd_block_sector_read(fad, g_sector_tmp);
            memcpy(out, g_sector_tmp, remaining);
            remaining = 0;
            fad++;
        }
    }

    if (out_size) *out_size = (uint32_t)e->size;
    return 0;
}
