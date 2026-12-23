#include "audio.h"
#include "gc_dvd.h"
#include <gccore.h>
#include <asndlib.h>
#include <malloc.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define BGM_VOICE       0
#define SFX_VOICE       1
#define BGM_BUF_BYTES   32768u

static GcFile g_bgm_file;
static uint32_t g_data_offset = 44;
static uint32_t g_data_size = 0;
static uint32_t g_data_pos = 0;
static uint32_t g_sample_rate = 22050;
static uint8_t *g_bgm_buf[2] = { NULL, NULL };
static int g_buf_idx = 0;
static int g_current_bgm = -2;
static int g_bgm_active = 0;

static uint8_t *g_sfx_click_buf = NULL;
static uint32_t g_sfx_click_len = 0;
static uint32_t g_sfx_click_rate = 22050;

static uint8_t *g_sfx_confirm_buf = NULL;
static uint32_t g_sfx_confirm_len = 0;
static uint32_t g_sfx_confirm_rate = 22050;

static uint32_t le32(const uint8_t *p) {
    return (uint32_t)p[0] | ((uint32_t)p[1] << 8) |
           ((uint32_t)p[2] << 16) | ((uint32_t)p[3] << 24);
}

static int parse_wav_header(GcFile *f, uint32_t *out_offset, uint32_t *out_size, uint32_t *out_rate) {
    uint8_t hdr[12];
    gc_dvd_seek(f, 0);
    if (gc_dvd_read(f, hdr, 12) != 12) return -1;
    if (memcmp(hdr, "RIFF", 4) != 0 || memcmp(hdr + 8, "WAVE", 4) != 0) return -1;

    uint32_t pos = 12;
    uint32_t rate = 22050;
    for (int iter = 0; iter < 16; iter++) {
        uint8_t chdr[8];
        if (gc_dvd_read(f, chdr, 8) != 8) return -1;
        uint32_t csize = le32(chdr + 4);
        pos += 8;
        if (memcmp(chdr, "fmt ", 4) == 0 && csize >= 16) {
            uint8_t fmt[16];
            if (gc_dvd_read(f, fmt, 16) != 16) return -1;
            rate = le32(fmt + 4);
            if (csize > 16) gc_dvd_seek(f, pos + csize);
            pos += (csize + 1u) & ~1u;
            gc_dvd_seek(f, pos);
            continue;
        }
        if (memcmp(chdr, "data", 4) == 0) {
            *out_offset = pos;
            *out_size = csize;
            *out_rate = rate;
            return 0;
        }
        pos += (csize + 1u) & ~1u;
        gc_dvd_seek(f, pos);
    }
    return -1;
}

static uint8_t *load_sfx_wav(const char *path, uint32_t *out_len, uint32_t *out_rate) {
    GcFile f;
    if (gc_dvd_open(&f, path) != 0) return NULL;
    uint32_t off = 0, sz = 0, rate = 22050;
    if (parse_wav_header(&f, &off, &sz, &rate) != 0 || sz == 0) {
        gc_dvd_close(&f);
        return NULL;
    }
    uint32_t aligned_sz = (sz + 31u) & ~31u;
    uint8_t *buf = (uint8_t *)memalign(32, aligned_sz);
    if (!buf) {
        gc_dvd_close(&f);
        return NULL;
    }
    memset(buf, 0, aligned_sz);
    gc_dvd_seek(&f, off);
    int rd = gc_dvd_read(&f, buf, sz);
    gc_dvd_close(&f);
    if (rd <= 0) {
        free(buf);
        return NULL;
    }
    DCFlushRange(buf, aligned_sz);
    *out_len = (uint32_t)rd & ~1u;
    *out_rate = rate;
    return buf;
}

static uint32_t fill_bgm_chunk(uint8_t *dst, uint32_t max_bytes) {
    if (!g_bgm_file.valid || g_data_size == 0) return 0;
    uint32_t want = max_bytes & ~31u;
    uint32_t filled = 0;
    while (filled < want) {
        uint32_t avail = g_data_size - g_data_pos;
        if (avail == 0) {
            g_data_pos = 0;
            gc_dvd_seek(&g_bgm_file, g_data_offset);
            avail = g_data_size;
        }
        uint32_t chunk = want - filled;
        if (chunk > avail) chunk = avail;
        int got = gc_dvd_read(&g_bgm_file, dst + filled, chunk);
        if (got <= 0) break;
        filled += (uint32_t)got;
        g_data_pos += (uint32_t)got;
    }
    filled &= ~1u;
    if (filled > 0) {
        DCFlushRange(dst, (filled + 31u) & ~31u);
    }
    return filled;
}

