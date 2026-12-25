#include "audio.h"

#include <malloc.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <switch.h>

#define AUDIO_FRAMES 2048u
#define AUDIO_BYTES  (AUDIO_FRAMES * 4u)
#define AUDIO_BUF_SZ ((AUDIO_BYTES + 0xFFFu) & ~0xFFFu)
#define NUM_BUFS     2

static int g_ok = 0;
static AudioOutBuffer g_bufs[NUM_BUFS];
static int16_t *g_pcm[NUM_BUFS];

static FILE *g_bgm_fp = NULL;
static uint32_t g_data_off = 44;
static uint32_t g_data_sz = 0;
static uint32_t g_data_pos = 0;
static int g_cur_bgm = -2;

static int16_t *g_sfx_click = NULL;
static uint32_t g_sfx_click_frames = 0;
static int16_t *g_sfx_confirm = NULL;
static uint32_t g_sfx_confirm_frames = 0;

static const int16_t *g_sfx_active = NULL;
static uint32_t g_sfx_active_frames = 0;
static uint32_t g_sfx_pos = 0;

static uint32_t rd_le32(const uint8_t *p) {
    return (uint32_t)p[0] | ((uint32_t)p[1] << 8) |
           ((uint32_t)p[2] << 16) | ((uint32_t)p[3] << 24);
}

static int parse_wav(FILE *fp, uint32_t *out_off, uint32_t *out_sz) {
    uint8_t hdr[12];
    fseek(fp, 0, SEEK_SET);
    if (fread(hdr, 1, 12, fp) != 12) return -1;
    if (memcmp(hdr, "RIFF", 4) != 0 || memcmp(hdr + 8, "WAVE", 4) != 0) return -1;
    uint32_t pos = 12;
    for (int i = 0; i < 16; i++) {
        uint8_t ch[8];
        if (fread(ch, 1, 8, fp) != 8) return -1;
        uint32_t sz = rd_le32(ch + 4);
        pos += 8;
        if (memcmp(ch, "data", 4) == 0) {
            *out_off = pos;
            *out_sz = sz;
            return 0;
        }
        pos += (sz + 1u) & ~1u;
        fseek(fp, (long)pos, SEEK_SET);
    }
    return -1;
}

static int16_t *load_sfx(const char *path, uint32_t *out_frames) {
    FILE *fp = fopen(path, "rb");
    if (!fp) return NULL;
    uint32_t off = 0, sz = 0;
    if (parse_wav(fp, &off, &sz) != 0 || sz == 0) {
        fclose(fp);
        return NULL;
    }
    int16_t *buf = (int16_t *)malloc(sz);
    if (!buf) { fclose(fp); return NULL; }
    fseek(fp, (long)off, SEEK_SET);
    size_t rd = fread(buf, 1, sz, fp);
    fclose(fp);
    if (rd == 0) { free(buf); return NULL; }
    *out_frames = (uint32_t)(rd / 4u);
    return buf;
}

static void fill_mix(int16_t *dst) {
    memset(dst, 0, AUDIO_BYTES);
    if (g_bgm_fp && g_data_sz > 0) {
        uint8_t *out = (uint8_t *)dst;
        uint32_t want = AUDIO_BYTES;
        uint32_t filled = 0;
        while (filled < want) {
            uint32_t avail = g_data_sz - g_data_pos;
            if (avail == 0) {
                g_data_pos = 0;
                fseek(g_bgm_fp, (long)g_data_off, SEEK_SET);
                avail = g_data_sz;
            }
            uint32_t chunk = want - filled;
            if (chunk > avail) chunk = avail;
            size_t got = fread(out + filled, 1, chunk, g_bgm_fp);
            if (got == 0) break;
            filled += (uint32_t)got;
            g_data_pos += (uint32_t)got;
        }
    }
    if (g_sfx_active && g_sfx_pos < g_sfx_active_frames) {
        for (uint32_t i = 0; i < AUDIO_FRAMES && g_sfx_pos < g_sfx_active_frames; i++, g_sfx_pos++) {
            int32_t l = (int32_t)dst[i * 2 + 0] + (int32_t)g_sfx_active[g_sfx_pos * 2 + 0];
            int32_t r = (int32_t)dst[i * 2 + 1] + (int32_t)g_sfx_active[g_sfx_pos * 2 + 1];
            if (l > 32767) l = 32767; else if (l < -32768) l = -32768;
            if (r > 32767) r = 32767; else if (r < -32768) r = -32768;
            dst[i * 2 + 0] = (int16_t)l;
            dst[i * 2 + 1] = (int16_t)r;
        }
        if (g_sfx_pos >= g_sfx_active_frames) g_sfx_active = NULL;
    }
}

