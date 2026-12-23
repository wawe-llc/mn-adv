#include "audio.h"
#include "cdio.h"
#include "render.h"
#include "save.h"
#include "story.h"

#include <yaul.h>

static SatStory g_story;
static SatUiState g_ui;

static void show_toast(const char *ja_msg, const char *zh_msg) {
    g_ui.toast_msg = (g_ui.locale == MNADV_LOCALE_ZH) ? zh_msg : ja_msg;
    g_ui.toast_timer = 120;
}

static void enter_gameplay(uint32_t node_id) {
    g_ui.mode = SCREEN_GAMEPLAY;
    g_ui.node_id = (node_id < g_story.node_count) ? node_id : 0;
    g_ui.choice_cursor = 0;
    g_ui.hide_ui = 0;
    g_ui.text_page = 0;
    g_ui.text_pages_total = render_count_text_pages(&g_story, g_ui.node_id);
    render_sync_scene(&g_story, &g_ui);
    const SatStoryNode *n = story_node(&g_story, g_ui.node_id);
    if (n) audio_play_story_bgm(n->bgm_id);
}

static void switch_locale(SatScreenMode qr_return_mode) {
    int next_loc = (g_ui.locale == MNADV_LOCALE_JA) ? MNADV_LOCALE_ZH : MNADV_LOCALE_JA;
    if (story_load(&g_story, next_loc) == 0) {
        g_ui.locale = next_loc;
        int in_story = (g_ui.mode == SCREEN_GAMEPLAY || g_ui.mode == SCREEN_PAUSE ||
                        (g_ui.mode == SCREEN_STEAM_QR && qr_return_mode != SCREEN_TITLE));
        if (in_story) {
            if (g_ui.node_id >= g_story.node_count) g_ui.node_id = 0;
            g_ui.text_page = 0;
            g_ui.text_pages_total = render_count_text_pages(&g_story, g_ui.node_id);
            render_sync_scene(&g_story, &g_ui);
            const SatStoryNode *n = story_node(&g_story, g_ui.node_id);
            if (n) audio_play_story_bgm(n->bgm_id);
        }
    }
}

void user_init(void) {
    vdp2_tvmd_display_res_set(VDP2_TVMD_INTERLACE_NONE, VDP2_TVMD_HORZ_NORMAL_A,
        VDP2_TVMD_VERT_240);
    vdp2_scrn_back_color_set(VDP2_VRAM_ADDR(3, 0x01FFFE), RGB1555(1, 2, 4, 7));
    smpc_peripheral_init();
}

