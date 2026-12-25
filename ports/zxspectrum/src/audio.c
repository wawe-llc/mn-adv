#include <sound.h>
#include <stdlib.h>
#include "audio.h"

/* ZX Spectrum: 48K beeper SFX + safe 128K AY-3-8912 PSG ($FFFD / $BFFD) */
#define TRACK_LEN 16

static const unsigned int g_mel[6][TRACK_LEN] = {
    { 381, 339, 285, 254, 214, 254, 285, 339, 381, 285, 254, 190, 214, 254, 285, 339 },
    { 427, 381, 339, 285, 254, 285, 339, 381, 339, 285, 214, 254, 285, 339, 381, 427 },
    { 339, 285, 254, 226, 190, 226, 254, 285, 339, 254, 285, 339, 381, 339, 285, 339 },
    { 508, 427, 381, 339, 285, 339, 381, 427, 508, 381, 339, 285, 254, 285, 339, 508 },
    { 285, 254, 214, 190, 170, 190, 214, 254, 214, 190, 170, 143, 170, 190, 214, 254 },
    { 570, 508, 427, 381, 339, 381, 427, 508, 427, 381, 339, 381, 427, 508, 570, 570 },
};

static const unsigned int g_bass[6][TRACK_LEN] = {
    { 762, 0, 762, 0, 1016, 0, 1016, 0, 854, 0, 854, 0, 1016, 0, 762, 0 },
    { 854, 0, 854, 0, 762,  0, 762,  0, 1016,0, 1016,0, 854,  0, 854, 0 },
    { 678, 0, 678, 0, 762,  0, 762,  0, 854, 0, 854, 0, 1016, 0, 678, 0 },
    { 1016,0, 1016,0, 1140, 0, 1140, 0, 854, 0, 1016,0, 1140, 0, 1016,0 },
    { 570, 0, 570, 0, 678,  0, 678,  0, 762, 0, 762, 0, 570,  0, 570, 0 },
    { 1140,0, 1140,0, 1016, 0, 1016, 0, 1140,0, 1140,0, 1016, 0, 1140,0 },
};

static signed char g_track = -1;
static unsigned char g_step = 0;
static unsigned char g_tick = 0;

static void ay_wr(unsigned char reg, unsigned char val) {
    outp(0xFFFDu, reg);
    outp(0xBFFDu, val);
}

void audio_init(void) {
    ay_wr(7, 0xF8);
    ay_wr(8, 0);
    ay_wr(9, 0);
    ay_wr(10, 0);
}

void audio_play_title_bgm(void) {
    if (g_track == 0) return;
    g_track = 0; g_step = 0; g_tick = 0;
}

void audio_play_story_bgm(unsigned char bgm_id) {
    signed char t;
    if (bgm_id == 0xFFu) { g_track = -1; ay_wr(8, 0); ay_wr(9, 0); return; }
    t = (signed char)(1 + (bgm_id % 5));
    if (t == g_track) return;
    g_track = t; g_step = 0; g_tick = 0;
}

void audio_play_click(void) {
    bit_beep(12, 320);
}

void audio_play_confirm(void) {
    bit_beep(18, 260);
    bit_beep(22, 180);
}

void audio_update(void) {
    unsigned int fm, fb;
    if (g_track < 0) return;
    if (g_tick == 0) {
        fm = g_mel[g_track][g_step];
        fb = g_bass[g_track][g_step];
        if (fm) { ay_wr(0, (unsigned char)(fm & 0xFFu)); ay_wr(1, (unsigned char)(fm >> 8)); ay_wr(8, 10); }
        else ay_wr(8, 0);
        if (fb) { ay_wr(2, (unsigned char)(fb & 0xFFu)); ay_wr(3, (unsigned char)(fb >> 8)); ay_wr(9, 8); }
        g_step = (unsigned char)((g_step + 1) & (TRACK_LEN - 1));
    } else if (g_tick == 12) {
        ay_wr(8, 6);
    }
    g_tick = (g_tick + 1 >= 18) ? 0 : (unsigned char)(g_tick + 1);
}
