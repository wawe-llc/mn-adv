#include "audio.h"
#include <nds.h>
#include <maxmod9.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define BGM_RING_SAMPLES 8192
#define BGM_RING_BYTES   (BGM_RING_SAMPLES * 2)

typedef struct __attribute__((packed)) {
    char riff[4];
    uint32_t chunk_size;
    char wave[4];
    char fmt[4];
    uint32_t fmt_size;
    uint16_t audio_fmt;
    uint16_t channels;
    uint32_t sample_rate;
    uint32_t byte_rate;
    uint16_t block_align;
    uint16_t bits_per_sample;
    char data_id[4];
    uint32_t data_size;
} WavHeader;

typedef struct {
    int16_t *pcm;
    uint32_t sample_count;
} SfxSample;

static FILE *g_bgm_file = NULL;
static int g_cur_bgm_id = -99;
static uint32_t g_bgm_data_start = sizeof(WavHeader);

static uint8_t g_ring[BGM_RING_BYTES];
static volatile uint32_t g_ring_in = 0;
static volatile uint32_t g_ring_out = 0;
static volatile int g_bgm_active = 0;
static int g_stream_open = 0;

static SfxSample g_sfx_click = { NULL, 0 };
static SfxSample g_sfx_confirm = { NULL, 0 };
static volatile const int16_t *g_active_sfx = NULL;
static volatile uint32_t g_active_sfx_len = 0;
static volatile uint32_t g_active_sfx_pos = 0;

static int parse_wav_data_offset(FILE *f, uint32_t *out_offset, uint32_t *out_size) {
    uint8_t hdr[12];
    fseek(f, 0, SEEK_SET);
    if (fread(hdr, 1, 12, f) != 12) return -1;
    if (memcmp(hdr, "RIFF", 4) != 0 || memcmp(hdr + 8, "WAVE", 4) != 0) return -1;

    while (!feof(f)) {
        uint8_t chdr[8];
        if (fread(chdr, 1, 8, f) != 8) break;
        uint32_t sz = (uint32_t)chdr[4] | ((uint32_t)chdr[5] << 8) |
                      ((uint32_t)chdr[6] << 16) | ((uint32_t)chdr[7] << 24);
        if (memcmp(chdr, "data", 4) == 0) {
            *out_offset = (uint32_t)ftell(f);
            *out_size = sz;
            return 0;
        }
        fseek(f, (long)((sz + 1u) & ~1u), SEEK_CUR);
    }
    return -1;
}

static void load_sfx(const char *path, SfxSample *out) {
    FILE *f = fopen(path, "rb");
    if (!f) return;
    uint32_t off = 0, sz = 0;
    if (parse_wav_data_offset(f, &off, &sz) == 0 && sz >= 2 && sz <= 131072) {
        int16_t *buf = (int16_t *)malloc(sz);
        if (buf) {
            fseek(f, (long)off, SEEK_SET);
            size_t rd = fread(buf, 1, sz, f);
            out->pcm = buf;
            out->sample_count = (uint32_t)(rd / 2);
        }
    }
    fclose(f);
}

static mm_word stream_callback(mm_word length, mm_addr dest, mm_stream_formats format) {
    (void)format;
    int16_t *dst = (int16_t *)dest;

    if (!g_bgm_active) {
        memset(dst, 0, length * 2);
    } else {
        size_t size = (size_t)length * 2;
        uint32_t r_out = g_ring_out;
        size_t bytes_until_end = BGM_RING_BYTES - r_out;
        if (bytes_until_end > size) {
            memcpy(dst, &g_ring[r_out], size);
            g_ring_out = r_out + (uint32_t)size;
        } else {
            memcpy(dst, &g_ring[r_out], bytes_until_end);
            size_t rem = size - bytes_until_end;
            memcpy((uint8_t *)dst + bytes_until_end, &g_ring[0], rem);
            g_ring_out = (uint32_t)rem;
        }
    }

    /* Software-mix active UI SFX into the mono 16-bit output stream */
    const int16_t *sfx = (const int16_t *)g_active_sfx;
    uint32_t sfx_len = g_active_sfx_len;
    uint32_t sfx_pos = g_active_sfx_pos;
    if (sfx && sfx_pos < sfx_len) {
        uint32_t n = (uint32_t)length;
        if (sfx_pos + n > sfx_len) n = sfx_len - sfx_pos;
        for (uint32_t i = 0; i < n; i++) {
            int32_t mix = (int32_t)dst[i] + ((int32_t)sfx[sfx_pos + i] * 3 / 4);
            if (mix > 32767) mix = 32767;
            else if (mix < -32768) mix = -32768;
            dst[i] = (int16_t)mix;
        }
        sfx_pos += n;
        g_active_sfx_pos = sfx_pos;
        if (sfx_pos >= sfx_len) {
            g_active_sfx = NULL;
        }
    }

    return length;
}