void audio_init(void) {
    ASND_Init();
    ASND_Pause(0);

    g_bgm_buf[0] = (uint8_t *)memalign(32, BGM_BUF_BYTES);
    g_bgm_buf[1] = (uint8_t *)memalign(32, BGM_BUF_BYTES);
    g_sfx_click_buf = load_sfx_wav("/DATA/SFX/CLICK.WAV", &g_sfx_click_len, &g_sfx_click_rate);
    g_sfx_confirm_buf = load_sfx_wav("/DATA/SFX/CONFIRM.WAV", &g_sfx_confirm_len, &g_sfx_confirm_rate);
}

void audio_shutdown(void) {
    audio_stop_bgm();
    ASND_Pause(1);
    ASND_End();
    if (g_bgm_buf[0]) { free(g_bgm_buf[0]); g_bgm_buf[0] = NULL; }
    if (g_bgm_buf[1]) { free(g_bgm_buf[1]); g_bgm_buf[1] = NULL; }
    if (g_sfx_click_buf) { free(g_sfx_click_buf); g_sfx_click_buf = NULL; }
    if (g_sfx_confirm_buf) { free(g_sfx_confirm_buf); g_sfx_confirm_buf = NULL; }
}

static void start_wav_track(const char *path, int tag) {
    if (g_current_bgm == tag) return;
    audio_stop_bgm();

    if (!g_bgm_buf[0] || !g_bgm_buf[1]) return;
    if (gc_dvd_open(&g_bgm_file, path) != 0) return;

    if (parse_wav_header(&g_bgm_file, &g_data_offset, &g_data_size, &g_sample_rate) != 0 ||
        g_data_size == 0) {
        printf("audio: invalid wav %s\n", path);
        gc_dvd_close(&g_bgm_file);
        return;
    }

    g_data_pos = 0;
    gc_dvd_seek(&g_bgm_file, g_data_offset);
    g_current_bgm = tag;

    uint32_t len0 = fill_bgm_chunk(g_bgm_buf[0], BGM_BUF_BYTES);
    if (len0 > 0) {
        ASND_SetVoice(BGM_VOICE, VOICE_MONO_16BIT_LE, (s32)g_sample_rate, 0,
                      g_bgm_buf[0], (s32)len0, 200, 200, NULL);
        g_buf_idx = 1;
        g_bgm_active = 1;
        uint32_t len1 = fill_bgm_chunk(g_bgm_buf[1], BGM_BUF_BYTES);
        if (len1 > 0) {
            ASND_AddVoice(BGM_VOICE, g_bgm_buf[1], (s32)len1);
            g_buf_idx = 0;
        }
    }
}

void audio_play_title_bgm(void) {
    start_wav_track("/DATA/BGM/TITLE.WAV", -1);
}

void audio_play_story_bgm(int bgm_id) {
    if (bgm_id < 0) {
        audio_stop_bgm();
        return;
    }
    char path[64];
    snprintf(path, sizeof(path), "/DATA/BGM/B%02d.WAV", bgm_id);
    start_wav_track(path, bgm_id);
}

void audio_stop_bgm(void) {
    if (g_bgm_active) {
        ASND_StopVoice(BGM_VOICE);
        g_bgm_active = 0;
    }
    gc_dvd_close(&g_bgm_file);
    g_data_size = 0;
    g_data_pos = 0;
    g_current_bgm = -2;
}

void audio_poll(void) {
    if (!g_bgm_active) return;
    if (ASND_TestVoiceBufferReady(BGM_VOICE)) {
        uint8_t *buf = g_bgm_buf[g_buf_idx];
        uint32_t len = fill_bgm_chunk(buf, BGM_BUF_BYTES);
        if (len > 0) {
            if (ASND_StatusVoice(BGM_VOICE) == SND_UNUSED) {
                ASND_SetVoice(BGM_VOICE, VOICE_MONO_16BIT_LE, (s32)g_sample_rate, 0,
                              buf, (s32)len, 200, 200, NULL);
            } else {
                ASND_AddVoice(BGM_VOICE, buf, (s32)len);
            }
            g_buf_idx ^= 1;
        }
    }
}

void audio_play_click(void) {
    if (g_sfx_click_buf && g_sfx_click_len > 0) {
        ASND_StopVoice(SFX_VOICE);
        ASND_SetVoice(SFX_VOICE, VOICE_MONO_16BIT_LE, (s32)g_sfx_click_rate, 0,
                      g_sfx_click_buf, (s32)g_sfx_click_len, 220, 220, NULL);
    }
}

void audio_play_confirm(void) {
    if (g_sfx_confirm_buf && g_sfx_confirm_len > 0) {
        ASND_StopVoice(SFX_VOICE);
        ASND_SetVoice(SFX_VOICE, VOICE_MONO_16BIT_LE, (s32)g_sfx_confirm_rate, 0,
                      g_sfx_confirm_buf, (s32)g_sfx_confirm_len, 220, 220, NULL);
    }
}
