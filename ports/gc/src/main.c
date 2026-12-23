#include "gc_dvd.h"
#include "story.h"
#include "render.h"
#include "audio.h"
#include "memcard.h"

#include <gccore.h>
#include <stdio.h>

#define PAD_DIR_UP    0x01u
#define PAD_DIR_DOWN  0x02u
#define PAD_DIR_LEFT  0x04u
#define PAD_DIR_RIGHT 0x08u

static u16 read_buttons_edge(u16 *prev_btn, u8 *prev_dir) {
    PAD_ScanPads();
    u16 cur = PAD_ButtonsHeld(0);
    u8 dir = 0;
    s8 sx = PAD_StickX(0);
    s8 sy = PAD_StickY(0);

    if ((cur & PAD_BUTTON_UP) || sy > 48)    dir |= PAD_DIR_UP;
    if ((cur & PAD_BUTTON_DOWN) || sy < -48) dir |= PAD_DIR_DOWN;
    if ((cur & PAD_BUTTON_LEFT) || sx < -48) dir |= PAD_DIR_LEFT;
    if ((cur & PAD_BUTTON_RIGHT) || sx > 48) dir |= PAD_DIR_RIGHT;

    u16 pressed = (cur & (u16)~(*prev_btn));
    u8 dir_edge = (dir & (u8)~(*prev_dir));
    if (dir_edge & PAD_DIR_UP)    pressed |= PAD_BUTTON_UP;
    if (dir_edge & PAD_DIR_DOWN)  pressed |= PAD_BUTTON_DOWN;
    if (dir_edge & PAD_DIR_LEFT)  pressed |= PAD_BUTTON_LEFT;
    if (dir_edge & PAD_DIR_RIGHT) pressed |= PAD_BUTTON_RIGHT;

    *prev_btn = cur;
    *prev_dir = dir;
    return pressed;
}

static void show_toast(GcUiState *ui, const char *ja_msg, const char *zh_msg) {
    ui->toast_msg = (ui->locale == MNADV_LOCALE_ZH) ? zh_msg : ja_msg;
    ui->toast_timer = 120;
}

static void enter_gameplay(GcStory *story, GcUiState *ui, uint32_t node_id) {
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = (node_id < story->node_count) ? node_id : 0;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    ui->text_page = 0;
    ui->text_pages_total = render_count_text_pages(story, ui->node_id);
    render_sync_scene(story, ui);
    const GcStoryNode *n = story_node(story, ui->node_id);
    if (n) audio_play_story_bgm(n->bgm_id);
    SYS_Report("MNADV: enter_gameplay node=%u pages=%u frame=%u\n",
               (unsigned)ui->node_id, (unsigned)ui->text_pages_total, (unsigned)ui->frame_counter);
}

static void switch_locale(GcStory *story, GcUiState *ui, GcScreenMode qr_return_mode) {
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
            const GcStoryNode *n = story_node(story, ui->node_id);
            if (n) audio_play_story_bgm(n->bgm_id);
        }
        SYS_Report("MNADV: locale=%d node=%u mode=%d\n", ui->locale, (unsigned)ui->node_id, (int)ui->mode);
    }
}

