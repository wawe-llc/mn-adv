#include "audio.h"
#include <libdragon.h>
#include <stdio.h>

#define CH_BGM 0
#define CH_SFX 1

static wav64_t *g_bgm = NULL;
static wav64_t *g_sfx_click = NULL;
static wav64_t *g_sfx_confirm = NULL;
static int g_cur_bgm_id = -99;

void audio_sys_init(void) {
    audio_init(22050, 4);
    mixer_init(8);

    wav64_loadparms_t sfx_parms = { .streaming_mode = WAV64_STREAMING_NONE };
    g_sfx_click = wav64_load("rom:/sfx/click.wav64", &sfx_parms);
    g_sfx_confirm = wav64_load("rom:/sfx/confirm.wav64", &sfx_parms);
}

void audio_sys_poll(void) {
    mixer_try_play();
}

static void play_bgm_file(const char *path, int tag_id) {
    if (g_cur_bgm_id == tag_id && g_bgm != NULL) return;
    if (g_bgm) {
        mixer_ch_stop(CH_BGM);
        wav64_close(g_bgm);
        g_bgm = NULL;
    }
    g_bgm = wav64_load(path, NULL);
    if (g_bgm) {
        wav64_set_loop(g_bgm, true);
        wav64_play(g_bgm, CH_BGM);
        mixer_ch_set_vol(CH_BGM, 0.72f, 0.72f);
        g_cur_bgm_id = tag_id;
    }
}

void audio_play_title_bgm(void) {
    play_bgm_file("rom:/bgm/title.wav64", -1);
}

void audio_play_story_bgm(int bgm_id) {
    if (bgm_id < 0) {
        if (g_bgm) {
            mixer_ch_stop(CH_BGM);
            wav64_close(g_bgm);
            g_bgm = NULL;
        }
        g_cur_bgm_id = -99;
        return;
    }
    char path[48];
    snprintf(path, sizeof(path), "rom:/bgm/b%02d.wav64", bgm_id);
    play_bgm_file(path, bgm_id);
}

void audio_play_click(void) {
    if (g_sfx_click) {
        wav64_play(g_sfx_click, CH_SFX);
        mixer_ch_set_vol(CH_SFX, 0.85f, 0.85f);
    }
}

void audio_play_confirm(void) {
    if (g_sfx_confirm) {
        wav64_play(g_sfx_confirm, CH_SFX);
        mixer_ch_set_vol(CH_SFX, 0.90f, 0.90f);
    }
}
