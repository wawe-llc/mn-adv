#include "audio.h"
#include "render.h"
#include "save.h"
#include "story.h"
#include "wii_fs.h"

#include <gccore.h>
#include <stdio.h>
#include <wiiuse/wpad.h>

#define IN_UP      0x001u
#define IN_DOWN    0x002u
#define IN_LEFT    0x004u
#define IN_RIGHT   0x008u
#define IN_CONFIRM 0x010u
#define IN_HIDE    0x020u
#define IN_SAVE    0x040u
#define IN_LANG    0x080u
#define IN_PAUSE   0x100u

static uint32_t read_input_edge(uint32_t *prev_mask) {
    WPAD_ScanPads();
    PAD_ScanPads();

    uint32_t cur = 0;

    /* Wii Remote (+ Nunchuk / Classic Controller) */
    u32 wh = WPAD_ButtonsHeld(0);
    if (wh & (WPAD_BUTTON_UP | WPAD_CLASSIC_BUTTON_UP))       cur |= IN_UP;
    if (wh & (WPAD_BUTTON_DOWN | WPAD_CLASSIC_BUTTON_DOWN))   cur |= IN_DOWN;
    if (wh & (WPAD_BUTTON_LEFT | WPAD_CLASSIC_BUTTON_LEFT))   cur |= IN_LEFT;
    if (wh & (WPAD_BUTTON_RIGHT | WPAD_CLASSIC_BUTTON_RIGHT)) cur |= IN_RIGHT;
    if (wh & (WPAD_BUTTON_A | WPAD_BUTTON_2 | WPAD_CLASSIC_BUTTON_A)) cur |= IN_CONFIRM;
    if (wh & (WPAD_BUTTON_B | WPAD_BUTTON_1 | WPAD_CLASSIC_BUTTON_B)) cur |= IN_HIDE;
    if (wh & (WPAD_BUTTON_MINUS | WPAD_CLASSIC_BUTTON_X))     cur |= IN_SAVE;
    if (wh & (WPAD_BUTTON_PLUS | WPAD_CLASSIC_BUTTON_Y))      cur |= IN_LANG;
    if (wh & (WPAD_BUTTON_HOME | WPAD_CLASSIC_BUTTON_PLUS))   cur |= IN_PAUSE;

    /* GameCube Controller (port 0) */
    u16 gh = PAD_ButtonsHeld(0);
    s8 sx = PAD_StickX(0);
    s8 sy = PAD_StickY(0);
    if ((gh & PAD_BUTTON_UP) || sy > 48)    cur |= IN_UP;
    if ((gh & PAD_BUTTON_DOWN) || sy < -48) cur |= IN_DOWN;
    if ((gh & PAD_BUTTON_LEFT) || sx < -48) cur |= IN_LEFT;
    if ((gh & PAD_BUTTON_RIGHT) || sx > 48) cur |= IN_RIGHT;
    if (gh & PAD_BUTTON_A)     cur |= IN_CONFIRM;
    if (gh & PAD_BUTTON_B)     cur |= IN_HIDE;
    if (gh & PAD_BUTTON_X)     cur |= IN_SAVE;
    if (gh & PAD_BUTTON_Y)     cur |= IN_LANG;
    if (gh & PAD_BUTTON_START) cur |= IN_PAUSE;

    uint32_t pressed = cur & ~(*prev_mask);
    *prev_mask = cur;
    return pressed;
}

static void show_toast(WiiUiState *ui, const char *ja_msg, const char *zh_msg) {
    ui->toast_msg = (ui->locale == MNADV_LOCALE_ZH) ? zh_msg : ja_msg;
    ui->toast_timer = 120;
}

static void enter_gameplay(WiiStory *story, WiiUiState *ui, uint32_t node_id) {
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = (node_id < story->node_count) ? node_id : 0;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    ui->text_page = 0;
    ui->text_pages_total = render_count_text_pages(story, ui->node_id);
    render_sync_scene(story, ui);
    const WiiStoryNode *n = story_node(story, ui->node_id);
    if (n) audio_play_story_bgm(n->bgm_id);
}

