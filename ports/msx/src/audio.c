#include "audio.h"
#include <stdlib.h>

/* MSX AY-3-8910 PSG via Z80 I/O ports 0xA0 (register) / 0xA1 (data) */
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
static unsigned char g_sfx = 0;

static void psg_wr(unsigned char reg, unsigned char val) {
    outp(0xA0, reg);
    outp(0xA1, val);
}

void audio_init(void) {
    psg_wr(7, 0xF8); /* Tone A, B, C enabled */
    psg_wr(8, 0);
    psg_wr(9, 0);
    psg_wr(10, 0);
}

void audio_play_title_bgm(void) {
    if (g_track == 0) return;
    g_track = 0; g_step = 0; g_tick = 0;
}

void audio_play_story_bgm(unsigned char bgm_id) {
    signed char t;
    if (bgm_id == 0xFF) { g_track = -1; psg_wr(8, 0); psg_wr(9, 0); return; }
    t = (signed char)(1 + (bgm_id % 5));
    if (t == g_track) return;
    g_track = t; g_step = 0; g_tick = 0;
}

void audio_play_click(void) {
    psg_wr(4, 150); psg_wr(5, 0); psg_wr(10, 11); g_sfx = 3;
}

void audio_play_confirm(void) {
    psg_wr(4, 113); psg_wr(5, 0); psg_wr(10, 12); g_sfx = 6;
}

void audio_update(void) {
    unsigned int fm, fb;
    if (g_sfx > 0) {
        g_sfx--;
        if (g_sfx == 3) { psg_wr(4, 85); psg_wr(5, 0); }
        else if (g_sfx == 0) psg_wr(10, 0);
    }
    if (g_track < 0) return;
    if (g_tick == 0) {
        fm = g_mel[g_track][g_step];
        fb = g_bass[g_track][g_step];
        if (fm) { psg_wr(0, fm & 0xFF); psg_wr(1, fm >> 8); psg_wr(8, 10); }
        else psg_wr(8, 0);
        if (fb) { psg_wr(2, fb & 0xFF); psg_wr(3, fb >> 8); psg_wr(9, 8); }
        g_step = (g_step + 1) & (TRACK_LEN - 1);
    } else if (g_tick == 10) {
        psg_wr(8, 6);
    }
    g_tick = (g_tick + 1 >= 14) ? 0 : (g_tick + 1);
}
