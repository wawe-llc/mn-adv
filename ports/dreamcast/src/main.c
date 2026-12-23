#include "story.h"
#include "render.h"
#include "audio.h"
#include "vmu.h"

#include <kos.h>
#include <stdio.h>

static uint32_t read_buttons_edge(uint32_t *prev_buttons, uint32_t *prev_dir) {
    maple_device_t *ctrl = maple_enum_type(0, MAPLE_FUNC_CONTROLLER);
    if (!ctrl) {
        *prev_buttons = 0;
        *prev_dir = 0;
        return 0;
    }
    cont_state_t *st = (cont_state_t *)maple_dev_status(ctrl);
    if (!st) return 0;

    uint32_t cur = st->buttons;
    uint32_t dir = 0;
    if ((cur & CONT_DPAD_UP) || st->joyy < -48)    dir |= CONT_DPAD_UP;
    if ((cur & CONT_DPAD_DOWN) || st->joyy > 48)   dir |= CONT_DPAD_DOWN;
    if ((cur & CONT_DPAD_LEFT) || st->joyx < -48)  dir |= CONT_DPAD_LEFT;
    if ((cur & CONT_DPAD_RIGHT) || st->joyx > 48)  dir |= CONT_DPAD_RIGHT;

    uint32_t pressed = (cur & ~(*prev_buttons)) | (dir & ~(*prev_dir));
    *prev_buttons = cur;
    *prev_dir = dir;
    return pressed;
}

static void show_toast(DcUiState *ui, const char *ja_msg, const char *zh_msg) {
    ui->toast_msg = (ui->locale == MNADV_LOCALE_ZH) ? zh_msg : ja_msg;
    ui->toast_timer = 120;
}

static void enter_gameplay(DcStory *story, DcUiState *ui, uint32_t node_id) {
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = (node_id < story->node_count) ? node_id : 0;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    render_sync_scene(story, ui);
    const DcStoryNode *n = story_node(story, ui->node_id);
    if (n) audio_play_story_bgm(n->bgm_id);
}

static void switch_locale(DcStory *story, DcUiState *ui) {
    int next_loc = (ui->locale == MNADV_LOCALE_JA) ? MNADV_LOCALE_ZH : MNADV_LOCALE_JA;
    if (story_load(story, next_loc) == 0) {
        ui->locale = next_loc;
        if (ui->mode != SCREEN_TITLE) {
            if (ui->node_id >= story->node_count) ui->node_id = 0;
            render_sync_scene(story, ui);
            const DcStoryNode *n = story_node(story, ui->node_id);
            if (n) audio_play_story_bgm(n->bgm_id);
        }
    }
}

