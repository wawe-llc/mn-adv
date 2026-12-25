#include "audio.h"

/* 6 Mongolian pentatonic tracks played on the SN76489 PSG (ch 0 lead, ch 1 bass, ch 2 SFX). */
#define TRACK_LEN 16

static const u16 g_melodies[6][TRACK_LEN] = {
    /* 0: Title steppe theme (D pentatonic) */
    { 294, 330, 392, 440, 523, 440, 392, 330, 294, 392, 440, 587, 523, 440, 392, 330 },
    /* 1: Peaceful prairie */
    { 262, 294, 330, 392, 440, 392, 330, 294, 330, 392, 523, 440, 392, 330, 294, 262 },
    /* 2: Academy courtyard */
    { 330, 392, 440, 494, 587, 494, 440, 392, 330, 440, 392, 330, 294, 330, 392, 330 },
    /* 3: Dusk wind */
    { 220, 262, 294, 330, 392, 330, 294, 262, 220, 294, 330, 392, 440, 392, 330, 220 },
    /* 4: Lively festival */
    { 392, 440, 523, 587, 659, 587, 523, 440, 523, 587, 659, 784, 659, 587, 523, 440 },
    /* 5: Evening hush */
    { 196, 220, 262, 294, 330, 294, 262, 220, 262, 294, 330, 294, 262, 220, 196, 196 },
};

static const u16 g_basses[6][TRACK_LEN] = {
    { 147, 0, 147, 0, 110, 0, 110, 0, 131, 0, 131, 0, 110, 0, 147, 0 },
    { 131, 0, 131, 0, 147, 0, 147, 0, 110, 0, 110, 0, 131, 0, 131, 0 },
    { 165, 0, 165, 0, 147, 0, 147, 0, 131, 0, 131, 0, 110, 0, 165, 0 },
    { 110, 0, 110, 0, 98,  0, 98,  0, 131, 0, 110, 0, 98,  0, 110, 0 },
    { 196, 0, 196, 0, 165, 0, 165, 0, 147, 0, 147, 0, 196, 0, 196, 0 },
    { 98,  0, 98,  0, 110, 0, 110, 0, 98,  0, 98,  0, 110, 0, 98,  0 },
};

static s16 g_track = -1;
static u16 g_step = 0;
static u16 g_tick = 0;
static u16 g_sfx_timer = 0;

void audio_init(void) {
    PSG_setEnvelope(0, 15);
    PSG_setEnvelope(1, 15);
    PSG_setEnvelope(2, 15);
    PSG_setEnvelope(3, 15);
}

void audio_play_title_bgm(void) {
    if (g_track == 0) return;
    g_track = 0;
    g_step = 0;
    g_tick = 0;
}

void audio_play_story_bgm(s16 bgm_id) {
    if (bgm_id < 0) {
        g_track = -1;
        PSG_setEnvelope(0, 15);
        PSG_setEnvelope(1, 15);
        return;
    }
    s16 t = (s16)(1 + (bgm_id % 5));
    if (t == g_track) return;
    g_track = t;
    g_step = 0;
    g_tick = 0;
}

void audio_play_click(void) {
    PSG_setFrequency(2, 740);
    PSG_setEnvelope(2, 8);
    g_sfx_timer = 4;
}

void audio_play_confirm(void) {
    PSG_setFrequency(2, 988);
    PSG_setEnvelope(2, 6);
    g_sfx_timer = 8;
}

void audio_update(void) {
    if (g_sfx_timer > 0) {
        g_sfx_timer--;
        if (g_sfx_timer == 4) PSG_setFrequency(2, 1318);
        else if (g_sfx_timer == 0) PSG_setEnvelope(2, 15);
    }

    if (g_track < 0) return;
    if (g_tick == 0) {
        u16 f_lead = g_melodies[g_track][g_step];
        u16 f_bass = g_basses[g_track][g_step];
        if (f_lead) {
            PSG_setFrequency(0, f_lead);
            PSG_setEnvelope(0, 9);
        } else {
            PSG_setEnvelope(0, 15);
        }
        if (f_bass) {
            PSG_setFrequency(1, f_bass);
            PSG_setEnvelope(1, 10);
        }
        g_step = (g_step + 1) & (TRACK_LEN - 1);
    } else if (g_tick == 12) {
        PSG_setEnvelope(0, 12);
    }
    g_tick = (g_tick + 1 >= 18) ? 0 : (g_tick + 1);
}
