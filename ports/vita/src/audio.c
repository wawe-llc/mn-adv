#include "audio.h"

#include <psp2/audioout.h>
#include <psp2/io/fcntl.h>
#include <psp2/kernel/threadmgr.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define AUDIO_FRAMES 1024
#define AUDIO_RATE   44100

static volatile int g_running = 0;
static SceUID g_thread = -1;
static SceUID g_mutex = -1;
static int g_port = -1;

static SceUID g_bgm_fd = -1;
static uint32_t g_data_off = 44;
static uint32_t g_data_sz = 0;
static uint32_t g_data_pos = 0;
static int g_cur_bgm = -2;

static int16_t *g_sfx_click = NULL;
static uint32_t g_sfx_click_frames = 0;
static int16_t *g_sfx_confirm = NULL;
static uint32_t g_sfx_confirm_frames = 0;

static int16_t *g_sfx_active = NULL;
static uint32_t g_sfx_active_frames = 0;
static uint32_t g_sfx_pos = 0;

static uint32_t le32(const uint8_t *p) {
    return (uint32_t)p[0] | ((uint32_t)p[1] << 8) |
           ((uint32_t)p[2] << 16) | ((uint32_t)p[3] << 24);
}

static int parse_wav(SceUID fd, uint32_t *out_off, uint32_t *out_sz) {
    uint8_t hdr[12];
    sceIoLseek32(fd, 0, SCE_SEEK_SET);
    if (sceIoRead(fd, hdr, 12) != 12) return -1;
    if (memcmp(hdr, "RIFF", 4) != 0 || memcmp(hdr + 8, "WAVE", 4) != 0) return -1;
    uint32_t pos = 12;
    for (int i = 0; i < 16; i++) {
        uint8_t ch[8];
        if (sceIoRead(fd, ch, 8) != 8) return -1;
        uint32_t sz = le32(ch + 4);
        pos += 8;
        if (memcmp(ch, "data", 4) == 0) {
            *out_off = pos;
            *out_sz = sz;
            return 0;
        }
        pos += (sz + 1u) & ~1u;
        sceIoLseek32(fd, (int)pos, SCE_SEEK_SET);
    }
    return -1;
}

static int16_t *load_sfx(const char *path, uint32_t *out_frames) {
    SceUID fd = sceIoOpen(path, SCE_O_RDONLY, 0);
    if (fd < 0) return NULL;
    uint32_t off = 0, sz = 0;
    if (parse_wav(fd, &off, &sz) != 0 || sz == 0) {
        sceIoClose(fd);
        return NULL;
    }
    int16_t *buf = (int16_t *)malloc(sz);
    if (!buf) { sceIoClose(fd); return NULL; }
    sceIoLseek32(fd, (int)off, SCE_SEEK_SET);
    int rd = sceIoRead(fd, buf, sz);
    sceIoClose(fd);
    if (rd <= 0) { free(buf); return NULL; }
    *out_frames = (uint32_t)rd / 4u; /* stereo s16 */
    return buf;
}

static int audio_thread(SceSize args, void *argp) {
    (void)args; (void)argp;
    static int16_t mix[AUDIO_FRAMES * 2];
    while (g_running) {
        memset(mix, 0, sizeof(mix));
        sceKernelLockMutex(g_mutex, 1, NULL);
        if (g_bgm_fd >= 0 && g_data_sz > 0) {
            uint8_t *dst = (uint8_t *)mix;
            uint32_t want = sizeof(mix);
            uint32_t filled = 0;
            while (filled < want) {
                uint32_t avail = g_data_sz - g_data_pos;
                if (avail == 0) {
                    g_data_pos = 0;
                    sceIoLseek32(g_bgm_fd, (int)g_data_off, SCE_SEEK_SET);
                    avail = g_data_sz;
                }
                uint32_t chunk = want - filled;
                if (chunk > avail) chunk = avail;
                int got = sceIoRead(g_bgm_fd, dst + filled, chunk);
                if (got <= 0) break;
                filled += (uint32_t)got;
                g_data_pos += (uint32_t)got;
            }
        }
        if (g_sfx_active && g_sfx_pos < g_sfx_active_frames) {
            for (int i = 0; i < AUDIO_FRAMES && g_sfx_pos < g_sfx_active_frames; i++, g_sfx_pos++) {
                int32_t l = (int32_t)mix[i * 2 + 0] + (int32_t)g_sfx_active[g_sfx_pos * 2 + 0];
                int32_t r = (int32_t)mix[i * 2 + 1] + (int32_t)g_sfx_active[g_sfx_pos * 2 + 1];
                if (l > 32767) l = 32767; else if (l < -32768) l = -32768;
                if (r > 32767) r = 32767; else if (r < -32768) r = -32768;
                mix[i * 2 + 0] = (int16_t)l;
                mix[i * 2 + 1] = (int16_t)r;
            }
            if (g_sfx_pos >= g_sfx_active_frames) g_sfx_active = NULL;
        }
        sceKernelUnlockMutex(g_mutex, 1);
        sceAudioOutOutput(g_port, mix);
    }
    return 0;
}