void audio_init(void) {
    if (R_FAILED(audoutInitialize())) return;
    if (R_FAILED(audoutStartAudioOut())) {
        audoutExit();
        return;
    }
    g_sfx_click = load_sfx("romfs:/DATA/SFX/CLICK.WAV", &g_sfx_click_frames);
    g_sfx_confirm = load_sfx("romfs:/DATA/SFX/CONFIRM.WAV", &g_sfx_confirm_frames);
    for (int i = 0; i < NUM_BUFS; i++) {
        g_pcm[i] = (int16_t *)memalign(0x1000, AUDIO_BUF_SZ);
        if (!g_pcm[i]) return;
        memset(g_pcm[i], 0, AUDIO_BUF_SZ);
        fill_mix(g_pcm[i]);
        g_bufs[i].next = NULL;
        g_bufs[i].buffer = g_pcm[i];
        g_bufs[i].buffer_size = AUDIO_BUF_SZ;
        g_bufs[i].data_size = AUDIO_BYTES;
        g_bufs[i].data_offset = 0;
        audoutAppendAudioOutBuffer(&g_bufs[i]);
    }
    g_ok = 1;
}

void audio_update(void) {
    if (!g_ok) return;
    AudioOutBuffer *released = NULL;
    u32 count = 0;
    while (R_SUCCEEDED(audoutGetReleasedAudioOutBuffer(&released, &count)) && count > 0 && released) {
        fill_mix((int16_t *)released->buffer);
        released->data_size = AUDIO_BYTES;
        released->data_offset = 0;
        audoutAppendAudioOutBuffer(released);
        released = NULL;
        count = 0;
    }
}

void audio_shutdown(void) {
    audio_stop_bgm();
    if (g_ok) {
        audoutStopAudioOut();
        audoutExit();
        g_ok = 0;
    }
    for (int i = 0; i < NUM_BUFS; i++) {
        free(g_pcm[i]);
        g_pcm[i] = NULL;
    }
    free(g_sfx_click); g_sfx_click = NULL;
    free(g_sfx_confirm); g_sfx_confirm = NULL;
}

static void start_bgm(const char *path, int tag) {
    if (g_cur_bgm == tag) return;
    if (g_bgm_fp) { fclose(g_bgm_fp); g_bgm_fp = NULL; }
    g_cur_bgm = tag;
    g_data_sz = 0;
    g_data_pos = 0;
    FILE *fp = fopen(path, "rb");
    if (!fp) return;
    uint32_t off = 0, sz = 0;
    if (parse_wav(fp, &off, &sz) == 0 && sz > 0) {
        fseek(fp, (long)off, SEEK_SET);
        g_bgm_fp = fp;
        g_data_off = off;
        g_data_sz = sz;
    } else {
        fclose(fp);
    }
}

void audio_play_title_bgm(void) {
    start_bgm("romfs:/DATA/BGM/TITLE.WAV", -1);
}

void audio_play_story_bgm(int bgm_id) {
    if (bgm_id < 0) return;
    char path[64];
    snprintf(path, sizeof(path), "romfs:/DATA/BGM/B%02d.WAV", bgm_id);
    start_bgm(path, bgm_id);
}

void audio_stop_bgm(void) {
    if (g_bgm_fp) { fclose(g_bgm_fp); g_bgm_fp = NULL; }
    g_data_sz = 0;
    g_data_pos = 0;
    g_cur_bgm = -2;
}

void audio_play_click(void) {
    if (g_sfx_click) {
        g_sfx_active = g_sfx_click;
        g_sfx_active_frames = g_sfx_click_frames;
        g_sfx_pos = 0;
    }
}

void audio_play_confirm(void) {
    if (g_sfx_confirm) {
        g_sfx_active = g_sfx_confirm;
        g_sfx_active_frames = g_sfx_confirm_frames;
        g_sfx_pos = 0;
    }
}
