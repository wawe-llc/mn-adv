#include "audio.h"
#include "story.h"

#include <audio/audio.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define BLOCK_COUNT   AUDIO_BLOCK_32
#define BLOCK_SAMPLES AUDIO_BLOCK_SAMPLES /* 256 frames per block @ 48kHz */
#define CHANNELS      2

static int g_ok = 0;
static u32 g_port = 0;
static audioPortConfig g_cfg;
static u32 g_write_idx = 0;

static FILE *g_bgm_fp = NULL;
static int g_cur_bgm = -2;
static int16_t g_tmp_pcm[BLOCK_SAMPLES * CHANNELS];

static int16_t *g_sfx_click = NULL;
static uint32_t g_sfx_click_frames = 0;
static int16_t *g_sfx_confirm = NULL;
static uint32_t g_sfx_confirm_frames = 0;
static const int16_t *g_sfx_active = NULL;
static uint32_t g_sfx_active_frames = 0;
static uint32_t g_sfx_pos = 0;

static int16_t *load_pcm(const char *rel, uint32_t *out_frames) {
    FILE *fp = ps3_open_data(rel);
    if (!fp) return NULL;
    fseek(fp, 0, SEEK_END);
    long sz = ftell(fp);
    fseek(fp, 0, SEEK_SET);
    if (sz <= 0) { fclose(fp); return NULL; }
    int16_t *buf = (int16_t *)malloc((size_t)sz);
    if (!buf) { fclose(fp); return NULL; }
    size_t rd = fread(buf, 1, (size_t)sz, fp);
    fclose(fp);
    *out_frames = (uint32_t)(rd / 4u);
    return buf;
}

static void fill_block(u32 idx) {
    float *out = (float *)(uintptr_t)(g_cfg.audioDataStart + idx * CHANNELS * BLOCK_SAMPLES * sizeof(float));
    memset(g_tmp_pcm, 0, sizeof(g_tmp_pcm));
    if (g_bgm_fp) {
        size_t want = BLOCK_SAMPLES * CHANNELS;
        size_t got_total = 0;
        while (got_total < want) {
            size_t got = fread(g_tmp_pcm + got_total, sizeof(int16_t), want - got_total, g_bgm_fp);
            if (got == 0) {
                fseek(g_bgm_fp, 0, SEEK_SET);
                got = fread(g_tmp_pcm + got_total, sizeof(int16_t), want - got_total, g_bgm_fp);
                if (got == 0) break;
            }
            got_total += got;
        }
    }
    for (uint32_t i = 0; i < BLOCK_SAMPLES; i++) {
        int32_t l = g_tmp_pcm[i * 2 + 0];
        int32_t r = g_tmp_pcm[i * 2 + 1];
        if (g_sfx_active && g_sfx_pos < g_sfx_active_frames) {
            l += g_sfx_active[g_sfx_pos * 2 + 0];
            r += g_sfx_active[g_sfx_pos * 2 + 1];
            g_sfx_pos++;
            if (g_sfx_pos >= g_sfx_active_frames) g_sfx_active = NULL;
        }
        if (l > 32767) l = 32767; else if (l < -32768) l = -32768;
        if (r > 32767) r = 32767; else if (r < -32768) r = -32768;
        out[i * 2 + 0] = (float)l / 32768.0f;
        out[i * 2 + 1] = (float)r / 32768.0f;
    }
}

void audio_init(void) {
    if (audioInit() != 0) return;
    audioPortParam param;
    memset(&param, 0, sizeof(param));
    param.numChannels = AUDIO_PORT_2CH;
    param.numBlocks = BLOCK_COUNT;
    param.attrib = 0;
    param.level = 1.0f;
    if (audioPortOpen(&param, &g_port) != 0) return;
    if (audioGetPortConfig(g_port, &g_cfg) != 0) {
        audioPortClose(g_port);
        return;
    }
    g_sfx_click = load_pcm("SFX/CLICK.PCM", &g_sfx_click_frames);
    g_sfx_confirm = load_pcm("SFX/CONFIRM.PCM", &g_sfx_confirm_frames);
    for (u32 i = 0; i < BLOCK_COUNT; i++) fill_block(i);
    g_write_idx = 0;
    if (audioPortStart(g_port) != 0) {
        audioPortClose(g_port);
        return;
    }
    g_ok = 1;
}

void audio_update(void) {
    if (!g_ok) return;
    u32 read_idx = *(volatile u32 *)(uintptr_t)g_cfg.readIndex;
    read_idx %= BLOCK_COUNT;
    while (g_write_idx != read_idx) {
        fill_block(g_write_idx);
        g_write_idx = (g_write_idx + 1u) % BLOCK_COUNT;
    }
}

void audio_shutdown(void) {
    audio_stop_bgm();
    if (g_ok) {
        audioPortStop(g_port);
        audioPortClose(g_port);
        audioQuit();
        g_ok = 0;
    }
    free(g_sfx_click); g_sfx_click = NULL;
    free(g_sfx_confirm); g_sfx_confirm = NULL;
}

static void start_bgm(const char *rel, int tag) {
    if (g_cur_bgm == tag) return;
    if (g_bgm_fp) { fclose(g_bgm_fp); g_bgm_fp = NULL; }
    g_cur_bgm = tag;
    g_bgm_fp = ps3_open_data(rel);
}

void audio_play_title_bgm(void) { start_bgm("BGM/TITLE.PCM", -1); }

void audio_play_story_bgm(int bgm_id) {
    if (bgm_id < 0) return;
    char rel[32];
    snprintf(rel, sizeof(rel), "BGM/B%02d.PCM", bgm_id);
    start_bgm(rel, bgm_id);
}

void audio_stop_bgm(void) {
    if (g_bgm_fp) { fclose(g_bgm_fp); g_bgm_fp = NULL; }
    g_cur_bgm = -2;
}

void audio_play_click(void) {
    if (g_sfx_click) { g_sfx_active = g_sfx_click; g_sfx_active_frames = g_sfx_click_frames; g_sfx_pos = 0; }
}

void audio_play_confirm(void) {
    if (g_sfx_confirm) { g_sfx_active = g_sfx_confirm; g_sfx_active_frames = g_sfx_confirm_frames; g_sfx_pos = 0; }
}
