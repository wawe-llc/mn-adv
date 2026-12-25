#include "audio.h"

/* HuC6280 6-channel Wavetable PSG ($0800-$0809) */
#define PSG_SEL   (*(volatile unsigned char *)0x0800)
#define PSG_PAN   (*(volatile unsigned char *)0x0801)
#define PSG_F_LO  (*(volatile unsigned char *)0x0802)
#define PSG_F_HI  (*(volatile unsigned char *)0x0803)
#define PSG_CTRL  (*(volatile unsigned char *)0x0804)
#define PSG_CPAN  (*(volatile unsigned char *)0x0805)
#define PSG_DATA  (*(volatile unsigned char *)0x0806)

#define TRACK_LEN 16

/* 12-bit period values for 3.58 MHz / (32 * freq) */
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

static const unsigned char g_wave[32] = {
    16, 19, 22, 24, 26, 28, 29, 30, 30, 29, 28, 26, 24, 21, 18, 15,
    13, 10,  7,  5,  3,  2,  1,  1,  2,  4,  6,  8, 10, 12, 14, 15,
};

static signed char g_track = -1;
static unsigned char g_step = 0;
static unsigned char g_tick = 0;
static unsigned char g_sfx = 0;

static void load_wave(unsigned char ch) {
    unsigned char i;
    PSG_SEL = ch;
    PSG_CTRL = 0x40; /* reset waveform index */
    PSG_CTRL = 0x00;
    for (i = 0; i < 32; i++) PSG_DATA = g_wave[i];
    PSG_CPAN = 0xEE;
}

static void set_ch(unsigned char ch, unsigned int per, unsigned char vol) {
    PSG_SEL = ch;
    PSG_F_LO = (unsigned char)(per & 0xFFu);
    PSG_F_HI = (unsigned char)((per >> 8) & 0x0Fu);
    PSG_CTRL = (unsigned char)(0x80u | (vol & 0x1Fu));
}

void audio_init(void) {
    PSG_PAN = 0xFF;
    load_wave(0);
    load_wave(1);
    load_wave(2);
    set_ch(0, 0, 0);
    set_ch(1, 0, 0);
    set_ch(2, 0, 0);
}

void audio_play_title_bgm(void) {
    if (g_track == 0) return;
    g_track = 0;
    g_step = 0;
    g_tick = 0;
}

void audio_play_story_bgm(unsigned char bgm_id) {
    signed char t;
    if (bgm_id == 0xFFu) {
        g_track = -1;
        PSG_SEL = 0; PSG_CTRL = 0;
        PSG_SEL = 1; PSG_CTRL = 0;
        return;
    }
    t = (signed char)(1 + (bgm_id % 5));
    if (t == g_track) return;
    g_track = t;
    g_step = 0;
    g_tick = 0;
}

void audio_play_click(void) {
    set_ch(2, 150, 22);
    g_sfx = 4;
}

void audio_play_confirm(void) {
    set_ch(2, 113, 24);
    g_sfx = 8;
}

void audio_update(void) {
    unsigned int fm;
    unsigned int fb;

    if (g_sfx > 0) {
        g_sfx--;
        if (g_sfx == 4) set_ch(2, 85, 22);
        else if (g_sfx == 0) { PSG_SEL = 2; PSG_CTRL = 0; }
    }
    if (g_track < 0) return;
    if (g_tick == 0) {
        fm = g_mel[g_track][g_step];
        fb = g_bass[g_track][g_step];
        if (fm) set_ch(0, fm, 20);
        else { PSG_SEL = 0; PSG_CTRL = 0; }
        if (fb) set_ch(1, fb, 16);
        g_step = (unsigned char)((g_step + 1) & (TRACK_LEN - 1));
    } else if (g_tick == 12) {
        PSG_SEL = 0; PSG_CTRL = 0x90;
    }
    g_tick = (unsigned char)((g_tick + 1 >= 18) ? 0 : (g_tick + 1));
}
