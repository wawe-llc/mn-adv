#include "audio.h"
#include "paths.h"
#include <pspkernel.h>
#include <pspaudio.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define AUDIO_FRAMES 1024
#define BGM_READ_SAMPLES 4096

typedef struct {
    int16_t *samples;
    uint32_t count;
} SfxClip;

static SceUID g_audio_thread = -1;
static SceUID g_audio_sema = -1;
static volatile int g_audio_running = 0;

static SceUID g_bgm_fd = -1;
static uint32_t g_bgm_data_off = 44;
static uint32_t g_bgm_data_bytes = 0;
static uint32_t g_bgm_pos_bytes = 0;
static int g_current_bgm = -2;

static SfxClip g_sfx_click = { NULL, 0 };
static SfxClip g_sfx_confirm = { NULL, 0 };
static volatile const SfxClip *g_active_sfx = NULL;
static volatile uint32_t g_sfx_pos = 0;

static int16_t g_bgm_scratch[AUDIO_FRAMES];
static int16_t __attribute__((aligned(64))) g_mix_stereo[AUDIO_FRAMES * 2];
static int16_t __attribute__((aligned(64))) g_mix_44k[AUDIO_FRAMES * 4];

static int parse_wav_fd(SceUID fd, uint32_t *out_off, uint32_t *out_size) {
    uint8_t hdr[12];
    sceIoLseek32(fd, 0, PSP_SEEK_SET);
    if (sceIoRead(fd, hdr, 12) != 12) return -1;
    if (memcmp(hdr, "RIFF", 4) != 0 || memcmp(hdr + 8, "WAVE", 4) != 0) return -1;

    uint32_t pos = 12;
    for (int iter = 0; iter < 16; iter++) {
        uint8_t chdr[8];
        if (sceIoRead(fd, chdr, 8) != 8) return -1;
        uint32_t csize = (uint32_t)chdr[4] | ((uint32_t)chdr[5] << 8) |
                         ((uint32_t)chdr[6] << 16) | ((uint32_t)chdr[7] << 24);
        pos += 8;
        if (memcmp(chdr, "data", 4) == 0) {
            *out_off = pos;
            *out_size = csize;
            return 0;
        }
        uint32_t skip = (csize + 1u) & ~1u;
        sceIoLseek32(fd, (int)skip, PSP_SEEK_CUR);
        pos += skip;
    }
    return -1;
}

static void load_sfx_clip(const char *rel, SfxClip *out) {
    char path[300];
    psp_data_path(path, sizeof(path), rel);
    SceUID fd = sceIoOpen(path, PSP_O_RDONLY, 0);
    if (fd < 0) return;

    uint32_t off = 0, sz = 0;
    if (parse_wav_fd(fd, &off, &sz) == 0 && sz >= 2 && sz <= 512 * 1024) {
        int16_t *buf = (int16_t *)malloc(sz);
        if (buf) {
            sceIoLseek32(fd, (int)off, PSP_SEEK_SET);
            if (sceIoRead(fd, buf, (int)sz) == (int)sz) {
                out->samples = buf;
                out->count = sz / 2;
            } else {
                free(buf);
            }
        }
    }
    sceIoClose(fd);
}

static void close_bgm_locked(void) {
    if (g_bgm_fd >= 0) {
        sceIoClose(g_bgm_fd);
        g_bgm_fd = -1;
    }
    g_bgm_data_bytes = 0;
    g_bgm_pos_bytes = 0;
    g_current_bgm = -2;
}

static int audio_thread_fn(SceSize args, void *argp) {
    (void)args;
    (void)argp;

    int use_src = (sceAudioSRCChReserve(AUDIO_FRAMES, 22050, 2) >= 0);
    int ch = -1;
    if (!use_src) {
        ch = sceAudioChReserve(PSP_AUDIO_NEXT_CHANNEL, AUDIO_FRAMES * 2, PSP_AUDIO_FORMAT_STEREO);
    }

    while (g_audio_running) {
        sceKernelWaitSema(g_audio_sema, 1, NULL);
        memset(g_bgm_scratch, 0, sizeof(g_bgm_scratch));

        if (g_bgm_fd >= 0 && g_bgm_data_bytes >= 2) {
            uint32_t want = AUDIO_FRAMES * 2;
            uint32_t filled = 0;
            uint8_t *dst = (uint8_t *)g_bgm_scratch;
            while (filled < want) {
                uint32_t avail = g_bgm_data_bytes - g_bgm_pos_bytes;
                if (avail == 0) {
                    g_bgm_pos_bytes = 0;
                    sceIoLseek32(g_bgm_fd, (int)g_bgm_data_off, PSP_SEEK_SET);
                    avail = g_bgm_data_bytes;
                }
                uint32_t chunk = want - filled;
                if (chunk > avail) chunk = avail;
                int got = sceIoRead(g_bgm_fd, dst + filled, (int)chunk);
                if (got <= 0) break;
                filled += (uint32_t)got;
                g_bgm_pos_bytes += (uint32_t)got;
            }
        }

        const SfxClip *sfx = (const SfxClip *)g_active_sfx;
        uint32_t spos = g_sfx_pos;
        for (int i = 0; i < AUDIO_FRAMES; i++) {
            int32_t s = ((int32_t)g_bgm_scratch[i] * 3) >> 2;
            if (sfx && spos < sfx->count) {
                s += sfx->samples[spos++];
            }
            if (s > 32767) s = 32767;
            if (s < -32768) s = -32768;
            g_mix_stereo[i * 2] = (int16_t)s;
            g_mix_stereo[i * 2 + 1] = (int16_t)s;
        }
        if (sfx) {
            if (spos >= sfx->count) {
                g_active_sfx = NULL;
                g_sfx_pos = 0;
            } else {
                g_sfx_pos = spos;
            }
        }
        sceKernelSignalSema(g_audio_sema, 1);

        if (use_src) {
            sceAudioSRCOutputBlocking(PSP_AUDIO_VOLUME_MAX, g_mix_stereo);
        } else if (ch >= 0) {
            for (int i = 0; i < AUDIO_FRAMES; i++) {
                int16_t v = g_mix_stereo[i * 2];
                g_mix_44k[i * 4 + 0] = v;
                g_mix_44k[i * 4 + 1] = v;
                g_mix_44k[i * 4 + 2] = v;
                g_mix_44k[i * 4 + 3] = v;
            }
            sceAudioOutputBlocking(ch, PSP_AUDIO_VOLUME_MAX, g_mix_44k);
        } else {
            sceKernelDelayThread(20000);
        }
    }

    if (use_src) {
        sceAudioSRCChRelease();
    } else if (ch >= 0) {
        sceAudioChRelease(ch);
    }
    return 0;
}

