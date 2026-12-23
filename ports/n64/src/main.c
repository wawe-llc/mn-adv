#include <libdragon.h>
#include <stdio.h>
#include "story.h"
#include "save.h"
#include "audio.h"
#include "render.h"

static void show_toast(N64UiState *ui, const char *ja_msg, const char *zh_msg) {
    ui->toast_msg = (ui->locale == MNADV_LOCALE_ZH) ? zh_msg : ja_msg;
    ui->toast_timer = 110;
}

static void enter_gameplay(N64Story *story, N64UiState *ui, uint32_t node_id) {
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = (node_id < story->node_count) ? node_id : 0;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    ui->page_index = 0;
    render_sync_scene(story, ui);
    const N64StoryNode *n = story_node(story, ui->node_id);
    if (n) audio_play_story_bgm(n->bgm_id);
}

static void switch_locale(N64Story *story, N64UiState *ui) {
    int next_loc = (ui->locale == MNADV_LOCALE_JA) ? MNADV_LOCALE_ZH : MNADV_LOCALE_JA;
    if (story_load(story, next_loc) == 0) {
        ui->locale = next_loc;
        ui->page_index = 0;
        bool in_title_bg = (ui->mode == SCREEN_TITLE) ||
            (ui->mode == SCREEN_STEAM_QR && ui->return_mode == SCREEN_TITLE);
        if (!in_title_bg) {
            if (ui->node_id >= story->node_count) ui->node_id = 0;
            render_sync_scene(story, ui);
            const N64StoryNode *n = story_node(story, ui->node_id);
            if (n) audio_play_story_bgm(n->bgm_id);
        }
    }
}

