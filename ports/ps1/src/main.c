#include "story.h"
#include "cdio.h"
#include "audio.h"
#include "memcard.h"
#include "render.h"

#include <psxapi.h>
#include <psxpad.h>
#include <stdio.h>
#include <string.h>

static uint8_t g_pad_buff[2][34];
Ps1UiState g_mnadv_ui;

static uint16_t read_buttons_edge(uint16_t *prev_btn) {
    PADTYPE *pad = (PADTYPE *)g_pad_buff[0];
    if (pad->stat != 0) {
        *prev_btn = 0;
        return 0;
    }
    if (pad->type != PAD_ID_DIGITAL &&
        pad->type != PAD_ID_ANALOG_STICK &&
        pad->type != PAD_ID_ANALOG) {
        *prev_btn = 0;
        return 0;
    }

    uint16_t cur = (uint16_t)(~pad->btn);
    /* Support analog stick on DualShock as D-Pad mirror */
    if (pad->type == PAD_ID_ANALOG_STICK || pad->type == PAD_ID_ANALOG) {
        if (pad->ls_y < 64)  cur |= PAD_UP;
        if (pad->ls_y > 192) cur |= PAD_DOWN;
        if (pad->ls_x < 64)  cur |= PAD_LEFT;
        if (pad->ls_x > 192) cur |= PAD_RIGHT;
    }

    uint16_t pressed = (uint16_t)(cur & ~(*prev_btn));
    *prev_btn = cur;
    return pressed;
}

static void show_toast(Ps1UiState *ui, const char *ja_msg, const char *zh_msg) {
    ui->toast_msg = (ui->locale == MNADV_LOCALE_ZH) ? zh_msg : ja_msg;
    ui->toast_timer = 120;
}

static void enter_gameplay(Ps1Story *story, Ps1UiState *ui, uint32_t node_id) {
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = (node_id < story->node_count) ? node_id : 0;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    render_compute_pages(story, ui);
    render_sync_scene(story, ui);
    const Ps1StoryNode *n = story_node(story, ui->node_id);
    if (n) audio_play_story_bgm(n->bgm_id);
}

static void switch_locale(Ps1Story *story, Ps1UiState *ui) {
    int next_loc = (ui->locale == MNADV_LOCALE_JA) ? MNADV_LOCALE_ZH : MNADV_LOCALE_JA;
    if (story_load(story, next_loc) == 0) {
        ui->locale = next_loc;
        if (ui->mode == SCREEN_GAMEPLAY || ui->mode == SCREEN_PAUSE) {
            if (ui->node_id >= story->node_count) ui->node_id = 0;
            render_compute_pages(story, ui);
            render_sync_scene(story, ui);
            const Ps1StoryNode *n = story_node(story, ui->node_id);
            if (n) audio_play_story_bgm(n->bgm_id);
        }
    }
}

