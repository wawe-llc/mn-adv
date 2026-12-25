#include "audio.h"
#include "story.h"

#include <hal/audio.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <xboxkrnl/xboxkrnl.h>

#define MAXRAM 0x03FFAFFF
#define NUM_DMA_BUFS 2
#define NUM_RING_SLOTS 4
#define CHUNK_BYTES 16384u /* 4096 stereo S16LE frames (~85 ms @ 48 kHz) */

static unsigned char *g_dma_bufs[NUM_DMA_BUFS];
static int g_dma_idx = 0;

static uint8_t g_ring[NUM_RING_SLOTS][CHUNK_BYTES];
static volatile uint32_t g_ring_rd = 0;
static volatile uint32_t g_ring_wr = 0;
static volatile int g_audio_ready = 0;
static volatile int g_bgm_playing = 0;

static FILE *g_bgm_fp = NULL;
static int g_cur_bgm_id = -999;

typedef struct {
    int16_t *pcm;
    uint32_t samples; /* total int16_t values (interleaved stereo) */
    volatile uint32_t pos;
    volatile int active;
} SfxBuf;

static SfxBuf g_sfx_click = { 0 };
static SfxBuf g_sfx_confirm = { 0 };

static void load_sfx(SfxBuf *dst, const char *rel) {
    FILE *fp = xbox_open_data(rel);
    if (!fp) return;
    fseek(fp, 0, SEEK_END);
    long sz = ftell(fp);
    fseek(fp, 0, SEEK_SET);
    if (sz <= 0 || sz > 256 * 1024) { fclose(fp); return; }
    uint32_t n_bytes = (uint32_t)(sz & ~3L);
    int16_t *buf = (int16_t *)malloc(n_bytes);
    if (!buf) { fclose(fp); return; }
    size_t rd = fread(buf, 1, n_bytes, fp);
    fclose(fp);
    dst->pcm = buf;
    dst->samples = (uint32_t)(rd / sizeof(int16_t));
    dst->pos = 0;
    dst->active = 0;
}

static void mix_sfx_into(int16_t *out, uint32_t count, SfxBuf *sfx) {
    if (!sfx->active || !sfx->pcm) return;
    uint32_t pos = sfx->pos;
    for (uint32_t i = 0; i < count; i++) {
        if (pos >= sfx->samples) {
            sfx->active = 0;
            sfx->pos = 0;
            return;
        }
        int32_t v = (int32_t)out[i] + (int32_t)sfx->pcm[pos++];
        if (v > 32767) v = 32767;
        else if (v < -32768) v = -32768;
        out[i] = (int16_t)v;
    }
    sfx->pos = pos;
}

/* Executes in DPC context: NO file IO and NO floating-point math. */
static void audio_dpc_callback(void *pac97Device, void *data) {
    (void)pac97Device;
    (void)data;
    if (!g_audio_ready) return;

    unsigned char *dst = g_dma_bufs[g_dma_idx];
    uint32_t rd = g_ring_rd;
    if (g_bgm_playing && (g_ring_wr - rd) > 0u) {
        memcpy(dst, g_ring[rd & (NUM_RING_SLOTS - 1u)], CHUNK_BYTES);
        g_ring_rd = rd + 1u;
    } else {
        memset(dst, 0, CHUNK_BYTES);
    }

    int16_t *samples = (int16_t *)dst;
    uint32_t n_samples = CHUNK_BYTES / sizeof(int16_t);
    mix_sfx_into(samples, n_samples, &g_sfx_click);
    mix_sfx_into(samples, n_samples, &g_sfx_confirm);

    XAudioProvideSamples(dst, (unsigned short)CHUNK_BYTES, 0);
    g_dma_idx = (g_dma_idx + 1) % NUM_DMA_BUFS;
}

static void fill_ring_slot(uint8_t *slot) {
    if (!g_bgm_fp) {
        memset(slot, 0, CHUNK_BYTES);
        return;
    }
    size_t got = 0;
    while (got < CHUNK_BYTES) {
        size_t rd = fread(slot + got, 1, CHUNK_BYTES - got, g_bgm_fp);
        if (rd == 0) {
            if (got == 0) {
                fseek(g_bgm_fp, 0, SEEK_SET);
                rd = fread(slot, 1, CHUNK_BYTES, g_bgm_fp);
                if (rd == 0) {
                    memset(slot, 0, CHUNK_BYTES);
                    break;
                }
            } else {
                fseek(g_bgm_fp, 0, SEEK_SET);
                continue;
            }
        }
        got += rd;
    }
}