static void switch_locale(WiiStory *story, WiiUiState *ui, WiiScreenMode qr_return_mode) {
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
            const WiiStoryNode *n = story_node(story, ui->node_id);
            if (n) audio_play_story_bgm(n->bgm_id);
        }
    }
}

int main(int argc, char **argv) {
    (void)argc;
    (void)argv;

    VIDEO_Init();
    WPAD_Init();
    PAD_Init();

    wii_fs_init();
    if (render_init() != 0) {
        return 1;
    }

    WiiStory story = { 0 };
    if (story_load(&story, MNADV_LOCALE_JA) != 0) {
        return 1;
    }

    audio_init();
    save_init();

    WiiUiState ui = {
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
    render_rebuild_ui(&story, &ui);
    audio_play_title_bgm();

    uint32_t prev_mask = 0;
    WiiScreenMode qr_return_mode = SCREEN_TITLE;

    while (SYS_MainLoop()) {
        audio_poll();
        uint32_t pressed = read_input_edge(&prev_mask);
        int dirty = 0;

        if (ui.toast_timer > 0) {
            ui.toast_timer--;
            if (ui.toast_timer == 0) {
                ui.toast_msg = NULL;
                dirty = 1;
            }
        }

        if (ui.mode == SCREEN_TITLE) {
            if (pressed & IN_UP) {
                ui.title_cursor = (ui.title_cursor + 3) % 4;
                audio_play_click();
                dirty = 1;
            } else if (pressed & IN_DOWN) {
                ui.title_cursor = (ui.title_cursor + 1) % 4;
                audio_play_click();
                dirty = 1;
            } else if (pressed & (IN_CONFIRM | IN_PAUSE)) {
                if (ui.title_cursor == 0) {
                    audio_play_confirm();
                    enter_gameplay(&story, &ui, 0);
                    dirty = 1;
                } else if (ui.title_cursor == 1) {
                    int loc = 0;
                    uint32_t nid = 0;
                    if (save_read(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if (loc != ui.locale) {
                            story_load(&story, loc);
                            ui.locale = loc;
                        }
                        enter_gameplay(&story, &ui, nid);
                    } else {
                        show_toast(&ui, "SD カードにセーブがありません", "SD 卡中未找到存档");
                    }
                    dirty = 1;
                } else if (ui.title_cursor == 2) {
                    audio_play_click();
                    switch_locale(&story, &ui, qr_return_mode);
                    dirty = 1;
                } else {
                    audio_play_confirm();
                    qr_return_mode = SCREEN_TITLE;
                    ui.mode = SCREEN_STEAM_QR;
                    dirty = 1;
                }
            } else if (pressed & IN_LANG) {
                audio_play_click();
                switch_locale(&story, &ui, qr_return_mode);
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_GAMEPLAY) {
            const WiiStoryNode *n = story_node(&story, ui.node_id);
            if (pressed & IN_PAUSE) {
                audio_play_click();
                ui.mode = SCREEN_PAUSE;
                ui.pause_cursor = 0;
                dirty = 1;
            } else if (pressed & IN_HIDE) {
                ui.hide_ui = !ui.hide_ui;
                dirty = 1;
            } else if (pressed & IN_SAVE) {
                if (save_write(ui.locale, ui.node_id) == 0) {
                    ui.has_save = 1;
                    audio_play_confirm();
                    show_toast(&ui, "SD カードにセーブしました", "已保存至 SD 卡");
                } else {
                    show_toast(&ui, "SD カードの保存に失敗しました", "SD 卡保存失败");
                }
                dirty = 1;
            } else if (pressed & IN_LANG) {
                audio_play_click();
                switch_locale(&story, &ui, qr_return_mode);
                dirty = 1;
            } else if (n && !ui.hide_ui) {
                if (n->choice_count > 0) {
                    int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                    if (pressed & IN_UP) {
                        ui.choice_cursor = (ui.choice_cursor + cnt - 1) % cnt;
                        audio_play_click();
                        dirty = 1;
                    } else if (pressed & IN_DOWN) {
                        ui.choice_cursor = (ui.choice_cursor + 1) % cnt;
                        audio_play_click();
                        dirty = 1;
                    } else if (pressed & IN_CONFIRM) {
                        if (ui.text_page + 1u < ui.text_pages_total) {
                            ui.text_page++;
                        } else {
                            uint16_t next_id = n->edges[ui.choice_cursor];
                            audio_play_confirm();
                            if (next_id < story.node_count) {
                                enter_gameplay(&story, &ui, next_id);
                            }
                        }
                        dirty = 1;
                    }
                } else if (pressed & IN_CONFIRM) {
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
                    dirty = 1;
                }
            } else if (ui.hide_ui && (pressed & IN_CONFIRM)) {
                ui.hide_ui = 0;
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_PAUSE) {
            if (pressed & (IN_HIDE | IN_PAUSE)) {
                audio_play_click();
                ui.mode = SCREEN_GAMEPLAY;
                dirty = 1;
            } else if (pressed & IN_UP) {
                ui.pause_cursor = (ui.pause_cursor + 5) % 6;
                audio_play_click();
                dirty = 1;
            } else if (pressed & IN_DOWN) {
                ui.pause_cursor = (ui.pause_cursor + 1) % 6;
                audio_play_click();
                dirty = 1;
            } else if (pressed & IN_CONFIRM) {
                if (ui.pause_cursor == 0) {
                    audio_play_click();
                    ui.mode = SCREEN_GAMEPLAY;
                } else if (ui.pause_cursor == 1) {
                    if (save_write(ui.locale, ui.node_id) == 0) {
                        ui.has_save = 1;
                        audio_play_confirm();
                        show_toast(&ui, "SD カードにセーブしました", "已保存至 SD 卡");
                    } else {
                        show_toast(&ui, "SD カードの保存に失敗しました", "SD 卡保存失败");
                    }
                    ui.mode = SCREEN_GAMEPLAY;
                } else if (ui.pause_cursor == 2) {
                    int loc = 0;
                    uint32_t nid = 0;
                    if (save_read(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if (loc != ui.locale) {
                            story_load(&story, loc);
                            ui.locale = loc;
                        }
                        enter_gameplay(&story, &ui, nid);
                        show_toast(&ui, "SD カードからロードしました", "已从 SD 卡读取存档");
                    } else {
                        show_toast(&ui, "SD カードにセーブがありません", "SD 卡中未找到存档");
                    }
                } else if (ui.pause_cursor == 3) {
                    audio_play_click();
                    switch_locale(&story, &ui, qr_return_mode);
                } else if (ui.pause_cursor == 4) {
                    audio_play_confirm();
                    qr_return_mode = SCREEN_PAUSE;
                    ui.mode = SCREEN_STEAM_QR;
                } else {
                    audio_play_confirm();
                    ui.mode = SCREEN_TITLE;
                    ui.title_cursor = 0;
                    ui.has_save = save_has_data();
                    render_load_title();
                    audio_play_title_bgm();
                }
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_STEAM_QR) {
            if (pressed & IN_LANG) {
                audio_play_click();
                switch_locale(&story, &ui, qr_return_mode);
                dirty = 1;
            } else if (pressed & (IN_CONFIRM | IN_HIDE | IN_PAUSE)) {
                audio_play_click();
                if (qr_return_mode == SCREEN_TITLE) {
                    ui.mode = SCREEN_TITLE;
                    ui.title_cursor = 0;
                    ui.has_save = save_has_data();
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
