#include "audio.h"
#include <dc/sound/sound.h>
#include <dc/sound/stream.h>
#include <dc/sound/sfxmgr.h>
#include <kos/fs.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <malloc.h>

#define BGM_BUF_BYTES 32768

static snd_stream_hnd_t g_stream = SND_STREAM_INVALID;
static file_t g_bgm_fd = FILEHND_INVALID;
static uint32_t g_data_offset = 44;
static uint32_t g_data_size = 0;
static uint32_t g_data_pos = 0;
static uint8_t *g_stream_buf = NULL;
static int g_current_bgm = -2; /* -2 = none, -1 = title, >=0 = story bgm id */

static sfxhnd_t g_sfx_click = SFXHND_INVALID;
static sfxhnd_t g_sfx_confirm = SFXHND_INVALID;

static int parse_wav_header(file_t fd, uint32_t *out_offset, uint32_t *out_size) {
    uint8_t hdr[12];
    fs_seek(fd, 0, SEEK_SET);
    if (fs_read(fd, hdr, 12) != 12) return -1;
    if (memcmp(hdr, "RIFF", 4) != 0 || memcmp(hdr + 8, "WAVE", 4) != 0) return -1;

    uint32_t pos = 12;
    for (int iter = 0; iter < 16; iter++) {
        uint8_t chdr[8];
        if (fs_read(fd, chdr, 8) != 8) return -1;
        uint32_t csize = (uint32_t)chdr[4] | ((uint32_t)chdr[5] << 8) |
                         ((uint32_t)chdr[6] << 16) | ((uint32_t)chdr[7] << 24);
        pos += 8;
        if (memcmp(chdr, "data", 4) == 0) {
            *out_offset = pos;
            *out_size = csize;
            return 0;
        }
        uint32_t skip = (csize + 1u) & ~1u;
        fs_seek(fd, (off_t)skip, SEEK_CUR);
        pos += skip;
    }
    return -1;
}

static void *bgm_stream_cb(snd_stream_hnd_t hnd, int bytes_req, int *bytes_recv) {
    (void)hnd;
    if (g_bgm_fd == FILEHND_INVALID || g_data_size == 0 || !g_stream_buf) {
        *bytes_recv = 0;
        return NULL;
    }

    int want = bytes_req;
    if (want > BGM_BUF_BYTES) want = BGM_BUF_BYTES;

    int filled = 0;
    while (filled < want) {
        uint32_t avail = g_data_size - g_data_pos;
        if (avail == 0) {
            g_data_pos = 0;
            fs_seek(g_bgm_fd, (off_t)g_data_offset, SEEK_SET);
            avail = g_data_size;
        }
        int chunk = want - filled;
        if ((uint32_t)chunk > avail) chunk = (int)avail;
        ssize_t got = fs_read(g_bgm_fd, g_stream_buf + filled, (size_t)chunk);
        if (got <= 0) break;
        filled += (int)got;
        g_data_pos += (uint32_t)got;
    }

    *bytes_recv = filled;
    return g_stream_buf;
}

void audio_init(void) {
    snd_stream_init();
    g_stream_buf = (uint8_t *)memalign(32, BGM_BUF_BYTES);
    g_stream = snd_stream_alloc(bgm_stream_cb, BGM_BUF_BYTES);
    g_sfx_click = snd_sfx_load("/cd/SFX/CLICK.WAV");
    g_sfx_confirm = snd_sfx_load("/cd/SFX/CONFIRM.WAV");
}

void audio_shutdown(void) {
    audio_stop_bgm();
    if (g_stream != SND_STREAM_INVALID) {
        snd_stream_destroy(g_stream);
        g_stream = SND_STREAM_INVALID;
    }
    if (g_stream_buf) {
        free(g_stream_buf);
        g_stream_buf = NULL;
    }
    snd_sfx_unload_all();
    snd_stream_shutdown();
}

static void start_wav_track(const char *path, int tag) {
    if (g_current_bgm == tag) return;
    audio_stop_bgm();

    file_t fd = fs_open(path, O_RDONLY);
    if (fd == FILEHND_INVALID) {
        printf("audio: failed to open %s\n", path);
        return;
    }
    if (parse_wav_header(fd, &g_data_offset, &g_data_size) != 0) {
        printf("audio: bad wav %s\n", path);
        fs_close(fd);
        return;
    }

    g_bgm_fd = fd;
    g_data_pos = 0;
    fs_seek(g_bgm_fd, (off_t)g_data_offset, SEEK_SET);
    g_current_bgm = tag;

    if (g_stream != SND_STREAM_INVALID) {
        snd_stream_start(g_stream, 22050, 0);
        snd_stream_volume(g_stream, 200);
    }
}

void audio_play_title_bgm(void) {
    start_wav_track("/cd/BGM/TITLE.WAV", -1);
}

void audio_play_story_bgm(int bgm_id) {
    if (bgm_id < 0) {
        audio_stop_bgm();
        return;
    }
    char path[64];
    snprintf(path, sizeof(path), "/cd/BGM/B%02d.WAV", bgm_id);
    start_wav_track(path, bgm_id);
}

void audio_stop_bgm(void) {
    if (g_stream != SND_STREAM_INVALID && g_current_bgm != -2) {
        snd_stream_stop(g_stream);
    }
    if (g_bgm_fd != FILEHND_INVALID) {
        fs_close(g_bgm_fd);
        g_bgm_fd = FILEHND_INVALID;
    }
    g_data_size = 0;
    g_data_pos = 0;
    g_current_bgm = -2;
}

void audio_poll(void) {
    if (g_stream != SND_STREAM_INVALID && g_current_bgm != -2) {
        snd_stream_poll(g_stream);
    }
}

void audio_play_click(void) {
    if (g_sfx_click != SFXHND_INVALID) {
        snd_sfx_play(g_sfx_click, 210, 128);
    }
}

void audio_play_confirm(void) {
    if (g_sfx_confirm != SFXHND_INVALID) {
        snd_sfx_play(g_sfx_confirm, 220, 128);
    }
}
