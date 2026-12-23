#include "audio.h"
#include "cdio.h"
#include "data_toc.h"
#include <eris/low/soundbox.h>

static int g_cur_bgm_track = -1;
static int g_sfx_timer = 0;
static int g_sfx_kind = 0;

static const uint8_t g_tri_wave[32] = {
    0, 2, 4, 6, 8, 10, 12, 14,
    16, 18, 20, 22, 24, 26, 28, 30,
    30, 28, 26, 24, 22, 20, 18, 16,
    14, 12, 10, 8, 6, 4, 2, 0
};

void audio_init(void) {
    eris_low_psg_set_main_volume(12, 12);
    for (int ch = 0; ch < 6; ch++) {
        eris_low_psg_set_channel((uint8_t)ch);
        eris_low_psg_set_balance(15, 15);
        eris_low_psg_set_volume(0, 0, 0);
        if (ch < 4) {
            for (int i = 0; i < 32; i++) {
                eris_low_psg_waveform_data(g_tri_wave[i]);
            }
        }
    }
    eris_low_cdda_set_volume(58, 58);
    g_cur_bgm_track = -1;
    g_sfx_timer = 0;
}

static void play_cdda_track_idx(int track_idx) {
    if (track_idx < 0 || track_idx >= PCFX_CDDA_COUNT) {
        audio_stop_bgm();
        return;
    }
    if (g_cur_bgm_track == track_idx) return;
    g_cur_bgm_track = track_idx;
    cdio_cdda_play(g_cdda_tracks[track_idx].start_lba, g_cdda_tracks[track_idx].frame_count);
}

void audio_play_title_bgm(void) {
    play_cdda_track_idx(0); /* Track 2: title-theme */
}

void audio_play_story_bgm(int bgm_id) {
    if (bgm_id < 0) {
        audio_stop_bgm();
        return;
    }
    play_cdda_track_idx(1 + bgm_id); /* Tracks 3..7 */
}

void audio_stop_bgm(void) {
    if (g_cur_bgm_track >= 0) {
        cdio_cdda_stop();
        g_cur_bgm_track = -1;
    }
}

void audio_play_click(void) {
    eris_low_psg_set_channel(0);
    eris_low_psg_set_freq(127); /* ~880 Hz */
    eris_low_psg_set_volume(18, 1, 0);
    g_sfx_kind = 1;
    g_sfx_timer = 3;
}

void audio_play_confirm(void) {
    eris_low_psg_set_channel(0);
    eris_low_psg_set_freq(170); /* ~659 Hz */
    eris_low_psg_set_volume(20, 1, 0);
    g_sfx_kind = 2;
    g_sfx_timer = 6;
}

void audio_play_error(void) {
    eris_low_psg_set_channel(0);
    eris_low_psg_set_freq(508); /* ~220 Hz */
    eris_low_psg_set_volume(20, 1, 0);
    g_sfx_kind = 3;
    g_sfx_timer = 8;
}

void audio_poll(void) {
    if (g_sfx_timer > 0) {
        g_sfx_timer--;
        if (g_sfx_kind == 2 && g_sfx_timer == 3) {
            eris_low_psg_set_channel(0);
            eris_low_psg_set_freq(113); /* ~988 Hz two-tone chime */
            eris_low_psg_set_volume(20, 1, 0);
        } else if (g_sfx_timer == 0) {
            eris_low_psg_set_channel(0);
            eris_low_psg_set_volume(0, 0, 0);
            g_sfx_kind = 0;
        }
    }
}
