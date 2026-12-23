#include "audio.h"
#include "cdio.h"

#include <stdint.h>
#include <string.h>
#include <yaul.h>

#define MAX_BGM_TRACKS 16

typedef struct __attribute__((packed)) {
    uint32_t start_fad;
    uint32_t sector_count;
} BgmTocEntry;

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t count;
    BgmTocEntry tracks[MAX_BGM_TRACKS];
} BgmToc;

static BgmToc g_toc;
static int g_toc_ok = 0;
static int g_current_bgm = -2;

void audio_init(void) {
    scsp_init();
    uint32_t sz = 0;
    if (sat_cd_read_all("BGMTOC.BIN", &g_toc, sizeof(g_toc), &sz) == 0 &&
        sz >= 8 && memcmp(g_toc.magic, "BTOC", 4) == 0) {
        g_toc_ok = 1;
    }
}

static void play_track_idx(int idx, int tag) {
    if (g_current_bgm == tag) return;
    if (!g_toc_ok || idx < 0 || (uint32_t)idx >= g_toc.count) {
        audio_stop_bgm();
        return;
    }
    const BgmTocEntry *t = &g_toc.tracks[idx];
    if (t->start_fad == 0 || t->sector_count == 0) {
        audio_stop_bgm();
        return;
    }
    g_current_bgm = tag;
    /* Repeat playback (mode=0, play from start_fad for sector_count sectors) */
    cd_block_cmd_disk_play(0, t->start_fad, (int32_t)t->sector_count);
}

void audio_play_title_bgm(void) {
    play_track_idx(0, -1);
}

void audio_play_story_bgm(int bgm_id) {
    if (bgm_id < 0) {
        audio_stop_bgm();
        return;
    }
    play_track_idx(bgm_id + 1, bgm_id);
}

void audio_stop_bgm(void) {
    if (g_current_bgm != -2) {
        cd_block_cmd_disk_seek(0);
        g_current_bgm = -2;
    }
}

void audio_play_click(void) {
    /* Optional SCSP tone hook */
}

void audio_play_confirm(void) {
    /* Optional SCSP tone hook */
}