int main(void) {
    display_init(RESOLUTION_320x240, DEPTH_16_BPP, 2, GAMMA_NONE, FILTERS_RESAMPLE);
    dfs_init(DFS_DEFAULT_LOCATION);
    rdpq_init();
    joypad_init();

    save_init();

    N64Story story = {0};
    if (story_load(&story, MNADV_LOCALE_JA) != 0) {
        return 1;
    }

    if (render_init() != 0) {
        return 1;
    }

    audio_sys_init();

    N64UiState ui = {
        .mode = SCREEN_TITLE,
        .return_mode = SCREEN_TITLE,
        .locale = MNADV_LOCALE_JA,
        .title_cursor = 0,
        .has_save = save_has_data() ? 1 : 0,
        .pause_cursor = 0,
        .choice_cursor = 0,
        .hide_ui = 0,
        .node_id = 0,
        .page_index = 0,
        .page_count = 1,
        .toast_msg = NULL,
        .toast_timer = 0,
    };

    render_load_title();
    render_rebuild_ui(&story, &ui);
    audio_play_title_bgm();

    int prev_dir_y = 0;

    for (;;) {
        audio_sys_poll();
        joypad_poll();
        joypad_buttons_t pressed = joypad_get_buttons_pressed(JOYPAD_PORT_1);
        joypad_inputs_t inputs = joypad_get_inputs(JOYPAD_PORT_1);

        int dir_y = 0;
        if (inputs.stick_y > 42) dir_y = -1;
        else if (inputs.stick_y < -42) dir_y = 1;

        bool up = pressed.d_up || (dir_y < 0 && prev_dir_y >= 0);
        bool down = pressed.d_down || (dir_y > 0 && prev_dir_y <= 0);
        prev_dir_y = dir_y;

        int dirty = 0;
        if (ui.toast_timer > 0) {
            ui.toast_timer--;
            if (ui.toast_timer == 0) {
                ui.toast_msg = NULL;
                dirty = 1;
            }
        }

        if (ui.mode == SCREEN_TITLE) {
            if (up) {
                ui.title_cursor = (ui.title_cursor + 3) % 4;
                audio_play_click();
                dirty = 1;
            } else if (down) {
                ui.title_cursor = (ui.title_cursor + 1) % 4;
                audio_play_click();
                dirty = 1;
            } else if (pressed.a || pressed.start) {
                if (ui.title_cursor == 0) {
                    audio_play_confirm();
                    enter_gameplay(&story, &ui, 0);
                    dirty = 1;
                } else if (ui.title_cursor == 1) {
                    uint32_t loc = 0, nid = 0;
                    if (save_read(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if ((int)loc != ui.locale) {
                            story_load(&story, (int)loc);
                            ui.locale = (int)loc;
                        }
                        enter_gameplay(&story, &ui, nid);
                    } else {
                        show_toast(&ui, "SRAM セーブが見つかりません", "未在 SRAM 找到存档");
                    }
                    dirty = 1;
                } else if (ui.title_cursor == 2) {
                    audio_play_click();
                    switch_locale(&story, &ui);
                    dirty = 1;
                } else {
                    audio_play_confirm();
                    ui.return_mode = SCREEN_TITLE;
                    ui.mode = SCREEN_STEAM_QR;
                    dirty = 1;
                }
            } else if (pressed.r) {
                audio_play_click();
                switch_locale(&story, &ui);
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_GAMEPLAY) {
            const N64StoryNode *n = story_node(&story, ui.node_id);
            if (pressed.start) {
                audio_play_click();
                ui.mode = SCREEN_PAUSE;
                ui.pause_cursor = 0;
                dirty = 1;
            } else if (pressed.b) {
                ui.hide_ui = !ui.hide_ui;
                dirty = 1;
            } else if (pressed.z) {
                if (save_write((uint32_t)ui.locale, ui.node_id) == 0) {
                    ui.has_save = 1;
                    audio_play_confirm();
                    show_toast(&ui, "SRAM にセーブしました", "已保存至 SRAM");
                } else {
                    show_toast(&ui, "SRAM セーブが見つかりません", "未在 SRAM 找到存档");
                }
                dirty = 1;
            } else if (pressed.r) {
                audio_play_click();
                switch_locale(&story, &ui);
                dirty = 1;
            } else if (n && !ui.hide_ui) {
                if (n->choice_count > 0) {
                    int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                    if (up) {
                        ui.choice_cursor = (ui.choice_cursor + cnt - 1) % cnt;
                        audio_play_click();
                        dirty = 1;
                    } else if (down) {
                        ui.choice_cursor = (ui.choice_cursor + 1) % cnt;
                        audio_play_click();
                        dirty = 1;
                    } else if (pressed.a) {
                        uint16_t next_id = n->edges[ui.choice_cursor];
                        audio_play_confirm();
                        if (next_id < story.node_count) {
                            enter_gameplay(&story, &ui, next_id);
                        }
                        dirty = 1;
                    }
                } else if (pressed.a) {
                    if (ui.page_index + 1 < ui.page_count) {
                        ui.page_index++;
                        audio_play_click();
                        dirty = 1;
                    } else if (story_is_terminal(n) || n->edges[0] >= story.node_count) {
                        audio_play_confirm();
                        ui.return_mode = SCREEN_GAMEPLAY;
                        ui.mode = SCREEN_STEAM_QR;
                        dirty = 1;
                    } else {
                        audio_play_click();
                        enter_gameplay(&story, &ui, n->edges[0]);
                        dirty = 1;
                    }
                }
            }
        } else if (ui.mode == SCREEN_PAUSE) {
            if (up) {
                ui.pause_cursor = (ui.pause_cursor + 5) % 6;
                audio_play_click();
                dirty = 1;
            } else if (down) {
                ui.pause_cursor = (ui.pause_cursor + 1) % 6;
                audio_play_click();
                dirty = 1;
            } else if (pressed.b || pressed.start) {
                audio_play_click();
                ui.mode = SCREEN_GAMEPLAY;
                dirty = 1;
            } else if (pressed.a) {
                if (ui.pause_cursor == 0) {
                    audio_play_click();
                    ui.mode = SCREEN_GAMEPLAY;
                    dirty = 1;
                } else if (ui.pause_cursor == 1) {
                    if (save_write((uint32_t)ui.locale, ui.node_id) == 0) {
                        ui.has_save = 1;
                        audio_play_confirm();
                        show_toast(&ui, "SRAM にセーブしました", "已保存至 SRAM");
                    } else {
                        show_toast(&ui, "SRAM セーブが見つかりません", "未在 SRAM 找到存档");
                    }
                    dirty = 1;
                } else if (ui.pause_cursor == 2) {
                    uint32_t loc = 0, nid = 0;
                    if (save_read(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if ((int)loc != ui.locale) {
                            story_load(&story, (int)loc);
                            ui.locale = (int)loc;
                        }
                        enter_gameplay(&story, &ui, nid);
                        show_toast(&ui, "SRAM からロードしました", "已从 SRAM 读取存档");
                    } else {
                        show_toast(&ui, "SRAM セーブが見つかりません", "未在 SRAM 找到存档");
                    }
                    dirty = 1;
                } else if (ui.pause_cursor == 3) {
                    audio_play_click();
                    switch_locale(&story, &ui);
                    dirty = 1;
                } else if (ui.pause_cursor == 4) {
                    audio_play_confirm();
                    ui.return_mode = SCREEN_PAUSE;
                    ui.mode = SCREEN_STEAM_QR;
                    dirty = 1;
                } else {
                    audio_play_confirm();
                    ui.mode = SCREEN_TITLE;
                    ui.title_cursor = 0;
                    render_load_title();
                    audio_play_title_bgm();
                    dirty = 1;
                }
            }
        } else if (ui.mode == SCREEN_STEAM_QR) {
            if (pressed.r) {
                audio_play_click();
                switch_locale(&story, &ui);
                dirty = 1;
            } else if (pressed.a || pressed.b || pressed.start) {
                audio_play_click();
                ui.mode = ui.return_mode;
                dirty = 1;
            }
        }

        if (dirty) {
            render_rebuild_ui(&story, &ui);
        }
        render_frame(&ui);
    }

    render_shutdown();
    story_free(&story);
    return 0;
}
