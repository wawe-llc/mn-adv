#include "audio.h"

#include <3ds.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define BGM_CH        0
#define SFX_CH        1
#define BGM_BUF_BYTES 32768u

static int g_ndsp_ok = 0;
static FILE *g_bgm_fp = NULL;
static uint32_t g_data_off = 44;
static uint32_t g_data_sz = 0;
static uint32_t g_data_pos = 0;
static uint32_t g_rate = 22050;
static int g_cur_bgm = -2;

static uint8_t *g_bgm_buf[2] = { NULL, NULL };
static ndspWaveBuf g_wave[2];

static uint8_t *g_sfx_click = NULL;
static uint32_t g_sfx_click_samples = 0;
static uint32_t g_sfx_click_rate = 22050;
static ndspWaveBuf g_sfx_wave;

static uint8_t *g_sfx_confirm = NULL;
static uint32_t g_sfx_confirm_samples = 0;
static uint32_t g_sfx_confirm_rate = 22050;

static uint32_t le32(const uint8_t *p) {
    return (uint32_t)p[0] | ((uint32_t)p[1] << 8) |
           ((uint32_t)p[2] << 16) | ((uint32_t)p[3] << 24);
}

static int parse_wav(FILE *fp, uint32_t *out_off, uint32_t *out_sz, uint32_t *out_rate) {
    uint8_t hdr[12];
    fseek(fp, 0, SEEK_SET);
    if (fread(hdr, 1, 12, fp) != 12) return -1;
    if (memcmp(hdr, "RIFF", 4) != 0 || memcmp(hdr + 8, "WAVE", 4) != 0) return -1;
    uint32_t pos = 12, rate = 22050;
    for (int i = 0; i < 16; i++) {
        uint8_t ch[8];
        if (fread(ch, 1, 8, fp) != 8) return -1;
        uint32_t sz = le32(ch + 4);
        pos += 8;
        if (memcmp(ch, "fmt ", 4) == 0 && sz >= 16) {
            uint8_t fmt[16];
            if (fread(fmt, 1, 16, fp) != 16) return -1;
            rate = le32(fmt + 4);
            pos += (sz + 1u) & ~1u;
            fseek(fp, (long)pos, SEEK_SET);
            continue;
        }
        if (memcmp(ch, "data", 4) == 0) {
            *out_off = pos;
            *out_sz = sz;
            *out_rate = rate;
            return 0;
        }
        pos += (sz + 1u) & ~1u;
        fseek(fp, (long)pos, SEEK_SET);
    }
    return -1;
}

static uint8_t *load_sfx(const char *path, uint32_t *out_samples, uint32_t *out_rate) {
    FILE *fp = fopen(path, "rb");
    if (!fp) return NULL;
    uint32_t off = 0, sz = 0, rate = 22050;
    if (parse_wav(fp, &off, &sz, &rate) != 0 || sz == 0) {
        fclose(fp);
        return NULL;
    }
    uint8_t *buf = (uint8_t *)linearAlloc(sz);
    if (!buf) {
        fclose(fp);
        return NULL;
    }
    fseek(fp, (long)off, SEEK_SET);
    size_t got = fread(buf, 1, sz, fp);
    fclose(fp);
    if (got == 0) {
        linearFree(buf);
        return NULL;
    }
    DSP_FlushDataCache(buf, (u32)got);
    *out_samples = (uint32_t)(got / 2);
    *out_rate = rate;
    return buf;
}

static uint32_t fill_bgm(int idx) {
    if (!g_bgm_fp || g_data_sz == 0) return 0;
    uint32_t filled = 0;
    while (filled < BGM_BUF_BYTES) {
        uint32_t avail = g_data_sz - g_data_pos;
        if (avail == 0) {
            g_data_pos = 0;
            fseek(g_bgm_fp, (long)g_data_off, SEEK_SET);
            avail = g_data_sz;
        }
        uint32_t chunk = BGM_BUF_BYTES - filled;
        if (chunk > avail) chunk = avail;
        size_t got = fread(g_bgm_buf[idx] + filled, 1, chunk, g_bgm_fp);
        if (got == 0) break;
        filled += (uint32_t)got;
        g_data_pos += (uint32_t)got;
    }
    filled &= ~1u;
    if (filled > 0) {
        DSP_FlushDataCache(g_bgm_buf[idx], filled);
        memset(&g_wave[idx], 0, sizeof(ndspWaveBuf));
        g_wave[idx].data_vaddr = g_bgm_buf[idx];
        g_wave[idx].nsamples = filled / 2;
        ndspChnWaveBufAdd(BGM_CH, &g_wave[idx]);
    }
    return filled;
}