int main(int argc, char **argv) {
    (void)argc;
    (void)argv;

    vid_set_mode(DM_640x480, PM_RGB565);

    DcStory story = {0};
    if (story_load(&story, MNADV_LOCALE_JA) != 0) {
        printf("Fatal: failed to load /cd/STORY_JA.BIN\n");
        return 1;
    }

    if (render_init() != 0) {
        printf("Fatal: render_init failed\n");
        return 1;
    }

    audio_init();
    vmu_draw_brand_lcd();

    DcUiState ui = {
        .mode = SCREEN_TITLE,
        .locale = MNADV_LOCALE_JA,
        .title_cursor = 0,
        .has_save = vmu_has_save(),
        .pause_cursor = 0,
        .choice_cursor = 0,
        .hide_ui = 0,
        .node_id = 0,
        .frame_counter = 0,
        .toast_msg = NULL,
        .toast_timer = 0,
    };

    render_load_title();
    render_rebuild_ui(&story, &ui);
    audio_play_title_bgm();

    uint32_t prev_btn = 0;
    uint32_t prev_dir = 0;
    DcScreenMode qr_return_mode = SCREEN_TITLE;

    for (;;) {
        audio_poll();
        uint32_t pressed = read_buttons_edge(&prev_btn, &prev_dir);
        int dirty = 0;

        if (ui.toast_timer > 0) {
            ui.toast_timer--;
            if (ui.toast_timer == 0) {
                ui.toast_msg = NULL;
                dirty = 1;
            }
        }

        if (ui.mode == SCREEN_TITLE) {
            if (pressed & CONT_DPAD_UP) {
                ui.title_cursor = (ui.title_cursor + 3) % 4;
                audio_play_click();
                dirty = 1;
            } else if (pressed & CONT_DPAD_DOWN) {
                ui.title_cursor = (ui.title_cursor + 1) % 4;
                audio_play_click();
                dirty = 1;
            } else if (pressed & (CONT_A | CONT_START)) {
                if (ui.title_cursor == 0) {
                    audio_play_confirm();
                    enter_gameplay(&story, &ui, 0);
                    dirty = 1;
                } else if (ui.title_cursor == 1) {
                    uint32_t loc = 0, nid = 0;
                    if (vmu_load(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if ((int)loc != ui.locale) {
                            story_load(&story, (int)loc);
                            ui.locale = (int)loc;
                        }
                        enter_gameplay(&story, &ui, nid);
                    } else {
                        show_toast(&ui, "VMU セーブが見つかりません", "未在 VMU 找到存档");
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
            } else if (pressed & CONT_Y) {
                audio_play_click();
                switch_locale(&story, &ui);
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_GAMEPLAY) {
            const DcStoryNode *n = story_node(&story, ui.node_id);
            if (pressed & CONT_START) {
                audio_play_click();
                ui.mode = SCREEN_PAUSE;
                ui.pause_cursor = 0;
                dirty = 1;
            } else if (pressed & CONT_B) {
                ui.hide_ui = !ui.hide_ui;
                dirty = 1;
            } else if (pressed & CONT_X) {
                if (vmu_save((uint32_t)ui.locale, ui.node_id) == 0) {
                    ui.has_save = 1;
                    audio_play_confirm();
                    show_toast(&ui, "VMU にセーブしました", "已保存至 VMU");
                } else {
                    show_toast(&ui, "VMU セーブが見つかりません", "未在 VMU 找到存档");
                }
                dirty = 1;
            } else if (pressed & CONT_Y) {
                audio_play_click();
                switch_locale(&story, &ui);
                dirty = 1;
            } else if (n && !ui.hide_ui) {
                if (n->choice_count > 0) {
                    int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                    if (pressed & CONT_DPAD_UP) {
                        ui.choice_cursor = (ui.choice_cursor + cnt - 1) % cnt;
                        audio_play_click();
                        dirty = 1;
                    } else if (pressed & CONT_DPAD_DOWN) {
                        ui.choice_cursor = (ui.choice_cursor + 1) % cnt;
                        audio_play_click();
                        dirty = 1;
                    } else if (pressed & CONT_A) {
                        uint16_t next_id = n->edges[ui.choice_cursor];
                        audio_play_confirm();
                        if (next_id < story.node_count) {
                            enter_gameplay(&story, &ui, next_id);
                        }
                        dirty = 1;
                    }
                } else if (pressed & CONT_A) {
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
            } else if (ui.hide_ui && (pressed & CONT_A)) {
                ui.hide_ui = 0;
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_PAUSE) {
            if (pressed & (CONT_B | CONT_START)) {
                audio_play_click();
                ui.mode = SCREEN_GAMEPLAY;
                dirty = 1;
            } else if (pressed & CONT_DPAD_UP) {
                ui.pause_cursor = (ui.pause_cursor + 5) % 6;
                audio_play_click();
                dirty = 1;
            } else if (pressed & CONT_DPAD_DOWN) {
                ui.pause_cursor = (ui.pause_cursor + 1) % 6;
                audio_play_click();
                dirty = 1;
            } else if (pressed & CONT_A) {
                if (ui.pause_cursor == 0) {
                    audio_play_click();
                    ui.mode = SCREEN_GAMEPLAY;
                } else if (ui.pause_cursor == 1) {
                    if (vmu_save((uint32_t)ui.locale, ui.node_id) == 0) {
                        ui.has_save = 1;
                        audio_play_confirm();
                        show_toast(&ui, "VMU にセーブしました", "已保存至 VMU");
                    } else {
                        show_toast(&ui, "VMU セーブが見つかりません", "未在 VMU 找到存档");
                    }
                    ui.mode = SCREEN_GAMEPLAY;
                } else if (ui.pause_cursor == 2) {
                    uint32_t loc = 0, nid = 0;
                    if (vmu_load(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if ((int)loc != ui.locale) {
                            story_load(&story, (int)loc);
                            ui.locale = (int)loc;
                        }
                        enter_gameplay(&story, &ui, nid);
                        show_toast(&ui, "VMU からロードしました", "已从 VMU 读取存档");
                    } else {
                        show_toast(&ui, "VMU セーブが見つかりません", "未在 VMU 找到存档");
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
                    ui.has_save = vmu_has_save();
                    render_load_title();
                    audio_play_title_bgm();
                }
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_STEAM_QR) {
            if (pressed & CONT_Y) {
                audio_play_click();
                switch_locale(&story, &ui);
                dirty = 1;
            } else if (pressed & (CONT_A | CONT_B | CONT_START)) {
                audio_play_click();
                if (qr_return_mode == SCREEN_TITLE) {
                    ui.mode = SCREEN_TITLE;
                    ui.title_cursor = 0;
                    ui.has_save = vmu_has_save();
                } else {
                    ui.mode = qr_return_mode;
                }
                dirty = 1;
            }
        }

        if (dirty) {
            render_rebuild_ui(&story, &ui);
        }
        render_frame(&story, &ui);
        ui.frame_counter++;
    }

    audio_shutdown();
    render_shutdown();
    story_free(&story);
    return 0;
}