void audio_update(void) {
    if (!g_audio_ready || !g_bgm_playing || !g_bgm_fp) return;
    while ((g_ring_wr - g_ring_rd) < NUM_RING_SLOTS) {
        uint32_t wr = g_ring_wr;
        fill_ring_slot(g_ring[wr & (NUM_RING_SLOTS - 1u)]);
        g_ring_wr = wr + 1u;
    }
}

static void open_bgm_file(const char *rel, int id) {
    if (id == g_cur_bgm_id && g_bgm_fp) return;
    g_bgm_playing = 0;
    if (g_bgm_fp) {
        fclose(g_bgm_fp);
        g_bgm_fp = NULL;
    }
    g_cur_bgm_id = id;
    if (!rel) return;

    g_bgm_fp = xbox_open_data(rel);
    if (!g_bgm_fp) return;

    g_ring_rd = 0;
    g_ring_wr = 0;
    for (uint32_t i = 0; i < NUM_RING_SLOTS; i++) {
        fill_ring_slot(g_ring[i]);
        g_ring_wr = i + 1u;
    }
    g_bgm_playing = 1;
}

int audio_init(void) {
    for (int i = 0; i < NUM_DMA_BUFS; i++) {
        g_dma_bufs[i] = (unsigned char *)MmAllocateContiguousMemoryEx(
            CHUNK_BYTES, 0, MAXRAM, 0, (PAGE_READWRITE | PAGE_WRITECOMBINE));
        if (!g_dma_bufs[i]) {
            for (int j = 0; j < i; j++) {
                MmFreeContiguousMemory(g_dma_bufs[j]);
                g_dma_bufs[j] = NULL;
            }
            return -1;
        }
        memset(g_dma_bufs[i], 0, CHUNK_BYTES);
    }

    load_sfx(&g_sfx_click, "SFX/CLICK.PCM");
    load_sfx(&g_sfx_confirm, "SFX/CONFIRM.PCM");

    g_ring_rd = 0;
    g_ring_wr = 0;
    g_dma_idx = 0;
    g_audio_ready = 1;

    XAudioInit(16, 2, &audio_dpc_callback, NULL);
    for (int i = 0; i < NUM_DMA_BUFS; i++) {
        audio_dpc_callback(NULL, NULL);
    }
    XAudioPlay();
    return 0;
}

void audio_shutdown(void) {
    if (g_audio_ready) {
        g_audio_ready = 0;
        g_bgm_playing = 0;
        XAudioPause();
    }
    if (g_bgm_fp) { fclose(g_bgm_fp); g_bgm_fp = NULL; }
    free(g_sfx_click.pcm); g_sfx_click.pcm = NULL;
    free(g_sfx_confirm.pcm); g_sfx_confirm.pcm = NULL;
    for (int i = 0; i < NUM_DMA_BUFS; i++) {
        if (g_dma_bufs[i]) {
            MmFreeContiguousMemory(g_dma_bufs[i]);
            g_dma_bufs[i] = NULL;
        }
    }
}

void audio_play_title_bgm(void) {
    open_bgm_file("BGM/TITLE.PCM", -100);
}

void audio_play_story_bgm(int bgm_id) {
    if (bgm_id < 0) {
        open_bgm_file(NULL, -1);
        return;
    }
    char rel[32];
    snprintf(rel, sizeof(rel), "BGM/B%02d.PCM", bgm_id);
    open_bgm_file(rel, bgm_id);
}

void audio_play_click(void) {
    if (g_sfx_click.pcm) {
        g_sfx_click.pos = 0;
        g_sfx_click.active = 1;
    }
}

void audio_play_confirm(void) {
    if (g_sfx_confirm.pcm) {
        g_sfx_confirm.pos = 0;
        g_sfx_confirm.active = 1;
    }
}
