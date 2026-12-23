#include "audio.h"
#include "render.h"
#include "save.h"
#include "story.h"

#include <psp2/ctrl.h>
#include <psp2/kernel/processmgr.h>
#include <psp2/touch.h>
#include <stdio.h>

static void show_toast(VitaUiState *ui, const char *ja_msg, const char *zh_msg) {
    ui->toast_msg = (ui->locale == MNADV_LOCALE_ZH) ? zh_msg : ja_msg;
    ui->toast_timer = 120;
}

static void enter_gameplay(VitaStory *story, VitaUiState *ui, uint32_t node_id) {
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = (node_id < story->node_count) ? node_id : 0;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    ui->text_page = 0;
    ui->text_pages_total = render_count_text_pages(story, ui->node_id);
    render_sync_scene(story, ui);
    const VitaStoryNode *n = story_node(story, ui->node_id);
    if (n) audio_play_story_bgm(n->bgm_id);
}

static void switch_locale(VitaStory *story, VitaUiState *ui, VitaScreenMode qr_return_mode) {
    int next_loc = (ui->locale == MNADV_LOCALE_JA) ? MNADV_LOCALE_ZH : MNADV_LOCALE_JA;
    if (story_load(story, next_loc) == 0) {
        ui->locale = next_loc;
        int in_story = (ui->mode == SCREEN_GAMEPLAY || ui->mode == SCREEN_PAUSE ||
                        (ui->mode == SCREEN_STEAM_QR && qr_return_mode != SCREEN_TITLE));
        if (in_story) {
            if (ui->node_id >= story->node_count) ui->node_id = 0;
            ui->text_page = 0;
            ui->text_pages_total = render_count_text_pages(story, ui->node_id);
            render_sync_scene(story, ui);
            const VitaStoryNode *n = story_node(story, ui->node_id);
            if (n) audio_play_story_bgm(n->bgm_id);
        }
    }
}

