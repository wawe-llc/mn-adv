#include "cdio.h"
#include "audio.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static uint8_t *g_scratch = NULL;
static CdlFILE g_bg_files[CDIO_MAX_BGS];
static uint8_t g_bg_valid[CDIO_MAX_BGS];
static CdlFILE g_ch_files[CDIO_MAX_CHARS];
static uint8_t g_ch_valid[CDIO_MAX_CHARS];
static int g_batch_depth = 0;

void cdio_init(void) {
    CdInit();
    if (!g_scratch) {
        g_scratch = (uint8_t *)malloc(CDIO_SCRATCH_BYTES);
    }
    memset(g_bg_valid, 0, sizeof(g_bg_valid));
    memset(g_ch_valid, 0, sizeof(g_ch_valid));
}

uint8_t *cdio_scratch(void) {
    return g_scratch;
}

void cdio_batch_begin(void) {
    if (g_batch_depth == 0) {
        audio_suspend_cdda();
        uint8_t dmode = CdlModeSpeed;
        CdControlB(CdlSetmode, &dmode, 0);
    }
    g_batch_depth++;
}

void cdio_batch_end(void) {
    if (g_batch_depth > 0) {
        g_batch_depth--;
        if (g_batch_depth == 0) {
            audio_resume_cdda();
        }
    }
}

int cdio_find_file(CdlFILE *out, const char *path) {
    cdio_batch_begin();
    int ok = (CdSearchFile(out, path) != NULL);
    cdio_batch_end();
    return ok;
}

int cdio_read_sectors(const CdlLOC *loc, uint32_t sector_count, void *dst) {
    if (!loc || sector_count == 0 || !dst) return -1;
    cdio_batch_begin();

    CdControlB(CdlSetloc, loc, 0);
    CdRead((int)sector_count, (uint32_t *)dst, CdlModeSpeed);
    int rem = CdReadSync(0, 0);

    cdio_batch_end();
    return (rem == 0) ? 0 : -1;
}

static int read_cfile_to_scratch(const CdlFILE *f, size_t *out_size) {
    uint32_t secs = (f->size + 2047u) / 2048u;
    if ((size_t)secs * 2048u > CDIO_SCRATCH_BYTES) {
        printf("cdio: file too large for scratch (%lu)\n", (unsigned long)f->size);
        return -1;
    }
    if (cdio_read_sectors(&f->pos, secs, g_scratch) != 0) return -1;
    if (out_size) *out_size = f->size;
    return 0;
}

int cdio_read_file_to_scratch(const char *path, size_t *out_size) {
    CdlFILE f;
    if (!cdio_find_file(&f, path)) {
        printf("cdio: missing %s\n", path);
        return -1;
    }
    return read_cfile_to_scratch(&f, out_size);
}

void cdio_cache_assets(int bg_count, int char_count) {
    char path[64];
    int nb = (bg_count < CDIO_MAX_BGS) ? bg_count : CDIO_MAX_BGS;
    int nc = (char_count < CDIO_MAX_CHARS) ? char_count : CDIO_MAX_CHARS;

    audio_suspend_cdda();
    uint8_t dmode = CdlModeSpeed;
    CdControlB(CdlSetmode, &dmode, 0);

    for (int i = 0; i < nb; i++) {
        snprintf(path, sizeof(path), "\\DATA\\BG\\BG%03d.PSB;1", i);
        if (CdSearchFile(&g_bg_files[i], path)) g_bg_valid[i] = 1;
    }
    for (int i = 0; i < nc; i++) {
        snprintf(path, sizeof(path), "\\DATA\\CH\\CH%03d.PSC;1", i);
        if (CdSearchFile(&g_ch_files[i], path)) g_ch_valid[i] = 1;
    }
    audio_resume_cdda();
    printf("cdio: cached %d BGs, %d Chars\n", nb, nc);
}

int cdio_read_bg_to_scratch(int bg_id, size_t *out_size) {
    if (bg_id >= 0 && bg_id < CDIO_MAX_BGS) {
        if (!g_bg_valid[bg_id]) {
            char path[64];
            snprintf(path, sizeof(path), "\\DATA\\BG\\BG%03d.PSB;1", bg_id);
            if (cdio_find_file(&g_bg_files[bg_id], path)) {
                g_bg_valid[bg_id] = 1;
            }
        }
        if (g_bg_valid[bg_id]) {
            return read_cfile_to_scratch(&g_bg_files[bg_id], out_size);
        }
    }
    char path[64];
    snprintf(path, sizeof(path), "\\DATA\\BG\\BG%03d.PSB;1", bg_id);
    return cdio_read_file_to_scratch(path, out_size);
}

int cdio_read_char_to_scratch(int char_id, size_t *out_size) {
    if (char_id >= 0 && char_id < CDIO_MAX_CHARS) {
        if (!g_ch_valid[char_id]) {
            char path[64];
            snprintf(path, sizeof(path), "\\DATA\\CH\\CH%03d.PSC;1", char_id);
            if (cdio_find_file(&g_ch_files[char_id], path)) {
                g_ch_valid[char_id] = 1;
            }
        }
        if (g_ch_valid[char_id]) {
            return read_cfile_to_scratch(&g_ch_files[char_id], out_size);
        }
    }
    char path[64];
    snprintf(path, sizeof(path), "\\DATA\\CH\\CH%03d.PSC;1", char_id);
    return cdio_read_file_to_scratch(path, out_size);
}