void audio_init(void) {
    g_audio_sema = sceKernelCreateSema("mnadv_audio_sema", 0, 1, 1, NULL);
    load_sfx_clip("SFX/CLICK.WAV", &g_sfx_click);
    load_sfx_clip("SFX/CONFIRM.WAV", &g_sfx_confirm);

    g_audio_running = 1;
    g_audio_thread = sceKernelCreateThread("mnadv_audio", audio_thread_fn, 0x18, 0x10000, PSP_THREAD_ATTR_USER, NULL);
    if (g_audio_thread >= 0) {
        sceKernelStartThread(g_audio_thread, 0, NULL);
    }
}

void audio_shutdown(void) {
    g_audio_running = 0;
    if (g_audio_thread >= 0) {
        sceKernelWaitThreadEnd(g_audio_thread, NULL);
        sceKernelDeleteThread(g_audio_thread);
        g_audio_thread = -1;
    }
    if (g_audio_sema >= 0) {
        sceKernelWaitSema(g_audio_sema, 1, NULL);
        close_bgm_locked();
        sceKernelSignalSema(g_audio_sema, 1);
        sceKernelDeleteSema(g_audio_sema);
        g_audio_sema = -1;
    }
    free(g_sfx_click.samples);
    free(g_sfx_confirm.samples);
    g_sfx_click.samples = NULL;
    g_sfx_confirm.samples = NULL;
}

static void start_wav_track(const char *rel, int tag) {
    if (g_current_bgm == tag) return;
    char path[300];
    psp_data_path(path, sizeof(path), rel);

    SceUID fd = sceIoOpen(path, PSP_O_RDONLY, 0);
    if (fd < 0) return;

    uint32_t off = 0, sz = 0;
    if (parse_wav_fd(fd, &off, &sz) != 0) {
        sceIoClose(fd);
        return;
    }
    sceIoLseek32(fd, (int)off, PSP_SEEK_SET);

    sceKernelWaitSema(g_audio_sema, 1, NULL);
    close_bgm_locked();
    g_bgm_fd = fd;
    g_bgm_data_off = off;
    g_bgm_data_bytes = sz & ~1u;
    g_bgm_pos_bytes = 0;
    g_current_bgm = tag;
    sceKernelSignalSema(g_audio_sema, 1);
}

void audio_play_title_bgm(void) {
    start_wav_track("BGM/TITLE.WAV", -1);
}

void audio_play_story_bgm(int bgm_id) {
    if (bgm_id < 0) {
        audio_stop_bgm();
        return;
    }
    char rel[64];
    snprintf(rel, sizeof(rel), "BGM/B%02d.WAV", bgm_id);
    start_wav_track(rel, bgm_id);
}

void audio_stop_bgm(void) {
    if (g_audio_sema < 0) return;
    sceKernelWaitSema(g_audio_sema, 1, NULL);
    close_bgm_locked();
    sceKernelSignalSema(g_audio_sema, 1);
}

void audio_play_click(void) {
    if (!g_sfx_click.samples || g_audio_sema < 0) return;
    sceKernelWaitSema(g_audio_sema, 1, NULL);
    g_active_sfx = &g_sfx_click;
    g_sfx_pos = 0;
    sceKernelSignalSema(g_audio_sema, 1);
}

void audio_play_confirm(void) {
    if (!g_sfx_confirm.samples || g_audio_sema < 0) return;
    sceKernelWaitSema(g_audio_sema, 1, NULL);
    g_active_sfx = &g_sfx_confirm;
    g_sfx_pos = 0;
    sceKernelSignalSema(g_audio_sema, 1);
}
