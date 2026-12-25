#include "audio.h"
#include "story.h"

#include <conio.h>

/* NEC PC-9801 YM2203 OPN (0x188/0x18A) SSG/PSG channels + 8253 Beeper SFX */
#define OPN_ADDR 0x188
#define OPN_DATA 0x18A
#define TRACK_LEN 16

/* SSG period = 124800 / freq (for ~2 MHz OPN clock / 16) */
static const u16 g_mel[6][TRACK_LEN] = {
    { 424, 378, 318, 284, 239, 284, 318, 378, 424, 318, 284, 213, 239, 284, 318, 378 },
    { 476, 424, 378, 318, 284, 318, 378, 424, 378, 318, 239, 284, 318, 378, 424, 476 },
    { 378, 318, 284, 253, 213, 253, 284, 318, 378, 284, 318, 378, 424, 378, 318, 378 },
    { 567, 476, 424, 378, 318, 378, 424, 476, 567, 424, 378, 318, 284, 318, 378, 567 },
    { 318, 284, 239, 213, 189, 213, 239, 284, 239, 213, 189, 159, 189, 213, 239, 284 },
    { 637, 567, 476, 424, 378, 424, 476, 567, 476, 424, 378, 424, 476, 567, 637, 637 },
};

static const u16 g_bass[6][TRACK_LEN] = {
    { 849, 0, 849, 0, 1135, 0, 1135, 0, 953, 0, 953, 0, 1135, 0, 849, 0 },
    { 953, 0, 953, 0, 849,  0, 849,  0, 1135,0, 1135,0, 953,  0, 953, 0 },
    { 756, 0, 756, 0, 849,  0, 849,  0, 953, 0, 953, 0, 1135, 0, 756, 0 },
    { 1135,0, 1135,0, 1273, 0, 1273, 0, 953, 0, 1135,0, 1273, 0, 1135,0 },
    { 637, 0, 637, 0, 756,  0, 756,  0, 849, 0, 849, 0, 637,  0, 637, 0 },
    { 1273,0, 1273,0, 1135, 0, 1135, 0, 1273,0, 1273,0, 1135, 0, 1273,0 },
};

static int g_track = -1;
static int g_step = 0;
static int g_tick = 0;
static int g_sfx = 0;

static void opn_wr(u8 reg, u8 val) {
    outp(OPN_ADDR, reg);
    outp(OPN_DATA, val);
}

static void beeper_set(u16 div) {
    if (div == 0) {
        outp(0x37, 0x07); /* Beeper OFF */
        return;
    }
    outp(0x77, 0x76);
    outp(0x3FDB, (u8)(div & 0xFFu));
    outp(0x3FDB, (u8)(div >> 8));
    outp(0x37, 0x06); /* Beeper ON */
}

void audio_init(void) {
    opn_wr(0x07, 0x3C); /* Enable SSG tone A & B */
    opn_wr(0x08, 0);
    opn_wr(0x09, 0);
    beeper_set(0);
}

void audio_shutdown(void) {
    opn_wr(0x08, 0);
    opn_wr(0x09, 0);
    beeper_set(0);
}

void audio_play_title_bgm(void) {
    if (g_track == 0) return;
    g_track = 0; g_step = 0; g_tick = 0;
}

void audio_play_story_bgm(int bgm_id) {
    int t;
    if (bgm_id < 0) {
        g_track = -1;
        opn_wr(0x08, 0);
        opn_wr(0x09, 0);
        return;
    }
    t = 1 + (bgm_id % 5);
    if (t == g_track) return;
    g_track = t; g_step = 0; g_tick = 0;
}

void audio_play_click(void) {
    beeper_set(2500);
    g_sfx = 3;
}

void audio_play_confirm(void) {
    beeper_set(1900);
    g_sfx = 6;
}

void audio_update(void) {
    u16 fm, fb;
    if (g_sfx > 0) {
        g_sfx--;
        if (g_sfx == 3) beeper_set(1500);
        else if (g_sfx == 0) beeper_set(0);
    }
    if (g_track < 0) return;
    if (g_tick == 0) {
        fm = g_mel[g_track][g_step];
        fb = g_bass[g_track][g_step];
        if (fm) { opn_wr(0x00, (u8)(fm & 0xFFu)); opn_wr(0x01, (u8)(fm >> 8)); opn_wr(0x08, 10); }
        else opn_wr(0x08, 0);
        if (fb) { opn_wr(0x02, (u8)(fb & 0xFFu)); opn_wr(0x03, (u8)(fb >> 8)); opn_wr(0x09, 8); }
        g_step = (g_step + 1) & (TRACK_LEN - 1);
    } else if (g_tick == 12) {
        opn_wr(0x08, 6);
    }
    g_tick = (g_tick + 1 >= 18) ? 0 : (g_tick + 1);
}
