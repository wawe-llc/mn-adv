#include <stdio.h>
#include "audio.h"
#include "story.h"

#include <coreinit/cache.h>
#include <malloc.h>
#include <sndcore2/core.h>
#include <sndcore2/voice.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

/* 48 kHz mono S16BE ring buffer streamed to a single AXVoice. */
#define RING_SAMPLES 32768u
#define HALF_SAMPLES (RING_SAMPLES / 2u)

static int g_ok = 0;
static AXVoice *g_voice = NULL;
static int16_t *g_ring = NULL;
static uint32_t g_last_half = 1;

static FILE *g_bgm_fp = NULL;
static int g_cur_bgm = -2;

static int16_t *g_sfx_click = NULL;
static uint32_t g_sfx_click_len = 0;
static int16_t *g_sfx_confirm = NULL;
static uint32_t g_sfx_confirm_len = 0;
static const int16_t *g_sfx_active = NULL;
static uint32_t g_sfx_active_len = 0;
static uint32_t g_sfx_pos = 0;

static int16_t *load_pcm(const char *rel, uint32_t *out_samples) {
    FILE *fp = wiiu_open_data(rel);
    if (!fp) return NULL;
    fseek(fp, 0, SEEK_END);
    long sz = ftell(fp);
    fseek(fp, 0, SEEK_SET);
    if (sz <= 0) { fclose(fp); return NULL; }
    int16_t *buf = (int16_t *)malloc((size_t)sz);
    if (!buf) { fclose(fp); return NULL; }
    size_t rd = fread(buf, 1, (size_t)sz, fp);
    fclose(fp);
    *out_samples = (uint32_t)(rd / 2u);
    return buf;
}

static void fill_half(uint32_t half_idx) {
    int16_t *dst = g_ring + half_idx * HALF_SAMPLES;
    memset(dst, 0, HALF_SAMPLES * sizeof(int16_t));
    if (g_bgm_fp) {
        uint32_t filled = 0;
        while (filled < HALF_SAMPLES) {
            size_t got = fread(dst + filled, sizeof(int16_t), HALF_SAMPLES - filled, g_bgm_fp);
            if (got == 0) {
                fseek(g_bgm_fp, 0, SEEK_SET);
                got = fread(dst + filled, sizeof(int16_t), HALF_SAMPLES - filled, g_bgm_fp);
                if (got == 0) break;
            }
            filled += (uint32_t)got;
        }
    }
    if (g_sfx_active && g_sfx_pos < g_sfx_active_len) {
        for (uint32_t i = 0; i < HALF_SAMPLES && g_sfx_pos < g_sfx_active_len; i++, g_sfx_pos++) {
            int32_t v = (int32_t)dst[i] + (int32_t)g_sfx_active[g_sfx_pos];
            if (v > 32767) v = 32767; else if (v < -32768) v = -32768;
            dst[i] = (int16_t)v;
        }
        if (g_sfx_pos >= g_sfx_active_len) g_sfx_active = NULL;
    }
    DCFlushRange(dst, HALF_SAMPLES * sizeof(int16_t));
}

void audio_init(void) {
    AXInit();
    g_ring = (int16_t *)memalign(0x40, RING_SAMPLES * sizeof(int16_t));
    if (!g_ring) return;
    memset(g_ring, 0, RING_SAMPLES * sizeof(int16_t));
    DCFlushRange(g_ring, RING_SAMPLES * sizeof(int16_t));

    g_voice = AXAcquireVoice(31, NULL, 0);
    if (!g_voice) return;

    g_sfx_click = load_pcm("SFX/CLICK.PCM", &g_sfx_click_len);
    g_sfx_confirm = load_pcm("SFX/CONFIRM.PCM", &g_sfx_confirm_len);

    AXVoiceOffsets offsets;
    memset(&offsets, 0, sizeof(offsets));
    offsets.dataType = AX_VOICE_FORMAT_LPCM16;
    offsets.loopingEnabled = AX_VOICE_LOOP_ENABLED;
    offsets.loopOffset = 0;
    offsets.endOffset = RING_SAMPLES - 1u;
    offsets.currentOffset = 0;
    offsets.data = g_ring;

    AXSetVoiceOffsets(g_voice, &offsets);
    AXSetVoiceSrcType(g_voice, AX_VOICE_SRC_TYPE_NONE);
    AXSetVoiceSrcRatio(g_voice, 1.0f);

    AXVoiceVeData ve;
    ve.volume = 0x8000u;
    ve.delta = 0;
    AXSetVoiceVe(g_voice, &ve);

    AXVoiceDeviceMixData mix[6];
    memset(mix, 0, sizeof(mix));
    mix[0].bus[0].volume = 0x8000u;
    mix[1].bus[0].volume = 0x8000u;
    AXSetVoiceDeviceMix(g_voice, AX_DEVICE_TYPE_TV, 0, mix);
    AXSetVoiceDeviceMix(g_voice, AX_DEVICE_TYPE_DRC, 0, mix);

    fill_half(0);
    fill_half(1);
    g_last_half = 1;
    AXSetVoiceState(g_voice, AX_VOICE_STATE_PLAYING);
    g_ok = 1;
}

void audio_update(void) {
    if (!g_ok || !g_voice) return;
    AXVoiceOffsets off;
    memset(&off, 0, sizeof(off));
    AXGetVoiceOffsets(g_voice, &off);
    uint32_t cur_half = (off.currentOffset >= HALF_SAMPLES) ? 1u : 0u;
    if (cur_half != g_last_half) {
        fill_half(g_last_half);
        g_last_half = cur_half;
    }
}

void audio_shutdown(void) {
    audio_stop_bgm();
    if (g_voice) {
        AXSetVoiceState(g_voice, AX_VOICE_STATE_STOPPED);
        AXFreeVoice(g_voice);
        g_voice = NULL;
    }
    if (g_ok) { AXQuit(); g_ok = 0; }
    free(g_ring); g_ring = NULL;
    free(g_sfx_click); g_sfx_click = NULL;
    free(g_sfx_confirm); g_sfx_confirm = NULL;
}

static void start_bgm(const char *rel, int tag) {
    if (g_cur_bgm == tag) return;
    if (g_bgm_fp) { fclose(g_bgm_fp); g_bgm_fp = NULL; }
    g_cur_bgm = tag;
    g_bgm_fp = wiiu_open_data(rel);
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
    if (g_sfx_click) { g_sfx_active = g_sfx_click; g_sfx_active_len = g_sfx_click_len; g_sfx_pos = 0; }
}

void audio_play_confirm(void) {
    if (g_sfx_confirm) { g_sfx_active = g_sfx_confirm; g_sfx_active_len = g_sfx_confirm_len; g_sfx_pos = 0; }
}