static void read_bgm_loop(uint8_t *dst, size_t size) {
    while (size > 0 && g_bgm_file) {
        size_t rd = fread(dst, 1, size, g_bgm_file);
        size -= rd;
        dst += rd;
        if (rd == 0 || feof(g_bgm_file)) {
            fseek(g_bgm_file, (long)g_bgm_data_start, SEEK_SET);
            if (rd == 0) {
                /* Avoid infinite loop on empty/corrupt file */
                memset(dst, 0, size);
                break;
            }
        }
    }
}

static void fill_ring(int force_fill) {
    if (!g_bgm_active || !g_bgm_file) return;
    uint32_t r_in = g_ring_in;
    uint32_t r_out = g_ring_out;
    if (!force_fill && r_in == r_out) return;

    if (r_in < r_out) {
        size_t sz = r_out - r_in;
        read_bgm_loop(&g_ring[r_in], sz);
        r_in += (uint32_t)sz;
    } else {
        size_t sz = BGM_RING_BYTES - r_in;
        read_bgm_loop(&g_ring[r_in], sz);
        r_in = 0;
        if (r_out > 0) {
            read_bgm_loop(&g_ring[0], r_out);
            r_in = r_out;
        }
    }
    if (r_in >= BGM_RING_BYTES) r_in -= BGM_RING_BYTES;
    g_ring_in = r_in;
}

void audio_init(void) {
    load_sfx("nitro:/SFX/CLICK.WAV", &g_sfx_click);
    load_sfx("nitro:/SFX/CONFIRM.WAV", &g_sfx_confirm);

    mm_ds_system mmSys = {
        .mod_count = 0,
        .samp_count = 0,
        .mem_bank = 0,
        .fifo_channel = FIFO_MAXMOD
    };
    if (mmInit(&mmSys)) {
        mm_stream stream = {
            .sampling_rate = 16000,
            .buffer_length = 1024,
            .callback = stream_callback,
            .format = MM_STREAM_16BIT_MONO,
            .timer = MM_TIMER0,
            .manual = false,
        };
        mmStreamOpen(&stream);
        g_stream_open = 1;
    }
}

void audio_shutdown(void) {
    audio_stop_bgm();
    if (g_stream_open) {
        mmStreamClose();
        g_stream_open = 0;
    }
    if (g_sfx_click.pcm) { free(g_sfx_click.pcm); g_sfx_click.pcm = NULL; }
    if (g_sfx_confirm.pcm) { free(g_sfx_confirm.pcm); g_sfx_confirm.pcm = NULL; }
}

void audio_poll(void) {
    if (g_bgm_active && g_bgm_file) {
        fill_ring(0);
    }
}

static void start_bgm_path(const char *path, int bgm_id) {
    g_bgm_active = 0;
    if (g_bgm_file) {
        fclose(g_bgm_file);
        g_bgm_file = NULL;
    }

    FILE *f = fopen(path, "rb");
    if (!f) {
        g_cur_bgm_id = -99;
        return;
    }

    uint32_t off = 0, sz = 0;
    if (parse_wav_data_offset(f, &off, &sz) != 0) {
        fclose(f);
        g_cur_bgm_id = -99;
        return;
    }

    g_bgm_file = f;
    g_bgm_data_start = off;
    fseek(g_bgm_file, (long)off, SEEK_SET);
    g_cur_bgm_id = bgm_id;
    g_ring_in = 0;
    g_ring_out = 0;
    g_bgm_active = 1;
    fill_ring(1);
}

void audio_play_title_bgm(void) {
    if (g_cur_bgm_id == -2) return;
    start_bgm_path("nitro:/BGM/TITLE.WAV", -2);
}

void audio_play_story_bgm(int bgm_id) {
    if (bgm_id < 0) {
        audio_stop_bgm();
        return;
    }
    if (bgm_id == g_cur_bgm_id) return;
    char path[48];
    snprintf(path, sizeof(path), "nitro:/BGM/B%02d.WAV", bgm_id);
    start_bgm_path(path, bgm_id);
}

void audio_stop_bgm(void) {
    g_bgm_active = 0;
    if (g_bgm_file) {
        fclose(g_bgm_file);
        g_bgm_file = NULL;
    }
    g_cur_bgm_id = -99;
}

void audio_play_click(void) {
    if (g_sfx_click.pcm && g_sfx_click.sample_count > 0) {
        g_active_sfx = NULL;
        g_active_sfx_pos = 0;
        g_active_sfx_len = g_sfx_click.sample_count;
        g_active_sfx = g_sfx_click.pcm;
    }
}

void audio_play_confirm(void) {
    if (g_sfx_confirm.pcm && g_sfx_confirm.sample_count > 0) {
        g_active_sfx = NULL;
        g_active_sfx_pos = 0;
        g_active_sfx_len = g_sfx_confirm.sample_count;
        g_active_sfx = g_sfx_confirm.pcm;
    }
}
