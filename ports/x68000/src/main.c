#include "story.h"
#include "render.h"
#include "audio.h"
#include "save.h"
#include "input.h"
#include <x68k/iocs.h>
#include <stdio.h>

static void show_toast(MnadvUiState *ui, const char *ja_msg, const char *zh_msg) {
    ui->toast_msg = (ui->locale == MNADV_LOCALE_ZH) ? zh_msg : ja_msg;
    ui->toast_timer = 90;
}

static void enter_gameplay(MnadvStory *story, MnadvUiState *ui, uint32_t node_id) {
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = (node_id < story->node_count) ? node_id : 0;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    render_sync_scene(story, ui);
    const MnadvStoryNode *n = story_node(story, ui->node_id);
    if (n) audio_play_story_bgm(n->bgm_id);
}

static void switch_locale(MnadvStory *story, MnadvUiState *ui) {
    int next_loc = (ui->locale == MNADV_LOCALE_JA) ? MNADV_LOCALE_ZH : MNADV_LOCALE_JA;
    if (story_load(story, next_loc) == 0) {
        ui->locale = next_loc;
        if (ui->mode != SCREEN_TITLE) {
            if (ui->node_id >= story->node_count) ui->node_id = 0;
            render_sync_scene(story, ui);
            const MnadvStoryNode *n = story_node(story, ui->node_id);
            if (n) audio_play_story_bgm(n->bgm_id);
        }
    }
}

static void wait_vblank_tick(void) {
    volatile uint8_t *gpip = (volatile uint8_t *)0xE88001;
    uint32_t spin = 0;
    while ((*gpip & 0x10u) == 0 && ++spin < 40000u) {}
    spin = 0;
    while ((*gpip & 0x10u) != 0 && ++spin < 60000u) {}
}

