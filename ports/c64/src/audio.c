#include "audio.h"

/* Commodore 64 SID ($D400-$D418) 3-voice Mongolian pentatonic BGM + pulse SFX */
#define SID ((volatile unsigned char *)0xD400u)
#define TRACK_LEN 16

static const unsigned int g_mel[6][TRACK_LEN] = {
    { 4923, 5526, 6572, 7377, 8773, 7377, 6572, 5526, 4923, 6572, 7377, 9846, 8773, 7377, 6572, 5526 },
    { 4387, 4923, 5526, 6572, 7377, 6572, 5526, 4923, 5526, 6572, 8773, 7377, 6572, 5526, 4923, 4387 },
    { 5526, 6572, 7377, 8280, 9846, 8280, 7377, 6572, 5526, 7377, 6572, 5526, 4923, 5526, 6572, 5526 },
    { 3689, 4387, 4923, 5526, 6572, 5526, 4923, 4387, 3689, 4923, 5526, 6572, 7377, 6572, 5526, 3689 },
    { 6572, 7377, 8773, 9846, 11052,9846, 8773, 7377, 8773, 9846, 11052,13144,11052,9846, 8773, 7377 },
    { 3286, 3689, 4387, 4923, 5526, 4923, 4387, 3689, 4387, 4923, 5526, 4923, 4387, 3689, 3286, 3286 },
};

static const unsigned int g_bass[6][TRACK_LEN] = {
    { 2461, 0, 2461, 0, 1844, 0, 1844, 0, 2193, 0, 2193, 0, 1844, 0, 2461, 0 },
    { 2193, 0, 2193, 0, 2461, 0, 2461, 0, 1844, 0, 1844, 0, 2193, 0, 2193, 0 },
    { 2763, 0, 2763, 0, 2461, 0, 2461, 0, 2193, 0, 2193, 0, 1844, 0, 2763, 0 },
    { 1844, 0, 1844, 0, 1643, 0, 1643, 0, 2193, 0, 1844, 0, 1643, 0, 1844, 0 },
    { 3286, 0, 3286, 0, 2763, 0, 2763, 0, 2461, 0, 2461, 0, 3286, 0, 3286, 0 },
    { 1643, 0, 1643, 0, 1844, 0, 1844, 0, 1643, 0, 1643, 0, 1844, 0, 1643, 0 },
};

static signed char g_track = -1;
static unsigned char g_step = 0;
static unsigned char g_tick = 0;
static unsigned char g_sfx = 0;

void audio_init(void) {
    unsigned char i;
    for (i = 0; i <= 24; i++) SID[i] = 0;
    SID[24] = 0x0F; /* master volume max */
    /* Voice 1: triangle melody */
    SID[5] = 0x19; SID[6] = 0x6A;
    /* Voice 2: pulse bass */
    SID[9] = 0x08; SID[10] = 0x00;
    SID[12] = 0x2A; SID[13] = 0x48;
    /* Voice 3: pulse SFX */
    SID[16] = 0x08; SID[17] = 0x00;
    SID[19] = 0x04; SID[20] = 0x00;
}

void audio_play_title_bgm(void) {
    if (g_track == 0) return;
    g_track = 0; g_step = 0; g_tick = 0;
}

void audio_play_story_bgm(unsigned char bgm_id) {
    signed char t;
    if (bgm_id == 0xFFu) {
        g_track = -1;
        SID[4] = 0x10;
        SID[11] = 0x40;
        return;
    }
    t = (signed char)(1 + (bgm_id % 5));
    if (t == g_track) return;
    g_track = t; g_step = 0; g_tick = 0;
}

void audio_play_click(void) {
    SID[14] = (unsigned char)(14000u & 0xFFu);
    SID[15] = (unsigned char)(14000u >> 8);
    SID[18] = 0x41; /* pulse gate on */
    g_sfx = 3;
}

void audio_play_confirm(void) {
    SID[14] = (unsigned char)(11052u & 0xFFu);
    SID[15] = (unsigned char)(11052u >> 8);
    SID[18] = 0x41;
    g_sfx = 7;
}

void audio_update(void) {
    unsigned int fm, fb;
    if (g_sfx > 0) {
        g_sfx--;
        if (g_sfx == 4) {
            SID[14] = (unsigned char)(16560u & 0xFFu);
            SID[15] = (unsigned char)(16560u >> 8);
        } else if (g_sfx == 0) {
            SID[18] = 0x40; /* gate off */
        }
    }
    if (g_track < 0) return;
    if (g_tick == 0) {
        fm = g_mel[g_track][g_step];
        fb = g_bass[g_track][g_step];
        if (fm) {
            SID[0] = (unsigned char)(fm & 0xFFu);
            SID[1] = (unsigned char)(fm >> 8);
            SID[4] = 0x11; /* triangle gate on */
        } else {
            SID[4] = 0x10;
        }
        if (fb) {
            SID[7] = (unsigned char)(fb & 0xFFu);
            SID[8] = (unsigned char)(fb >> 8);
            SID[11] = 0x41; /* pulse gate on */
        } else {
            SID[11] = 0x40;
        }
        g_step = (unsigned char)((g_step + 1) & (TRACK_LEN - 1));
    } else if (g_tick == 12) {
        SID[4] = 0x10;
        SID[11] = 0x40;
    }
    g_tick = (g_tick + 1 >= 18) ? 0 : (unsigned char)(g_tick + 1);
}
