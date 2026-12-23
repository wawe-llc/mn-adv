#include "audio.h"
#include "story.h"
#include <audsrv.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define BGM_READ_CHUNK 4096

static int g_audio_ready = 0;
static FILE *g_bgm_file = NULL;
static uint32_t g_data_offset = 44;
static uint32_t g_data_size = 0;
static uint32_t g_data_pos = 0;
static int g_current_bgm = -2;
static char g_chunk[BGM_READ_CHUNK] __attribute__((aligned(64)));

static audsrv_adpcm_t g_sfx_click;
static int g_has_click = 0;
static audsrv_adpcm_t g_sfx_confirm;
static int g_has_confirm = 0;
static void *g_click_buf = NULL;
static void *g_confirm_buf = NULL;

static int parse_wav_header(FILE *f, uint32_t *out_offset, uint32_t *out_size) {
    uint8_t hdr[12];
    fseek(f, 0, SEEK_SET);
    if (fread(hdr, 1, 12, f) != 12) return -1;
    if (memcmp(hdr, "RIFF", 4) != 0 || memcmp(hdr + 8, "WAVE", 4) != 0) return -1;

    uint32_t pos = 12;
    for (int iter = 0; iter < 16; iter++) {
        uint8_t chdr[8];
        if (fread(chdr, 1, 8, f) != 8) return -1;
        uint32_t csize = (uint32_t)chdr[4] | ((uint32_t)chdr[5] << 8) |
                         ((uint32_t)chdr[6] << 16) | ((uint32_t)chdr[7] << 24);
        pos += 8;
        if (memcmp(chdr, "data", 4) == 0) {
            *out_offset = pos;
            *out_size = csize;
            return 0;
        }
        uint32_t skip = (csize + 1u) & ~1u;
        fseek(f, (long)skip, SEEK_CUR);
        pos += skip;
    }
    return -1;
}

static int load_adpcm_sfx(const char *rel_path, audsrv_adpcm_t *adpcm, void **out_buf) {
    FILE *f = ps2_fopen_data(rel_path, "rb");
    if (!f) return -1;
    fseek(f, 0, SEEK_END);
    long sz = ftell(f);
    fseek(f, 0, SEEK_SET);
    if (sz <= 0 || sz > 262144) {
        fclose(f);
        return -1;
    }
    void *buf = malloc((size_t)sz);
    if (!buf) {
        fclose(f);
        return -1;
    }
    if ((long)fread(buf, 1, (size_t)sz, f) != sz) {
        free(buf);
        fclose(f);
        return -1;
    }
    fclose(f);
    if (audsrv_load_adpcm(adpcm, buf, (int)sz) != 0) {
        free(buf);
        return -1;
    }
    *out_buf = buf;
    return 0;
}

void audio_init(void) {
    int ret = audsrv_init();
    if (ret != 0) {
        printf("audio: audsrv_init failed (%d): %s\n", ret, audsrv_get_error_string());
        return;
    }

    struct audsrv_fmt_t fmt;
    fmt.bits = 16;
    fmt.freq = 22050;
    fmt.channels = 1;
    if (audsrv_set_format(&fmt) != 0) {
        printf("audio: audsrv_set_format failed: %s\n", audsrv_get_error_string());
    }
    audsrv_set_volume(MAX_VOLUME);

    audsrv_adpcm_init();
    if (load_adpcm_sfx("DATA/SFX/CLICK.ADP", &g_sfx_click, &g_click_buf) == 0) {
        g_has_click = 1;
    }
    if (load_adpcm_sfx("DATA/SFX/CONFIRM.ADP", &g_sfx_confirm, &g_confirm_buf) == 0) {
        g_has_confirm = 1;
    }
    g_audio_ready = 1;
    printf("audio: initialized (click=%d confirm=%d)\n", g_has_click, g_has_confirm);
}

void audio_shutdown(void) {
    audio_stop_bgm();
    if (g_audio_ready) {
        audsrv_quit();
        g_audio_ready = 0;
    }
    free(g_click_buf);
    free(g_confirm_buf);
    g_click_buf = NULL;
    g_confirm_buf = NULL;
}

static void start_wav_track(const char *rel_path, int tag) {
    if (!g_audio_ready || g_current_bgm == tag) return;
    audio_stop_bgm();

    FILE *f = ps2_fopen_data(rel_path, "rb");
    if (!f) {
        printf("audio: missing %s\n", rel_path);
        return;
    }
    if (parse_wav_header(f, &g_data_offset, &g_data_size) != 0) {
        printf("audio: bad wav %s\n", rel_path);
        fclose(f);
        return;
    }

    g_bgm_file = f;
    g_data_pos = 0;
    fseek(g_bgm_file, (long)g_data_offset, SEEK_SET);
    g_current_bgm = tag;
    audio_poll();
}

void audio_play_title_bgm(void) {
    start_wav_track("DATA/BGM/TITLE.WAV", -1);
}

void audio_play_story_bgm(int bgm_id) {
    if (bgm_id < 0) {
        audio_stop_bgm();
        return;
    }
    char rel[64];
    snprintf(rel, sizeof(rel), "DATA/BGM/B%02d.WAV", bgm_id);
    start_wav_track(rel, bgm_id);
}

void audio_stop_bgm(void) {
    if (g_audio_ready && g_current_bgm != -2) {
        audsrv_stop_audio();
    }
    if (g_bgm_file) {
        fclose(g_bgm_file);
        g_bgm_file = NULL;
    }
    g_data_size = 0;
    g_data_pos = 0;
    g_current_bgm = -2;
}

void audio_poll(void) {
    if (!g_audio_ready || !g_bgm_file || g_data_size == 0) return;

    int avail = audsrv_available();
    int to_feed = avail > (BGM_READ_CHUNK * 2) ? (BGM_READ_CHUNK * 2) : avail;
    while (to_feed >= 1024) {
        int want = to_feed > BGM_READ_CHUNK ? BGM_READ_CHUNK : to_feed;
        uint32_t rem = g_data_size - g_data_pos;
        if (rem == 0) {
            g_data_pos = 0;
            fseek(g_bgm_file, (long)g_data_offset, SEEK_SET);
            rem = g_data_size;
        }
        if ((uint32_t)want > rem) want = (int)rem;
        size_t got = fread(g_chunk, 1, (size_t)want, g_bgm_file);
        if (got == 0) break;
        g_data_pos += (uint32_t)got;
        audsrv_play_audio(g_chunk, (int)got);
        to_feed -= (int)got;
    }
}

void audio_play_click(void) {
    if (g_audio_ready && g_has_click) {
        audsrv_ch_play_adpcm(-1, &g_sfx_click);
    }
}

void audio_play_confirm(void) {
    if (g_audio_ready && g_has_confirm) {
        audsrv_ch_play_adpcm(-1, &g_sfx_confirm);
    }
}