void audio_init(void) {
    if (R_FAILED(ndspInit())) return;
    g_ndsp_ok = 1;
    ndspSetOutputMode(NDSP_OUTPUT_STEREO);
    for (int ch = 0; ch < 2; ch++) {
        ndspChnSetInterp(ch, NDSP_INTERP_LINEAR);
        ndspChnSetFormat(ch, NDSP_FORMAT_MONO_PCM16);
        float mix[12] = { 1.0f, 1.0f };
        ndspChnSetMix(ch, mix);
    }
    g_bgm_buf[0] = (uint8_t *)linearAlloc(BGM_BUF_BYTES);
    g_bgm_buf[1] = (uint8_t *)linearAlloc(BGM_BUF_BYTES);
    g_sfx_click = load_sfx("romfs:/DATA/SFX/CLICK.WAV", &g_sfx_click_samples, &g_sfx_click_rate);
    g_sfx_confirm = load_sfx("romfs:/DATA/SFX/CONFIRM.WAV", &g_sfx_confirm_samples, &g_sfx_confirm_rate);
}

void audio_shutdown(void) {
    audio_stop_bgm();
    if (g_bgm_buf[0]) { linearFree(g_bgm_buf[0]); g_bgm_buf[0] = NULL; }
    if (g_bgm_buf[1]) { linearFree(g_bgm_buf[1]); g_bgm_buf[1] = NULL; }
    if (g_sfx_click) { linearFree(g_sfx_click); g_sfx_click = NULL; }
    if (g_sfx_confirm) { linearFree(g_sfx_confirm); g_sfx_confirm = NULL; }
    if (g_ndsp_ok) { ndspExit(); g_ndsp_ok = 0; }
}

static void start_bgm(const char *path, int tag) {
    if (!g_ndsp_ok || g_cur_bgm == tag) return;
    audio_stop_bgm();
    g_bgm_fp = fopen(path, "rb");
    if (!g_bgm_fp) return;
    if (parse_wav(g_bgm_fp, &g_data_off, &g_data_sz, &g_rate) != 0 || g_data_sz == 0) {
        fclose(g_bgm_fp);
        g_bgm_fp = NULL;
        return;
    }
    g_data_pos = 0;
    fseek(g_bgm_fp, (long)g_data_off, SEEK_SET);
    ndspChnSetRate(BGM_CH, (float)g_rate);
    g_cur_bgm = tag;
    fill_bgm(0);
    fill_bgm(1);
}

void audio_play_title_bgm(void) { start_bgm("romfs:/DATA/BGM/TITLE.WAV", -1); }

void audio_play_story_bgm(int bgm_id) {
    if (bgm_id < 0) { audio_stop_bgm(); return; }
    char path[64];
    snprintf(path, sizeof(path), "romfs:/DATA/BGM/B%02d.WAV", bgm_id);
    start_bgm(path, bgm_id);
}

void audio_stop_bgm(void) {
    if (g_ndsp_ok) ndspChnWaveBufClear(BGM_CH);
    if (g_bgm_fp) { fclose(g_bgm_fp); g_bgm_fp = NULL; }
    g_data_sz = 0;
    g_data_pos = 0;
    g_cur_bgm = -2;
}

void audio_poll(void) {
    if (!g_ndsp_ok || !g_bgm_fp) return;
    for (int i = 0; i < 2; i++) {
        if (g_wave[i].status == NDSP_WBUF_DONE) {
            fill_bgm(i);
        }
    }
}

static void play_sfx_buf(uint8_t *buf, uint32_t samples, uint32_t rate) {
    if (!g_ndsp_ok || !buf || samples == 0) return;
    ndspChnWaveBufClear(SFX_CH);
    ndspChnSetRate(SFX_CH, (float)rate);
    memset(&g_sfx_wave, 0, sizeof(ndspWaveBuf));
    g_sfx_wave.data_vaddr = buf;
    g_sfx_wave.nsamples = samples;
    ndspChnWaveBufAdd(SFX_CH, &g_sfx_wave);
}

void audio_play_click(void) { play_sfx_buf(g_sfx_click, g_sfx_click_samples, g_sfx_click_rate); }
void audio_play_confirm(void) { play_sfx_buf(g_sfx_confirm, g_sfx_confirm_samples, g_sfx_confirm_rate); }
