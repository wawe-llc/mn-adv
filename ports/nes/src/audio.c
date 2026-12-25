#include <nes.h>
#include "audio.h"

/* Authentic NES RP2A03 APU driver: Pulse 0 lead, Triangle bass, Pulse 1 UI SFX */
#define TRACK_LEN 16

/* 11-bit timer periods for NTSC 1.789773 MHz / (16 * freq) - 1 */
static const unsigned int g_mel[6][TRACK_LEN] = {
    { 380, 338, 284, 253, 213, 253, 284, 338, 380, 284, 253, 189, 213, 253, 284, 338 },
    { 426, 380, 338, 284, 253, 284, 338, 380, 338, 284, 213, 253, 284, 338, 380, 426 },
    { 338, 284, 253, 225, 189, 225, 253, 284, 338, 253, 284, 338, 380, 338, 284, 338 },
    { 507, 426, 380, 338, 284, 338, 380, 426, 507, 380, 338, 284, 253, 284, 338, 507 },
    { 284, 253, 213, 189, 169, 189, 213, 253, 213, 189, 169, 142, 169, 189, 213, 253 },
    { 569, 507, 426, 380, 338, 380, 426, 507, 426, 380, 338, 380, 426, 507, 569, 569 },
};

static const unsigned int g_bass[6][TRACK_LEN] = {
    { 380, 0, 380, 0, 507, 0, 507, 0, 426, 0, 426, 0, 507, 0, 380, 0 },
    { 426, 0, 426, 0, 380, 0, 380, 0, 507, 0, 507, 0, 426, 0, 426, 0 },
    { 338, 0, 338, 0, 380, 0, 380, 0, 426, 0, 426, 0, 507, 0, 338, 0 },
    { 507, 0, 507, 0, 569, 0, 569, 0, 426, 0, 507, 0, 569, 0, 507, 0 },
    { 284, 0, 284, 0, 338, 0, 338, 0, 380, 0, 380, 0, 284, 0, 284, 0 },
    { 569, 0, 569, 0, 507, 0, 507, 0, 569, 0, 569, 0, 507, 0, 569, 0 },
};

static signed char g_track = -1;
static unsigned char g_step = 0;
static unsigned char g_tick = 0;
static unsigned char g_sfx = 0;

static void set_pulse(unsigned char ch, unsigned int per, unsigned char duty_vol) {
    APU.pulse[ch].control = duty_vol;
    APU.pulse[ch].ramp = 0x08;
    APU.pulse[ch].period_low = (unsigned char)(per & 0xFFu);
    APU.pulse[ch].len_period_high = (unsigned char)(0x08u | ((per >> 8) & 0x07u));
}

static void set_tri(unsigned int per) {
    APU.triangle.counter = 0xFF;
    APU.triangle.period_low = (unsigned char)(per & 0xFFu);
    APU.triangle.len_period_high = (unsigned char)(0x08u | ((per >> 8) & 0x07u));
}

void audio_init(void) {
    APU.status = 0x07; /* Enable Pulse 0, Pulse 1, Triangle */
    APU.pulse[0].control = 0x30;
    APU.pulse[1].control = 0x30;
    APU.triangle.counter = 0x00;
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
        APU.pulse[0].control = 0x30;
        APU.triangle.counter = 0x00;
        return;
    }
    t = (signed char)(1 + (bgm_id % 5));
    if (t == g_track) return;
    g_track = t;
    g_step = 0;
    g_tick = 0;
}

void audio_play_click(void) {
    set_pulse(1, 150, 0xB6);
    g_sfx = 4;
}

void audio_play_confirm(void) {
    set_pulse(1, 113, 0xB8);
    g_sfx = 8;
}

void audio_update(void) {
    unsigned int fm;
    unsigned int fb;

    if (g_sfx > 0) {
        g_sfx--;
        if (g_sfx == 4) set_pulse(1, 84, 0xB6);
        else if (g_sfx == 0) APU.pulse[1].control = 0x30;
    }
    if (g_track < 0) return;
    if (g_tick == 0) {
        fm = g_mel[g_track][g_step];
        fb = g_bass[g_track][g_step];
        if (fm) set_pulse(0, fm, 0x76); /* 25% duty, vol 6 */
        else APU.pulse[0].control = 0x30;
        if (fb) set_tri(fb);
        g_step = (unsigned char)((g_step + 1) & (TRACK_LEN - 1));
    } else if (g_tick == 12) {
        APU.pulse[0].control = 0x72;
    }
    g_tick = (unsigned char)((g_tick + 1 >= 18) ? 0 : (g_tick + 1));
}
