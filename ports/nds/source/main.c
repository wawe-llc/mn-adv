#include "story.h"
#include "render.h"
#include "audio.h"
#include "save.h"

#include <nds.h>
#include <filesystem.h>
#include <stdio.h>

static void show_toast(NdsUiState *ui, const char *ja_msg, const char *zh_msg) {
    ui->toast_msg = (ui->locale == MNADV_LOCALE_ZH) ? zh_msg : ja_msg;
    ui->toast_timer = 100;
}

static void enter_gameplay(NdsStory *story, NdsUiState *ui, uint32_t node_id) {
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = (node_id < story->node_count) ? node_id : 0;
    ui->text_page = 0;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    render_sync_scene(story, ui);
    render_rebuild_top(story, ui);
    const NdsStoryNode *n = story_node(story, ui->node_id);
    if (n) audio_play_story_bgm(n->bgm_id);
}

static void switch_locale(NdsStory *story, NdsUiState *ui) {
    int next_loc = (ui->locale == MNADV_LOCALE_JA) ? MNADV_LOCALE_ZH : MNADV_LOCALE_JA;
    if (story_load(story, next_loc) == 0) {
        ui->locale = next_loc;
        if (ui->mode == SCREEN_GAMEPLAY || ui->mode == SCREEN_PAUSE) {
            if (ui->node_id >= story->node_count) ui->node_id = 0;
            render_sync_scene(story, ui);
            render_rebuild_top(story, ui);
            const NdsStoryNode *n = story_node(story, ui->node_id);
            if (n) audio_play_story_bgm(n->bgm_id);
        } else {
            render_rebuild_top(story, ui);
        }
    }
}

static void do_save(NdsUiState *ui) {
    if (save_write((uint32_t)ui->locale, ui->node_id) == 0) {
        ui->has_save = 1;
        audio_play_confirm();
        show_toast(ui, "セーブしました", "已保存进度");
    } else {
        show_toast(ui, "セーブが見つかりません", "未找到存档");
    }
}

static void do_load(NdsStory *story, NdsUiState *ui) {
    uint32_t loc = 0, nid = 0;
    if (save_read(&loc, &nid) == 0) {
        audio_play_confirm();
        if ((int)loc != ui->locale) {
            story_load(story, (int)loc);
            ui->locale = (int)loc;
        }
        enter_gameplay(story, ui, nid);
        show_toast(ui, "ロードしました", "已读取存档");
    } else {
        show_toast(ui, "セーブが見つかりません", "未找到存档");
    }
}

static void advance_gameplay(NdsStory *story, NdsUiState *ui, NdsScreenMode *qr_return_mode) {
    const NdsStoryNode *n = story_node(story, ui->node_id);
    if (!n) return;

    if (n->choice_count > 0) {
        uint16_t next_id = n->edges[ui->choice_cursor];
        audio_play_confirm();
        if (next_id < story->node_count) {
            enter_gameplay(story, ui, next_id);
        }
        return;
    }

    if (ui->text_page + 1 < ui->text_page_count) {
        ui->text_page++;
        audio_play_click();
        return;
    }

    if (story_is_terminal(n) || n->edges[0] >= story->node_count) {
        audio_play_confirm();
        render_load_title();
        audio_play_title_bgm();
        *qr_return_mode = SCREEN_TITLE;
        ui->mode = SCREEN_STEAM_QR;
        render_rebuild_top(story, ui);
    } else {
        enter_gameplay(story, ui, n->edges[0]);
    }
}