int main(void) {
    sat_cd_init();
    audio_init();
    save_init();

    if (render_init() != 0) {
        for (;;) {
            vdp2_sync();
            vdp2_sync_wait();
        }
    }
    if (story_load(&g_story, MNADV_LOCALE_JA) != 0) {
        for (;;) {
            vdp2_sync();
            vdp2_sync_wait();
        }
    }

    g_ui.mode = SCREEN_TITLE;
    g_ui.locale = MNADV_LOCALE_JA;
    g_ui.has_save = save_has_data();
    render_load_title();
    audio_play_title_bgm();

    uint16_t prev_raw = 0;
    SatScreenMode qr_return_mode = SCREEN_TITLE;
    smpc_peripheral_digital_t digital;

    for (;;) {
        smpc_peripheral_process();
        smpc_peripheral_digital_port(1, &digital);
        uint16_t cur = digital.connected ? digital.held.raw : 0;
        uint16_t pressed = cur & (uint16_t)~prev_raw;
        prev_raw = cur;

        if (g_ui.toast_timer > 0) {
            g_ui.toast_timer--;
            if (g_ui.toast_timer == 0) g_ui.toast_msg = NULL;
        }

        if (g_ui.mode == SCREEN_TITLE) {
            if (pressed & PERIPHERAL_DIGITAL_UP) {
                g_ui.title_cursor = (g_ui.title_cursor + 3) % 4;
                audio_play_click();
            } else if (pressed & PERIPHERAL_DIGITAL_DOWN) {
                g_ui.title_cursor = (g_ui.title_cursor + 1) % 4;
                audio_play_click();
            } else if (pressed & (PERIPHERAL_DIGITAL_A | PERIPHERAL_DIGITAL_C | PERIPHERAL_DIGITAL_START)) {
                if (g_ui.title_cursor == 0) {
                    audio_play_confirm();
                    enter_gameplay(0);
                } else if (g_ui.title_cursor == 1) {
                    int loc = 0;
                    uint32_t nid = 0;
                    if (save_read(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if (loc != g_ui.locale) {
                            story_load(&g_story, loc);
                            g_ui.locale = loc;
                        }
                        enter_gameplay(nid);
                    } else {
                        show_toast("セーブがありません", "未找到存档");
                    }
                } else if (g_ui.title_cursor == 2) {
                    audio_play_click();
                    switch_locale(qr_return_mode);
                } else {
                    audio_play_confirm();
                    qr_return_mode = SCREEN_TITLE;
                    g_ui.mode = SCREEN_STEAM_QR;
                }
            } else if (pressed & PERIPHERAL_DIGITAL_Y) {
                audio_play_click();
                switch_locale(qr_return_mode);
            }
        } else if (g_ui.mode == SCREEN_GAMEPLAY) {
            const SatStoryNode *n = story_node(&g_story, g_ui.node_id);
            if (pressed & PERIPHERAL_DIGITAL_START) {
                audio_play_click();
                g_ui.mode = SCREEN_PAUSE;
                g_ui.pause_cursor = 0;
            } else if (pressed & PERIPHERAL_DIGITAL_B) {
                g_ui.hide_ui = !g_ui.hide_ui;
            } else if (pressed & PERIPHERAL_DIGITAL_X) {
                if (save_write(g_ui.locale, g_ui.node_id) == 0) {
                    g_ui.has_save = 1;
                    audio_play_confirm();
                    show_toast("セーブしました", "已存档");
                }
            } else if (pressed & PERIPHERAL_DIGITAL_Y) {
                audio_play_click();
                switch_locale(qr_return_mode);
            } else if (n && !g_ui.hide_ui) {
                if (n->choice_count > 0) {
                    int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                    if (pressed & PERIPHERAL_DIGITAL_UP) {
                        g_ui.choice_cursor = (g_ui.choice_cursor + cnt - 1) % cnt;
                        audio_play_click();
                    } else if (pressed & PERIPHERAL_DIGITAL_DOWN) {
                        g_ui.choice_cursor = (g_ui.choice_cursor + 1) % cnt;
                        audio_play_click();
                    } else if (pressed & (PERIPHERAL_DIGITAL_A | PERIPHERAL_DIGITAL_C)) {
                        if (g_ui.text_page + 1u < g_ui.text_pages_total) {
                            g_ui.text_page++;
                        } else {
                            uint16_t next_id = n->edges[g_ui.choice_cursor];
                            audio_play_confirm();
                            if (next_id < g_story.node_count) enter_gameplay(next_id);
                        }
                    }
                } else if (pressed & (PERIPHERAL_DIGITAL_A | PERIPHERAL_DIGITAL_C)) {
                    if (g_ui.text_page + 1u < g_ui.text_pages_total) {
                        g_ui.text_page++;
                    } else if (story_is_terminal(n) || n->edges[0] >= g_story.node_count) {
                        audio_play_confirm();
                        render_load_title();
                        audio_play_title_bgm();
                        qr_return_mode = SCREEN_TITLE;
                        g_ui.mode = SCREEN_STEAM_QR;
                    } else {
                        enter_gameplay(n->edges[0]);
                    }
                }
            } else if (g_ui.hide_ui && (pressed & (PERIPHERAL_DIGITAL_A | PERIPHERAL_DIGITAL_C))) {
                g_ui.hide_ui = 0;
            }
        } else if (g_ui.mode == SCREEN_PAUSE) {
            if (pressed & (PERIPHERAL_DIGITAL_B | PERIPHERAL_DIGITAL_START)) {
                audio_play_click();
                g_ui.mode = SCREEN_GAMEPLAY;
            } else if (pressed & PERIPHERAL_DIGITAL_UP) {
                g_ui.pause_cursor = (g_ui.pause_cursor + 5) % 6;
                audio_play_click();
            } else if (pressed & PERIPHERAL_DIGITAL_DOWN) {
                g_ui.pause_cursor = (g_ui.pause_cursor + 1) % 6;
                audio_play_click();
            } else if (pressed & (PERIPHERAL_DIGITAL_A | PERIPHERAL_DIGITAL_C)) {
                if (g_ui.pause_cursor == 0) {
                    g_ui.mode = SCREEN_GAMEPLAY;
                } else if (g_ui.pause_cursor == 1) {
                    if (save_write(g_ui.locale, g_ui.node_id) == 0) {
                        g_ui.has_save = 1;
                        show_toast("セーブしました", "已存档");
                    }
                    g_ui.mode = SCREEN_GAMEPLAY;
                } else if (g_ui.pause_cursor == 2) {
                    int loc = 0;
                    uint32_t nid = 0;
                    if (save_read(&loc, &nid) == 0) {
                        if (loc != g_ui.locale) {
                            story_load(&g_story, loc);
                            g_ui.locale = loc;
                        }
                        enter_gameplay(nid);
                        show_toast("ロードしました", "已读档");
                    } else {
                        show_toast("セーブがありません", "未找到存档");
                    }
                } else if (g_ui.pause_cursor == 3) {
                    switch_locale(qr_return_mode);
                } else if (g_ui.pause_cursor == 4) {
                    qr_return_mode = SCREEN_PAUSE;
                    g_ui.mode = SCREEN_STEAM_QR;
                } else {
                    g_ui.mode = SCREEN_TITLE;
                    g_ui.title_cursor = 0;
                    g_ui.has_save = save_has_data();
                    render_load_title();
                    audio_play_title_bgm();
                }
            }
        } else if (g_ui.mode == SCREEN_STEAM_QR) {
            if (pressed & PERIPHERAL_DIGITAL_Y) {
                switch_locale(qr_return_mode);
            } else if (pressed & (PERIPHERAL_DIGITAL_A | PERIPHERAL_DIGITAL_B |
                                  PERIPHERAL_DIGITAL_C | PERIPHERAL_DIGITAL_START)) {
                g_ui.mode = qr_return_mode;
            }
        }

        render_frame(&g_story, &g_ui);
        g_ui.frame_counter++;
    }

    return 0;
}