int main(int argc, char *argv[]) {
    (void)argc;
    (void)argv;

    sceCtrlSetSamplingMode(SCE_CTRL_MODE_ANALOG);
    sceTouchSetSamplingState(SCE_TOUCH_PORT_FRONT, SCE_TOUCH_SAMPLING_STATE_START);
    save_init();

    if (render_init() != 0) goto exit_app;

    VitaStory story = { 0 };
    if (story_load(&story, MNADV_LOCALE_JA) != 0) goto exit_app;

    audio_init();

    VitaUiState ui = {
        .mode = SCREEN_TITLE,
        .locale = MNADV_LOCALE_JA,
        .title_cursor = 0,
        .has_save = save_has_data(),
        .pause_cursor = 0,
        .choice_cursor = 0,
        .hide_ui = 0,
        .node_id = 0,
        .text_page = 0,
        .text_pages_total = 1,
        .frame_counter = 0,
        .toast_msg = NULL,
        .toast_timer = 0,
    };

    render_load_title();
    audio_play_title_bgm();

    unsigned int prev_btn = 0;
    int prev_touch = 0;
    VitaScreenMode qr_return_mode = SCREEN_TITLE;

    for (;;) {
        SceCtrlData pad;
        sceCtrlPeekBufferPositive(0, &pad, 1);
        unsigned int cur = pad.buttons;
        if (pad.ly < 64) cur |= SCE_CTRL_UP;
        if (pad.ly > 192) cur |= SCE_CTRL_DOWN;
        unsigned int pressed = cur & ~prev_btn;
        prev_btn = cur;

        SceTouchData touch;
        sceTouchPeek(SCE_TOUCH_PORT_FRONT, &touch, 1);
        int cur_touch = touch.reportNum > 0;
        int tap = cur_touch && !prev_touch;
        prev_touch = cur_touch;

        if (ui.toast_timer > 0) {
            ui.toast_timer--;
            if (ui.toast_timer == 0) ui.toast_msg = NULL;
        }

        if (ui.mode == SCREEN_TITLE) {
            if (pressed & SCE_CTRL_UP) {
                ui.title_cursor = (ui.title_cursor + 3) % 4;
                audio_play_click();
            } else if (pressed & SCE_CTRL_DOWN) {
                ui.title_cursor = (ui.title_cursor + 1) % 4;
                audio_play_click();
            } else if (pressed & (SCE_CTRL_CROSS | SCE_CTRL_START)) {
                if (ui.title_cursor == 0) {
                    audio_play_confirm();
                    enter_gameplay(&story, &ui, 0);
                } else if (ui.title_cursor == 1) {
                    int loc = 0;
                    uint32_t nid = 0;
                    if (save_read(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if (loc != ui.locale) { story_load(&story, loc); ui.locale = loc; }
                        enter_gameplay(&story, &ui, nid);
                    } else {
                        show_toast(&ui, "セーブがありません", "未找到存档");
                    }
                } else if (ui.title_cursor == 2) {
                    audio_play_click();
                    switch_locale(&story, &ui, qr_return_mode);
                } else {
                    audio_play_confirm();
                    qr_return_mode = SCREEN_TITLE;
                    ui.mode = SCREEN_STEAM_QR;
                }
            } else if (pressed & SCE_CTRL_TRIANGLE) {
                switch_locale(&story, &ui, qr_return_mode);
            }
        } else if (ui.mode == SCREEN_GAMEPLAY) {
            const VitaStoryNode *n = story_node(&story, ui.node_id);
            if (pressed & SCE_CTRL_START) {
                audio_play_click();
                ui.mode = SCREEN_PAUSE;
                ui.pause_cursor = 0;
            } else if (pressed & SCE_CTRL_CIRCLE) {
                ui.hide_ui = !ui.hide_ui;
            } else if (pressed & SCE_CTRL_SQUARE) {
                if (save_write(ui.locale, ui.node_id) == 0) {
                    ui.has_save = 1;
                    audio_play_confirm();
                    show_toast(&ui, "セーブしました", "已存档");
                }
            } else if (pressed & SCE_CTRL_TRIANGLE) {
                switch_locale(&story, &ui, qr_return_mode);
            } else if (n && !ui.hide_ui) {
                if (n->choice_count > 0 && ui.text_page + 1u >= ui.text_pages_total) {
                    int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                    if (pressed & SCE_CTRL_UP) {
                        ui.choice_cursor = (ui.choice_cursor + cnt - 1) % cnt;
                        audio_play_click();
                    } else if (pressed & SCE_CTRL_DOWN) {
                        ui.choice_cursor = (ui.choice_cursor + 1) % cnt;
                        audio_play_click();
                    } else if (pressed & SCE_CTRL_CROSS) {
                        uint16_t next_id = n->edges[ui.choice_cursor];
                        audio_play_confirm();
                        if (next_id < story.node_count) enter_gameplay(&story, &ui, next_id);
                    }
                } else if ((pressed & SCE_CTRL_CROSS) || tap) {
                    if (ui.text_page + 1u < ui.text_pages_total) {
                        ui.text_page++;
                    } else if (story_is_terminal(n) || n->edges[0] >= story.node_count) {
                        audio_play_confirm();
                        render_load_title();
                        audio_play_title_bgm();
                        qr_return_mode = SCREEN_TITLE;
                        ui.mode = SCREEN_STEAM_QR;
                    } else {
                        enter_gameplay(&story, &ui, n->edges[0]);
                    }
                }
            } else if (ui.hide_ui && ((pressed & SCE_CTRL_CROSS) || tap)) {
                ui.hide_ui = 0;
            }
        } else if (ui.mode == SCREEN_PAUSE) {
            if (pressed & (SCE_CTRL_CIRCLE | SCE_CTRL_START)) {
                ui.mode = SCREEN_GAMEPLAY;
            } else if (pressed & SCE_CTRL_UP) {
                ui.pause_cursor = (ui.pause_cursor + 5) % 6;
                audio_play_click();
            } else if (pressed & SCE_CTRL_DOWN) {
                ui.pause_cursor = (ui.pause_cursor + 1) % 6;
                audio_play_click();
            } else if (pressed & SCE_CTRL_CROSS) {
                if (ui.pause_cursor == 0) ui.mode = SCREEN_GAMEPLAY;
                else if (ui.pause_cursor == 1) {
                    if (save_write(ui.locale, ui.node_id) == 0) {
                        ui.has_save = 1;
                        show_toast(&ui, "セーブしました", "已存档");
                    }
                    ui.mode = SCREEN_GAMEPLAY;
                } else if (ui.pause_cursor == 2) {
                    int loc = 0;
                    uint32_t nid = 0;
                    if (save_read(&loc, &nid) == 0) {
                        if (loc != ui.locale) { story_load(&story, loc); ui.locale = loc; }
                        enter_gameplay(&story, &ui, nid);
                        show_toast(&ui, "ロードしました", "已读档");
                    } else {
                        show_toast(&ui, "セーブがありません", "未找到存档");
                    }
                } else if (ui.pause_cursor == 3) {
                    switch_locale(&story, &ui, qr_return_mode);
                } else if (ui.pause_cursor == 4) {
                    qr_return_mode = SCREEN_PAUSE;
                    ui.mode = SCREEN_STEAM_QR;
                } else {
                    ui.mode = SCREEN_TITLE;
                    ui.title_cursor = 0;
                    ui.has_save = save_has_data();
                    render_load_title();
                    audio_play_title_bgm();
                }
            }
        } else if (ui.mode == SCREEN_STEAM_QR) {
            if (pressed & SCE_CTRL_TRIANGLE) switch_locale(&story, &ui, qr_return_mode);
            else if ((pressed & (SCE_CTRL_CROSS | SCE_CTRL_CIRCLE | SCE_CTRL_START)) || tap) ui.mode = qr_return_mode;
        }

        render_frame(&story, &ui);
        ui.frame_counter++;
    }

exit_app:
    audio_shutdown();
    render_shutdown();
    story_free(&story);
    sceKernelExitProcess(0);
    return 0;
}