int main(int argc, char **argv) {
    (void)argc;
    (void)argv;

    defaultExceptionHandler();

    if (!nitroFSInit(NULL)) {
        consoleDemoInit();
        printf("Fatal: nitroFSInit failed\n");
        while (1) swiWaitForVBlank();
    }

    if (render_init() != 0) {
        consoleDemoInit();
        printf("Fatal: render_init failed\n");
        while (1) swiWaitForVBlank();
    }

    save_init();
    audio_init();

    NdsStory story = {0};
    if (story_load(&story, MNADV_LOCALE_JA) != 0) {
        consoleDemoInit();
        printf("Fatal: failed to load STORY_JA.BIN\n");
        while (1) swiWaitForVBlank();
    }

    NdsUiState ui = {
        .mode = SCREEN_TITLE,
        .locale = MNADV_LOCALE_JA,
        .title_cursor = 0,
        .has_save = save_has_data(),
        .pause_cursor = 0,
        .choice_cursor = 0,
        .hide_ui = 0,
        .node_id = 0,
        .text_page = 0,
        .text_page_count = 1,
        .frame_counter = 0,
        .toast_msg = NULL,
        .toast_timer = 0,
    };

    render_load_title();
    render_rebuild_top(&story, &ui);
    render_rebuild_sub(&story, &ui);
    audio_play_title_bgm();

    NdsScreenMode qr_return_mode = SCREEN_TITLE;

    for (;;) {
        swiWaitForVBlank();
        render_present();
        audio_poll();

        scanKeys();
        u32 down = keysDown();
        int touch_action = TOUCH_NONE;
        if (down & KEY_TOUCH) {
            touchPosition touch;
            touchRead(&touch);
            touch_action = render_hit_test(touch.px, touch.py);
        }

        int dirty_sub = 0;

        if (ui.toast_timer > 0) {
            ui.toast_timer--;
            if (ui.toast_timer == 0) {
                ui.toast_msg = NULL;
                dirty_sub = 1;
            }
        }

        if (ui.mode == SCREEN_TITLE) {
            if (touch_action >= TOUCH_TITLE_0 && touch_action <= TOUCH_TITLE_3) {
                ui.title_cursor = touch_action - TOUCH_TITLE_0;
                down |= KEY_A;
                dirty_sub = 1;
            }
            if (down & KEY_UP) {
                ui.title_cursor = (ui.title_cursor + 3) % 4;
                audio_play_click();
                dirty_sub = 1;
            } else if (down & KEY_DOWN) {
                ui.title_cursor = (ui.title_cursor + 1) % 4;
                audio_play_click();
                dirty_sub = 1;
            } else if (down & (KEY_A | KEY_START)) {
                if (ui.title_cursor == 0) {
                    audio_play_confirm();
                    enter_gameplay(&story, &ui, 0);
                    dirty_sub = 1;
                } else if (ui.title_cursor == 1) {
                    do_load(&story, &ui);
                    dirty_sub = 1;
                } else if (ui.title_cursor == 2) {
                    audio_play_click();
                    switch_locale(&story, &ui);
                    dirty_sub = 1;
                } else {
                    audio_play_confirm();
                    qr_return_mode = SCREEN_TITLE;
                    ui.mode = SCREEN_STEAM_QR;
                    render_rebuild_top(&story, &ui);
                    dirty_sub = 1;
                }
            } else if (down & KEY_Y) {
                audio_play_click();
                switch_locale(&story, &ui);
                dirty_sub = 1;
            }
        } else if (ui.mode == SCREEN_GAMEPLAY) {
            const NdsStoryNode *n = story_node(&story, ui.node_id);
            if (ui.hide_ui) {
                if ((down & (KEY_A | KEY_B)) || touch_action == TOUCH_UNHIDE) {
                    ui.hide_ui = 0;
                    audio_play_click();
                    dirty_sub = 1;
                }
            } else {
                if (touch_action >= TOUCH_CHOICE_0 && touch_action <= TOUCH_CHOICE_3 && n && n->choice_count > 0) {
                    int idx = touch_action - TOUCH_CHOICE_0;
                    if (idx < n->choice_count) {
                        ui.choice_cursor = idx;
                        advance_gameplay(&story, &ui, &qr_return_mode);
                        dirty_sub = 1;
                    }
                } else if (touch_action == TOUCH_ACT_NEXT) {
                    advance_gameplay(&story, &ui, &qr_return_mode);
                    dirty_sub = 1;
                } else if (touch_action == TOUCH_ACT_HIDE || (down & KEY_B)) {
                    ui.hide_ui = 1;
                    audio_play_click();
                    dirty_sub = 1;
                } else if (touch_action == TOUCH_ACT_SAVE || (down & KEY_X)) {
                    do_save(&ui);
                    dirty_sub = 1;
                } else if (touch_action == TOUCH_ACT_LANG || (down & KEY_Y)) {
                    audio_play_click();
                    switch_locale(&story, &ui);
                    dirty_sub = 1;
                } else if (touch_action == TOUCH_ACT_MENU || (down & KEY_START)) {
                    audio_play_click();
                    ui.mode = SCREEN_PAUSE;
                    ui.pause_cursor = 0;
                    dirty_sub = 1;
                } else if (n && n->choice_count > 0) {
                    int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                    if (down & KEY_UP) {
                        ui.choice_cursor = (ui.choice_cursor + cnt - 1) % cnt;
                        audio_play_click();
                        dirty_sub = 1;
                    } else if (down & KEY_DOWN) {
                        ui.choice_cursor = (ui.choice_cursor + 1) % cnt;
                        audio_play_click();
                        dirty_sub = 1;
                    } else if (down & KEY_A) {
                        advance_gameplay(&story, &ui, &qr_return_mode);
                        dirty_sub = 1;
                    }
                } else if (down & (KEY_A | KEY_RIGHT)) {
                    advance_gameplay(&story, &ui, &qr_return_mode);
                    dirty_sub = 1;
                }
            }
        } else if (ui.mode == SCREEN_PAUSE) {
            if (touch_action >= TOUCH_PAUSE_0 && touch_action <= TOUCH_PAUSE_5) {
                ui.pause_cursor = touch_action - TOUCH_PAUSE_0;
                down |= KEY_A;
                dirty_sub = 1;
            }
            if (down & (KEY_B | KEY_START)) {
                audio_play_click();
                ui.mode = SCREEN_GAMEPLAY;
                dirty_sub = 1;
            } else if (down & KEY_UP) {
                ui.pause_cursor = (ui.pause_cursor + 5) % 6;
                audio_play_click();
                dirty_sub = 1;
            } else if (down & KEY_DOWN) {
                ui.pause_cursor = (ui.pause_cursor + 1) % 6;
                audio_play_click();
                dirty_sub = 1;
            } else if (down & KEY_A) {
                if (ui.pause_cursor == 0) {
                    audio_play_click();
                    ui.mode = SCREEN_GAMEPLAY;
                } else if (ui.pause_cursor == 1) {
                    do_save(&ui);
                    ui.mode = SCREEN_GAMEPLAY;
                } else if (ui.pause_cursor == 2) {
                    do_load(&story, &ui);
                } else if (ui.pause_cursor == 3) {
                    audio_play_click();
                    switch_locale(&story, &ui);
                } else if (ui.pause_cursor == 4) {
                    audio_play_confirm();
                    qr_return_mode = SCREEN_PAUSE;
                    ui.mode = SCREEN_STEAM_QR;
                    render_rebuild_top(&story, &ui);
                } else {
                    audio_play_confirm();
                    ui.mode = SCREEN_TITLE;
                    ui.title_cursor = 0;
                    ui.has_save = save_has_data();
                    render_load_title();
                    render_rebuild_top(&story, &ui);
                    audio_play_title_bgm();
                }
                dirty_sub = 1;
            }
        } else if (ui.mode == SCREEN_STEAM_QR) {
            if (touch_action == TOUCH_QR_LANG || (down & KEY_Y)) {
                audio_play_click();
                switch_locale(&story, &ui);
                dirty_sub = 1;
            } else if (touch_action == TOUCH_QR_BACK || (down & (KEY_A | KEY_B | KEY_START))) {
                audio_play_click();
                if (qr_return_mode == SCREEN_TITLE) {
                    ui.mode = SCREEN_TITLE;
                    ui.title_cursor = 0;
                    ui.has_save = save_has_data();
                    render_load_title();
                } else {
                    ui.mode = qr_return_mode;
                }
                if (ui.mode != SCREEN_TITLE) {
                    /* Force redraw of Top Screen when returning from Steam QR to gameplay/pause */
                    render_sync_scene(&story, &ui);
                }
                render_rebuild_top(&story, &ui);
                dirty_sub = 1;
            }
        }

        if (dirty_sub) {
            render_rebuild_top(&story, &ui);
            render_rebuild_sub(&story, &ui);
        }
        ui.frame_counter++;
    }

    audio_shutdown();
    render_shutdown();
    story_free(&story);
    return 0;
}
