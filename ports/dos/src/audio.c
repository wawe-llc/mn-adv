#include "audio.h"

#include <pc.h>
#include <stdint.h>

/* AdLib / Sound Blaster OPL2 FM driver (0x388/0x389) + PC Speaker UI SFX */
#define OPL_ADDR 0x388
#define OPL_DATA 0x389
#define TRACK_LEN 16

static const uint16_t g_mel[6][TRACK_LEN] = {
    { 294, 330, 392, 440, 523, 440, 392, 330, 294, 392, 440, 587, 523, 440, 392, 330 },
    { 262, 294, 330, 392, 440, 392, 330, 294, 330, 392, 523, 440, 392, 330, 294, 262 },
    { 330, 392, 440, 494, 587, 494, 440, 392, 330, 440, 392, 330, 294, 330, 392, 330 },
    { 220, 262, 294, 330, 392, 330, 294, 262, 220, 294, 330, 392, 440, 392, 330, 220 },
    { 392, 440, 523, 587, 659, 587, 523, 440, 523, 587, 659, 784, 659, 587, 523, 440 },
    { 196, 220, 262, 294, 330, 294, 262, 220, 262, 294, 330, 294, 262, 220, 196, 196 },
};

static const uint16_t g_bass[6][TRACK_LEN] = {
    { 147, 0, 147, 0, 110, 0, 110, 0, 131, 0, 131, 0, 110, 0, 147, 0 },
    { 131, 0, 131, 0, 147, 0, 147, 0, 110, 0, 110, 0, 131, 0, 131, 0 },
    { 165, 0, 165, 0, 147, 0, 147, 0, 131, 0, 131, 0, 110, 0, 165, 0 },
    { 110, 0, 110, 0, 98,  0, 98,  0, 131, 0, 110, 0, 98,  0, 110, 0 },
    { 196, 0, 196, 0, 165, 0, 165, 0, 147, 0, 147, 0, 196, 0, 196, 0 },
    { 98,  0, 98,  0, 110, 0, 110, 0, 98,  0, 98,  0, 110, 0, 98,  0 },
};

static int g_track = -1;
static int g_step = 0;
static int g_tick = 0;
static int g_sfx_timer = 0;

static void opl_wr(uint8_t reg, uint8_t val) {
    outportb(OPL_ADDR, reg);
    for (int i = 0; i < 6; i++) (void)inportb(OPL_ADDR);
    outportb(OPL_DATA, val);
    for (int i = 0; i < 35; i++) (void)inportb(OPL_ADDR);
}

static void opl_voice_setup(uint8_t mod_off, uint8_t car_off) {
    opl_wr(0x20 + mod_off, 0x01);
    opl_wr(0x40 + mod_off, 0x10);
    opl_wr(0x60 + mod_off, 0xF0);
    opl_wr(0x80 + mod_off, 0x77);
    opl_wr(0x20 + car_off, 0x01);
    opl_wr(0x40 + car_off, 0x08);
    opl_wr(0x60 + car_off, 0xF2);
    opl_wr(0x80 + car_off, 0x75);
}

static void opl_note(uint8_t ch, uint16_t freq, int on) {
    uint16_t fnum = (uint16_t)(((uint32_t)freq * 131072u) / 49716u / 2u);
    uint8_t blk = 4;
    while (fnum > 1023u && blk < 7) { fnum >>= 1; blk++; }
    opl_wr(0xA0 + ch, (uint8_t)(fnum & 0xFFu));
    opl_wr(0xB0 + ch, (uint8_t)((on ? 0x20u : 0x00u) | (blk << 2) | ((fnum >> 8) & 0x03u)));
}

static void spk_tone(uint16_t freq) {
    if (freq == 0) {
        outportb(0x61, (uint8_t)(inportb(0x61) & 0xFCu));
        return;
    }
    uint16_t div = (uint16_t)(1193180u / freq);
    outportb(0x43, 0xB6);
    outportb(0x42, (uint8_t)(div & 0xFFu));
    outportb(0x42, (uint8_t)(div >> 8));
    outportb(0x61, (uint8_t)(inportb(0x61) | 0x03u));
}

void audio_init(void) {
    for (uint8_t r = 1; r < 0xF6; r++) opl_wr(r, 0);
    opl_voice_setup(0x00, 0x03); /* ch 0 */
    opl_voice_setup(0x01, 0x04); /* ch 1 */
}

void audio_shutdown(void) {
    opl_note(0, 262, 0);
    opl_note(1, 131, 0);
    spk_tone(0);
}

void audio_play_title_bgm(void) {
    if (g_track == 0) return;
    g_track = 0; g_step = 0; g_tick = 0;
}

void audio_play_story_bgm(int bgm_id) {
    if (bgm_id < 0) {
        g_track = -1;
        opl_note(0, 262, 0);
        opl_note(1, 131, 0);
        return;
    }
    int t = 1 + (bgm_id % 5);
    if (t == g_track) return;
    g_track = t; g_step = 0; g_tick = 0;
}

void audio_play_click(void) {
    spk_tone(784);
    g_sfx_timer = 3;
}

void audio_play_confirm(void) {
    spk_tone(1047);
    g_sfx_timer = 6;
}

void audio_update(void) {
    if (g_sfx_timer > 0) {
        g_sfx_timer--;
        if (g_sfx_timer == 3) spk_tone(1319);
        else if (g_sfx_timer == 0) spk_tone(0);
    }
    if (g_track < 0) return;
    if (g_tick == 0) {
        uint16_t fm = g_mel[g_track][g_step];
        uint16_t fb = g_bass[g_track][g_step];
        if (fm) opl_note(0, fm, 1); else opl_note(0, 262, 0);
        if (fb) opl_note(1, fb, 1);
        g_step = (g_step + 1) & (TRACK_LEN - 1);
    } else if (g_tick == 12) {
        opl_note(0, 262, 0);
    }
    g_tick = (g_tick + 1 >= 18) ? 0 : (g_tick + 1);
}