int main(int argc, char **argv) {
    (void)argc;
    (void)argv;

    VIDEO_Init();
    PAD_Init();

    if (gc_dvd_init() != 0) {
        return 1;
    }

    if (render_init() != 0) {
        return 1;
    }

    GcStory story = { 0 };
    if (story_load(&story, MNADV_LOCALE_JA) != 0) {
        return 1;
    }

    audio_init();
    memcard_init();

    GcUiState ui = {
        .mode = SCREEN_TITLE,
        .locale = MNADV_LOCALE_JA,
        .title_cursor = 0,
        .has_save = memcard_has_save(),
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
    SYS_Report("MNADV: title ready\n");

    u16 prev_btn = 0;
    u8 prev_dir = 0;
    GcScreenMode qr_return_mode = SCREEN_TITLE;

    while (SYS_MainLoop()) {
        audio_poll();
        u16 pressed = read_buttons_edge(&prev_btn, &prev_dir);
        if (pressed) {
            SYS_Report("MNADV: pressed=0x%04x mode=%d node=%u page=%u/%u frame=%u\n",
                       pressed, (int)ui.mode, (unsigned)ui.node_id,
                       (unsigned)ui.text_page, (unsigned)ui.text_pages_total, (unsigned)ui.frame_counter);
        }
        int dirty = 0;

        if (ui.toast_timer > 0) {
            ui.toast_timer--;
            if (ui.toast_timer == 0) {
                ui.toast_msg = NULL;
                dirty = 1;
            }
        }

        if (ui.mode == SCREEN_TITLE) {
            if (pressed & PAD_BUTTON_UP) {
                ui.title_cursor = (ui.title_cursor + 3) % 4;
                audio_play_click();
                dirty = 1;
            } else if (pressed & PAD_BUTTON_DOWN) {
                ui.title_cursor = (ui.title_cursor + 1) % 4;
                audio_play_click();
                dirty = 1;
            } else if (pressed & (PAD_BUTTON_A | PAD_BUTTON_START)) {
                if (ui.title_cursor == 0) {
                    audio_play_confirm();
                    enter_gameplay(&story, &ui, 0);
                    dirty = 1;
                } else if (ui.title_cursor == 1) {
                    uint32_t loc = 0, nid = 0;
                    if (memcard_load(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if ((int)loc != ui.locale) {
                            story_load(&story, (int)loc);
                            ui.locale = (int)loc;
                        }
                        enter_gameplay(&story, &ui, nid);
                    } else {
                        show_toast(&ui, "メモリーカードA にセーブがありません", "记忆卡 A 中未找到存档");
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
                    SYS_Report("MNADV: steam_qr locale=%d\n", ui.locale);
                    dirty = 1;
                }
            } else if (pressed & PAD_BUTTON_Y) {
                audio_play_click();
                switch_locale(&story, &ui, qr_return_mode);
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_GAMEPLAY) {
            const GcStoryNode *n = story_node(&story, ui.node_id);
            if (pressed & PAD_BUTTON_START) {
                audio_play_click();
                ui.mode = SCREEN_PAUSE;
                ui.pause_cursor = 0;
                dirty = 1;
            } else if (pressed & PAD_BUTTON_B) {
                ui.hide_ui = !ui.hide_ui;
                dirty = 1;
            } else if (pressed & PAD_BUTTON_X) {
                if (memcard_save((uint32_t)ui.locale, ui.node_id) == 0) {
                    ui.has_save = 1;
                    audio_play_confirm();
                    show_toast(&ui, "メモリーカードA にセーブしました", "已保存至记忆卡 A");
                } else {
                    show_toast(&ui, "メモリーカードA の保存に失敗しました", "记忆卡 A 保存失败");
                }
                dirty = 1;
            } else if (pressed & PAD_BUTTON_Y) {
                audio_play_click();
                switch_locale(&story, &ui, qr_return_mode);
                dirty = 1;
            } else if (n && !ui.hide_ui) {
                if (n->choice_count > 0) {
                    int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                    if (pressed & PAD_BUTTON_UP) {
                        ui.choice_cursor = (ui.choice_cursor + cnt - 1) % cnt;
                        audio_play_click();
                        dirty = 1;
                    } else if (pressed & PAD_BUTTON_DOWN) {
                        ui.choice_cursor = (ui.choice_cursor + 1) % cnt;
                        audio_play_click();
                        dirty = 1;
                    } else if (pressed & PAD_BUTTON_A) {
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
                } else if (pressed & PAD_BUTTON_A) {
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
            } else if (ui.hide_ui && (pressed & PAD_BUTTON_A)) {
                ui.hide_ui = 0;
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_PAUSE) {
            if (pressed & (PAD_BUTTON_B | PAD_BUTTON_START)) {
                audio_play_click();
                ui.mode = SCREEN_GAMEPLAY;
                dirty = 1;
            } else if (pressed & PAD_BUTTON_UP) {
                ui.pause_cursor = (ui.pause_cursor + 5) % 6;
                audio_play_click();
                dirty = 1;
            } else if (pressed & PAD_BUTTON_DOWN) {
                ui.pause_cursor = (ui.pause_cursor + 1) % 6;
                audio_play_click();
                dirty = 1;
            } else if (pressed & PAD_BUTTON_A) {
                if (ui.pause_cursor == 0) {
                    audio_play_click();
                    ui.mode = SCREEN_GAMEPLAY;
                } else if (ui.pause_cursor == 1) {
                    if (memcard_save((uint32_t)ui.locale, ui.node_id) == 0) {
                        ui.has_save = 1;
                        audio_play_confirm();
                        show_toast(&ui, "メモリーカードA にセーブしました", "已保存至记忆卡 A");
                    } else {
                        show_toast(&ui, "メモリーカードA の保存に失敗しました", "记忆卡 A 保存失败");
                    }
                    ui.mode = SCREEN_GAMEPLAY;
                } else if (ui.pause_cursor == 2) {
                    uint32_t loc = 0, nid = 0;
                    if (memcard_load(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if ((int)loc != ui.locale) {
                            story_load(&story, (int)loc);
                            ui.locale = (int)loc;
                        }
                        enter_gameplay(&story, &ui, nid);
                        show_toast(&ui, "メモリーカードA からロードしました", "已从记忆卡 A 读取存档");
                    } else {
                        show_toast(&ui, "メモリーカードA にセーブがありません", "记忆卡 A 中未找到存档");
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
                    ui.has_save = memcard_has_save();
                    render_load_title();
                    audio_play_title_bgm();
                }
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_STEAM_QR) {
            if (pressed & PAD_BUTTON_Y) {
                audio_play_click();
                switch_locale(&story, &ui, qr_return_mode);
                dirty = 1;
            } else if (pressed & (PAD_BUTTON_A | PAD_BUTTON_B | PAD_BUTTON_START)) {
                audio_play_click();
                if (qr_return_mode == SCREEN_TITLE) {
                    ui.mode = SCREEN_TITLE;
                    ui.title_cursor = 0;
                    ui.has_save = memcard_has_save();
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
