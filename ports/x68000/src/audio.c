#include "audio.h"
#include <x68k/iocs.h>
#include <stdio.h>
#include <stdlib.h>

#define ADPCM_CHUNK_SZ 32768u
#define ADPCM_MODE_15K 0x0403

static FILE *g_bgm_file = NULL;
static uint8_t *g_adpcm_buf = NULL;
static int g_cur_bgm_id = -99;
static int g_playing = 0;

static void opm_write(uint8_t reg, uint8_t val) {
    for (int t = 0; t < 128; t++) {
        if ((_iocs_opmsns() & 0x80) == 0) break;
    }
    _iocs_opmset(reg, val);
}

static void opm_setup_chime_patch(void) {
    /* Channel 7: gentle bell/koto UI pluck */
    opm_write(0x0F, 0x00); /* LFO noise off */
    opm_write(0x18, 0x00);
    opm_write(0x27, 0xC0 | 0x04); /* RL both, FB=0, CON=4 (2-op pairs) */
    opm_write(0x3F, 0x00); /* PMS/AMS off */
    /* Op M1 (slot 0 -> +0x00 on ch7 = +7) */
    opm_write(0x47, 0x02); /* DT1=0, MUL=2 */
    opm_write(0x67, 0x1A); /* TL=26 */
    opm_write(0x87, 0x1F); /* KS=0, AR=31 */
    opm_write(0xA7, 0x10); /* D1R=16 */
    opm_write(0xC7, 0x06); /* D2R=6 */
    opm_write(0xE7, 0x48); /* D1L=4, RR=8 */
    /* Op C1 (slot 2 -> +0x10 on ch7 = +7+16=0x17) */
    opm_write(0x57, 0x01); /* MUL=1 */
    opm_write(0x77, 0x18); /* TL=24 */
    opm_write(0x97, 0x1F); /* AR=31 */
    opm_write(0xB7, 0x0D); /* D1R=13 */
    opm_write(0xD7, 0x05); /* D2R=5 */
    opm_write(0xF7, 0x49); /* D1L=4, RR=9 */
    /* Op M2 & C2 muted */
    opm_write(0x6F, 0x7F);
    opm_write(0x7F, 0x7F);
}

void audio_init(void) {
    g_adpcm_buf = (uint8_t *)malloc(ADPCM_CHUNK_SZ);
    g_cur_bgm_id = -99;
    g_playing = 0;
    opm_setup_chime_patch();
}

void audio_stop_bgm(void) {
    _iocs_adpcmmod(0);
    if (g_bgm_file) {
        fclose(g_bgm_file);
        g_bgm_file = NULL;
    }
    g_playing = 0;
    g_cur_bgm_id = -99;
}

void audio_shutdown(void) {
    audio_stop_bgm();
    opm_write(0x08, 0x07); /* key off ch7 */
    if (g_adpcm_buf) {
        free(g_adpcm_buf);
        g_adpcm_buf = NULL;
    }
}

static void start_bgm_file(const char *path, int id) {
    if (g_cur_bgm_id == id && g_playing) return;
    audio_stop_bgm();
    if (!g_adpcm_buf) return;
    g_bgm_file = fopen(path, "rb");
    if (!g_bgm_file) return;
    g_cur_bgm_id = id;
    g_playing = 1;
    audio_poll();
}

void audio_play_title_bgm(void) {
    start_bgm_file("DATA\\BGM\\TITLE.PCM", -1);
}

void audio_play_story_bgm(int bgm_id) {
    if (bgm_id < 0) {
        audio_stop_bgm();
        return;
    }
    char path[32];
    snprintf(path, sizeof(path), "DATA\\BGM\\B%02d.PCM", bgm_id);
    start_bgm_file(path, bgm_id);
}

void audio_poll(void) {
    if (!g_playing || !g_bgm_file || !g_adpcm_buf) return;
    if (_iocs_adpcmsns() != 0) return;

    size_t rd = fread(g_adpcm_buf, 1, ADPCM_CHUNK_SZ, g_bgm_file);
    if (rd == 0) {
        fseek(g_bgm_file, 0, SEEK_SET);
        rd = fread(g_adpcm_buf, 1, ADPCM_CHUNK_SZ, g_bgm_file);
    }
    if (rd > 0) {
        _iocs_adpcmout(g_adpcm_buf, ADPCM_MODE_15K, (int)rd);
    }
}

void audio_play_click(void) {
    opm_write(0x08, 0x07); /* key off */
    opm_write(0x2F, 0x4A); /* KC: A4 */
    opm_write(0x37, 0x00);
    opm_write(0x08, 0x78 | 0x07); /* key on ch7 */
}

void audio_play_confirm(void) {
    opm_write(0x08, 0x07); /* key off */
    opm_write(0x2F, 0x56); /* KC: E5 */
    opm_write(0x37, 0x00);
    opm_write(0x08, 0x78 | 0x07); /* key on ch7 */
}