void audio_init(void) {
    g_mutex = sceKernelCreateMutex("mnadv_audio_mtx", 0, 0, NULL);
    g_port = sceAudioOutOpenPort(SCE_AUDIO_OUT_PORT_TYPE_BGM, AUDIO_FRAMES, AUDIO_RATE, SCE_AUDIO_OUT_MODE_STEREO);
    if (g_port < 0) return;
    int vols[2] = { SCE_AUDIO_VOLUME_0DB, SCE_AUDIO_VOLUME_0DB };
    sceAudioOutSetVolume(g_port, SCE_AUDIO_VOLUME_FLAG_L_CH | SCE_AUDIO_VOLUME_FLAG_R_CH, vols);
    g_sfx_click = load_sfx("app0:/DATA/SFX/CLICK.WAV", &g_sfx_click_frames);
    g_sfx_confirm = load_sfx("app0:/DATA/SFX/CONFIRM.WAV", &g_sfx_confirm_frames);
    g_running = 1;
    g_thread = sceKernelCreateThread("mnadv_audio", audio_thread, 0x10000100, 0x10000, 0, 0, NULL);
    if (g_thread >= 0) sceKernelStartThread(g_thread, 0, NULL);
}

void audio_shutdown(void) {
    g_running = 0;
    if (g_thread >= 0) {
        sceKernelWaitThreadEnd(g_thread, NULL, NULL);
        sceKernelDeleteThread(g_thread);
        g_thread = -1;
    }
    audio_stop_bgm();
    if (g_port >= 0) { sceAudioOutReleasePort(g_port); g_port = -1; }
    free(g_sfx_click); g_sfx_click = NULL;
    free(g_sfx_confirm); g_sfx_confirm = NULL;
    if (g_mutex >= 0) { sceKernelDeleteMutex(g_mutex); g_mutex = -1; }
}

static void start_bgm(const char *path, int tag) {
    sceKernelLockMutex(g_mutex, 1, NULL);
    if (g_cur_bgm == tag) { sceKernelUnlockMutex(g_mutex, 1); return; }
    if (g_bgm_fd >= 0) { sceIoClose(g_bgm_fd); g_bgm_fd = -1; }
    g_data_sz = 0;
    g_data_pos = 0;
    g_cur_bgm = -2;
    SceUID fd = sceIoOpen(path, SCE_O_RDONLY, 0);
    if (fd >= 0) {
        uint32_t off = 0, sz = 0;
        if (parse_wav(fd, &off, &sz) == 0 && sz > 0) {
            g_bgm_fd = fd;
            g_data_off = off;
            g_data_sz = sz;
            g_data_pos = 0;
            g_cur_bgm = tag;
            sceIoLseek32(g_bgm_fd, (int)off, SCE_SEEK_SET);
        } else {
            sceIoClose(fd);
        }
    }
    sceKernelUnlockMutex(g_mutex, 1);
}

void audio_play_title_bgm(void) { start_bgm("app0:/DATA/BGM/TITLE.WAV", -1); }

void audio_play_story_bgm(int bgm_id) {
    if (bgm_id < 0) { audio_stop_bgm(); return; }
    char path[64];
    snprintf(path, sizeof(path), "app0:/DATA/BGM/B%02d.WAV", bgm_id);
    start_bgm(path, bgm_id);
}

void audio_stop_bgm(void) {
    sceKernelLockMutex(g_mutex, 1, NULL);
    if (g_bgm_fd >= 0) { sceIoClose(g_bgm_fd); g_bgm_fd = -1; }
    g_data_sz = 0;
    g_data_pos = 0;
    g_cur_bgm = -2;
    sceKernelUnlockMutex(g_mutex, 1);
}

void audio_play_click(void) {
    if (!g_sfx_click || g_mutex < 0) return;
    sceKernelLockMutex(g_mutex, 1, NULL);
    g_sfx_active = g_sfx_click;
    g_sfx_active_frames = g_sfx_click_frames;
    g_sfx_pos = 0;
    sceKernelUnlockMutex(g_mutex, 1);
}

void audio_play_confirm(void) {
    if (!g_sfx_confirm || g_mutex < 0) return;
    sceKernelLockMutex(g_mutex, 1, NULL);
    g_sfx_active = g_sfx_confirm;
    g_sfx_active_frames = g_sfx_confirm_frames;
    g_sfx_pos = 0;
    sceKernelUnlockMutex(g_mutex, 1);
}