int main(int argc, const char **argv) {
    (void)argc;
    (void)argv;

    render_init_gpu();
    cdio_init();
    if (render_init() != 0) {
        printf("Fatal: render_init failed\n");
        for (;;) {}
    }

    audio_init();

    /* Initialize Controller & Memory Card BIOS drivers together */
    InitPAD(g_pad_buff[0], 34, g_pad_buff[1], 34);
    memcard_init();
    ChangeClearPAD(0);

    Ps1Story story;
    memset(&story, 0, sizeof(story));
    if (story_load(&story, MNADV_LOCALE_JA) != 0) {
        printf("Fatal: story_load JA failed\n");
        for (;;) {}
    }

    memset(&g_mnadv_ui, 0, sizeof(g_mnadv_ui));
    g_mnadv_ui.mode = SCREEN_TITLE;
    g_mnadv_ui.locale = MNADV_LOCALE_JA;
    g_mnadv_ui.has_save = memcard_has_save();

    render_load_title();
    render_rebuild_ui(&story, &g_mnadv_ui);
    audio_play_title_bgm();

    uint16_t prev_btn = 0;
    Ps1ScreenMode qr_return_mode = SCREEN_TITLE;

    for (;;) {
        audio_poll();
        uint16_t pressed = read_buttons_edge(&prev_btn);
        int dirty = 0;

        if (g_mnadv_ui.toast_timer > 0) {
            g_mnadv_ui.toast_timer--;
            if (g_mnadv_ui.toast_timer == 0) {
                g_mnadv_ui.toast_msg = NULL;
                dirty = 1;
            }
        }

        if (g_mnadv_ui.mode == SCREEN_TITLE) {
            if (pressed & PAD_UP) {
                g_mnadv_ui.title_cursor = (g_mnadv_ui.title_cursor + 3) % 4;
                audio_play_click();
                dirty = 1;
            } else if (pressed & PAD_DOWN) {
                g_mnadv_ui.title_cursor = (g_mnadv_ui.title_cursor + 1) % 4;
                audio_play_click();
                dirty = 1;
            } else if (pressed & (PAD_CROSS | PAD_START)) {
                if (g_mnadv_ui.title_cursor == 0) {
                    audio_play_confirm();
                    enter_gameplay(&story, &g_mnadv_ui, 0);
                    dirty = 1;
                } else if (g_mnadv_ui.title_cursor == 1) {
                    uint32_t loc = 0, nid = 0;
                    if (memcard_load(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if ((int)loc != g_mnadv_ui.locale) {
                            story_load(&story, (int)loc);
                            g_mnadv_ui.locale = (int)loc;
                        }
                        enter_gameplay(&story, &g_mnadv_ui, nid);
                    } else {
                        show_toast(&g_mnadv_ui, "セーブデータが見つかりません", "未找到记忆卡存档");
                    }
                    dirty = 1;
                } else if (g_mnadv_ui.title_cursor == 2) {
                    audio_play_click();
                    switch_locale(&story, &g_mnadv_ui);
                    dirty = 1;
                } else {
                    audio_play_confirm();
                    qr_return_mode = SCREEN_TITLE;
                    g_mnadv_ui.mode = SCREEN_STEAM_QR;
                    dirty = 1;
                }
            } else if (pressed & PAD_TRIANGLE) {
                audio_play_click();
                switch_locale(&story, &g_mnadv_ui);
                dirty = 1;
            }
        } else if (g_mnadv_ui.mode == SCREEN_GAMEPLAY) {
            const Ps1StoryNode *n = story_node(&story, g_mnadv_ui.node_id);
            if (pressed & PAD_START) {
                audio_play_click();
                g_mnadv_ui.mode = SCREEN_PAUSE;
                g_mnadv_ui.pause_cursor = 0;
                dirty = 1;
            } else if (pressed & PAD_CIRCLE) {
                g_mnadv_ui.hide_ui = !g_mnadv_ui.hide_ui;
                dirty = 1;
            } else if (pressed & PAD_SQUARE) {
                if (memcard_save((uint32_t)g_mnadv_ui.locale, g_mnadv_ui.node_id) == 0) {
                    g_mnadv_ui.has_save = 1;
                    audio_play_confirm();
                    show_toast(&g_mnadv_ui, "メモリーカードにセーブしました", "已保存至记忆卡");
                } else {
                    g_mnadv_ui.toast_msg = memcard_last_err();
                    g_mnadv_ui.toast_timer = 180;
                }
                dirty = 1;
            } else if (pressed & PAD_TRIANGLE) {
                audio_play_click();
                switch_locale(&story, &g_mnadv_ui);
                dirty = 1;
            } else if (n && !g_mnadv_ui.hide_ui) {
                int on_last_page = (g_mnadv_ui.page_idx + 1 >= g_mnadv_ui.page_count);
                if (!on_last_page) {
                    if (pressed & PAD_CROSS) {
                        g_mnadv_ui.page_idx++;
                        audio_play_click();
                        dirty = 1;
                    }
                } else if (n->choice_count > 0) {
                    int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                    if (pressed & PAD_UP) {
                        g_mnadv_ui.choice_cursor = (g_mnadv_ui.choice_cursor + cnt - 1) % cnt;
                        audio_play_click();
                        dirty = 1;
                    } else if (pressed & PAD_DOWN) {
                        g_mnadv_ui.choice_cursor = (g_mnadv_ui.choice_cursor + 1) % cnt;
                        audio_play_click();
                        dirty = 1;
                    } else if (pressed & PAD_CROSS) {
                        uint16_t next_id = n->edges[g_mnadv_ui.choice_cursor];
                        audio_play_confirm();
                        if (next_id < story.node_count) {
                            enter_gameplay(&story, &g_mnadv_ui, next_id);
                        }
                        dirty = 1;
                    }
                } else if (pressed & PAD_CROSS) {
                    if (story_is_terminal(n) || n->edges[0] >= story.node_count) {
                        audio_play_confirm();
                        render_load_title();
                        audio_play_title_bgm();
                        qr_return_mode = SCREEN_TITLE;
                        g_mnadv_ui.mode = SCREEN_STEAM_QR;
                    } else {
                        enter_gameplay(&story, &g_mnadv_ui, n->edges[0]);
                    }
                    dirty = 1;
                }
            } else if (g_mnadv_ui.hide_ui && (pressed & PAD_CROSS)) {
                g_mnadv_ui.hide_ui = 0;
                dirty = 1;
            }
        } else if (g_mnadv_ui.mode == SCREEN_PAUSE) {
            if (pressed & (PAD_CIRCLE | PAD_START)) {
                audio_play_click();
                g_mnadv_ui.mode = SCREEN_GAMEPLAY;
                dirty = 1;
            } else if (pressed & PAD_UP) {
                g_mnadv_ui.pause_cursor = (g_mnadv_ui.pause_cursor + 5) % 6;
                audio_play_click();
                dirty = 1;
            } else if (pressed & PAD_DOWN) {
                g_mnadv_ui.pause_cursor = (g_mnadv_ui.pause_cursor + 1) % 6;
                audio_play_click();
                dirty = 1;
            } else if (pressed & PAD_CROSS) {
                if (g_mnadv_ui.pause_cursor == 0) {
                    audio_play_click();
                    g_mnadv_ui.mode = SCREEN_GAMEPLAY;
                } else if (g_mnadv_ui.pause_cursor == 1) {
                    if (memcard_save((uint32_t)g_mnadv_ui.locale, g_mnadv_ui.node_id) == 0) {
                        g_mnadv_ui.has_save = 1;
                        audio_play_confirm();
                        show_toast(&g_mnadv_ui, "メモリーカードにセーブしました", "已保存至记忆卡");
                    } else {
                        show_toast(&g_mnadv_ui, "メモリーカードエラー", "记忆卡读写失败");
                    }
                    g_mnadv_ui.mode = SCREEN_GAMEPLAY;
                } else if (g_mnadv_ui.pause_cursor == 2) {
                    uint32_t loc = 0, nid = 0;
                    if (memcard_load(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if ((int)loc != g_mnadv_ui.locale) {
                            story_load(&story, (int)loc);
                            g_mnadv_ui.locale = (int)loc;
                        }
                        enter_gameplay(&story, &g_mnadv_ui, nid);
                        show_toast(&g_mnadv_ui, "メモリーカードからロードしました", "已从记忆卡读取存档");
                    } else {
                        show_toast(&g_mnadv_ui, "セーブデータが見つかりません", "未找到记忆卡存档");
                    }
                } else if (g_mnadv_ui.pause_cursor == 3) {
                    audio_play_click();
                    switch_locale(&story, &g_mnadv_ui);
                } else if (g_mnadv_ui.pause_cursor == 4) {
                    audio_play_confirm();
                    qr_return_mode = SCREEN_PAUSE;
                    g_mnadv_ui.mode = SCREEN_STEAM_QR;
                } else {
                    audio_play_confirm();
                    g_mnadv_ui.mode = SCREEN_TITLE;
                    g_mnadv_ui.title_cursor = 0;
                    g_mnadv_ui.has_save = memcard_has_save();
                    render_load_title();
                    audio_play_title_bgm();
                }
                dirty = 1;
            }
        } else if (g_mnadv_ui.mode == SCREEN_STEAM_QR) {
            if (pressed & PAD_TRIANGLE) {
                audio_play_click();
                switch_locale(&story, &g_mnadv_ui);
                dirty = 1;
            } else if (pressed & (PAD_CROSS | PAD_CIRCLE | PAD_START)) {
                audio_play_click();
                if (qr_return_mode == SCREEN_TITLE) {
                    g_mnadv_ui.mode = SCREEN_TITLE;
                    g_mnadv_ui.title_cursor = 0;
                    g_mnadv_ui.has_save = memcard_has_save();
                } else {
                    g_mnadv_ui.mode = qr_return_mode;
                }
                dirty = 1;
            }
        }

        if (dirty) {
            render_rebuild_ui(&story, &g_mnadv_ui);
        }
        render_frame(&story, &g_mnadv_ui);
        g_mnadv_ui.frame_counter++;
    }

    render_shutdown();
    story_free(&story);
    return 0;
}