int main(void) {
    MnadvStory story = {0};
    if (story_load(&story, MNADV_LOCALE_JA) != 0) {
        printf("Fatal: failed to load DATA\\STORY_JA.BIN\n");
        return 1;
    }

    if (render_init() != 0) {
        printf("Fatal: render_init failed\n");
        story_free(&story);
        return 1;
    }

    audio_init();

    MnadvUiState ui = {
        .mode = SCREEN_TITLE,
        .locale = MNADV_LOCALE_JA,
        .title_cursor = 0,
        .has_save = save_has_valid(),
        .pause_cursor = 0,
        .choice_cursor = 0,
        .hide_ui = 0,
        .node_id = 0,
        .toast_msg = NULL,
        .toast_timer = 0,
    };

    render_load_title();
    render_draw_frame(&story, &ui);
    audio_play_title_bgm();

    Mc2ScreenMode qr_return_mode = SCREEN_TITLE;

    for (;;) {
        wait_vblank_tick();
        audio_poll();
        uint32_t pressed = input_poll_pressed();
        int dirty = 0;

        if (ui.toast_timer > 0) {
            ui.toast_timer--;
            if (ui.toast_timer == 0) {
                ui.toast_msg = NULL;
                dirty = 1;
            }
        }

        if (ui.mode == SCREEN_TITLE) {
            if (pressed & BTN_UP) {
                ui.title_cursor = (ui.title_cursor + 3) % 4;
                audio_play_click();
                dirty = 1;
            } else if (pressed & BTN_DOWN) {
                ui.title_cursor = (ui.title_cursor + 1) % 4;
                audio_play_click();
                dirty = 1;
            } else if (pressed & (BTN_A | BTN_START)) {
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
                        show_toast(&ui, "セーブが見つかりません", "未找到存档");
                    }
                    dirty = 1;
                } else if (ui.title_cursor == 2) {
                    audio_play_click();
                    switch_locale(&story, &ui);
                    dirty = 1;
                } else {
                    audio_play_confirm();
                    qr_return_mode = SCREEN_TITLE;
                    ui.mode = SCREEN_STEAM_QR;
                    dirty = 1;
                }
            } else if (pressed & BTN_LANG) {
                audio_play_click();
                switch_locale(&story, &ui);
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_GAMEPLAY) {
            const MnadvStoryNode *n = story_node(&story, ui.node_id);
            if (pressed & BTN_START) {
                audio_play_click();
                ui.mode = SCREEN_PAUSE;
                ui.pause_cursor = 0;
                dirty = 1;
            } else if (pressed & BTN_B) {
                ui.hide_ui = !ui.hide_ui;
                dirty = 1;
            } else if (pressed & BTN_SAVE) {
                if (save_write((uint32_t)ui.locale, ui.node_id) == 0) {
                    ui.has_save = 1;
                    audio_play_confirm();
                    show_toast(&ui, "セーブしました (MNADVSAV.DAT)", "已保存至硬盘 (MNADVSAV.DAT)");
                } else {
                    show_toast(&ui, "セーブに失敗しました", "存档失败");
                }
                dirty = 1;
            } else if (pressed & BTN_LANG) {
                audio_play_click();
                switch_locale(&story, &ui);
                dirty = 1;
            } else if (n && !ui.hide_ui) {
                if (n->choice_count > 0) {
                    int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                    if (pressed & BTN_UP) {
                        ui.choice_cursor = (ui.choice_cursor + cnt - 1) % cnt;
                        audio_play_click();
                        dirty = 1;
                    } else if (pressed & BTN_DOWN) {
                        ui.choice_cursor = (ui.choice_cursor + 1) % cnt;
                        audio_play_click();
                        dirty = 1;
                    } else if (pressed & BTN_A) {
                        uint16_t next_id = n->edges[ui.choice_cursor];
                        audio_play_confirm();
                        if (next_id < story.node_count) {
                            enter_gameplay(&story, &ui, next_id);
                        }
                        dirty = 1;
                    }
                } else if (pressed & BTN_A) {
                    if (story_is_terminal(n) || n->edges[0] >= story.node_count) {
                        audio_play_confirm();
                        render_load_title();
                        audio_play_title_bgm();
                        qr_return_mode = SCREEN_TITLE;
                        ui.mode = SCREEN_STEAM_QR;
                    } else {
                        enter_gameplay(&story, &ui, n->edges[0]);
                    }
                    dirty = 1;
                }
            } else if (ui.hide_ui && (pressed & BTN_A)) {
                ui.hide_ui = 0;
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_PAUSE) {
            if (pressed & (BTN_B | BTN_START)) {
                audio_play_click();
                ui.mode = SCREEN_GAMEPLAY;
                dirty = 1;
            } else if (pressed & BTN_UP) {
                ui.pause_cursor = (ui.pause_cursor + 5) % 6;
                audio_play_click();
                dirty = 1;
            } else if (pressed & BTN_DOWN) {
                ui.pause_cursor = (ui.pause_cursor + 1) % 6;
                audio_play_click();
                dirty = 1;
            } else if (pressed & BTN_A) {
                if (ui.pause_cursor == 0) {
                    audio_play_click();
                    ui.mode = SCREEN_GAMEPLAY;
                } else if (ui.pause_cursor == 1) {
                    if (save_write((uint32_t)ui.locale, ui.node_id) == 0) {
                        ui.has_save = 1;
                        audio_play_confirm();
                        show_toast(&ui, "セーブしました (MNADVSAV.DAT)", "已保存至硬盘 (MNADVSAV.DAT)");
                    } else {
                        show_toast(&ui, "セーブに失敗しました", "存档失败");
                    }
                    ui.mode = SCREEN_GAMEPLAY;
                } else if (ui.pause_cursor == 2) {
                    uint32_t loc = 0, nid = 0;
                    if (save_read(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if ((int)loc != ui.locale) {
                            story_load(&story, (int)loc);
                            ui.locale = (int)loc;
                        }
                        enter_gameplay(&story, &ui, nid);
                        show_toast(&ui, "ロードしました", "已读取存档");
                    } else {
                        show_toast(&ui, "セーブが見つかりません", "未找到存档");
                    }
                } else if (ui.pause_cursor == 3) {
                    audio_play_click();
                    switch_locale(&story, &ui);
                } else if (ui.pause_cursor == 4) {
                    audio_play_confirm();
                    qr_return_mode = SCREEN_PAUSE;
                    ui.mode = SCREEN_STEAM_QR;
                } else {
                    audio_play_confirm();
                    ui.mode = SCREEN_TITLE;
                    ui.title_cursor = 0;
                    ui.has_save = save_has_valid();
                    render_load_title();
                    audio_play_title_bgm();
                }
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_STEAM_QR) {
            if (pressed & BTN_LANG) {
                audio_play_click();
                switch_locale(&story, &ui);
                dirty = 1;
            } else if (pressed & (BTN_A | BTN_B | BTN_START)) {
                audio_play_click();
                if (qr_return_mode == SCREEN_TITLE) {
                    ui.mode = SCREEN_TITLE;
                    ui.title_cursor = 0;
                    ui.has_save = save_has_valid();
                } else {
                    ui.mode = qr_return_mode;
                }
                dirty = 1;
            }
        }

        if (dirty) {
            render_draw_frame(&story, &ui);
        }
    }

    audio_shutdown();
    render_shutdown();
    story_free(&story);
    return 0;
}
