#include "paths.h"
#include "story.h"
#include "render.h"
#include "audio.h"
#include "save.h"

#include <pspkernel.h>
#include <pspctrl.h>
#include <pspdisplay.h>
#include <stdio.h>

PSP_MODULE_INFO("MNADV_FREE_PSP", 0, 1, 0);
PSP_MAIN_THREAD_ATTR(THREAD_ATTR_USER | THREAD_ATTR_VFPU);

static volatile int g_running = 1;

static int exit_callback(int arg1, int arg2, void *common) {
    (void)arg1;
    (void)arg2;
    (void)common;
    g_running = 0;
    return 0;
}

static int callback_thread(SceSize args, void *argp) {
    (void)args;
    (void)argp;
    int cbid = sceKernelCreateCallback("Exit Callback", exit_callback, NULL);
    sceKernelRegisterExitCallback(cbid);
    sceKernelSleepThreadCB();
    return 0;
}

static void setup_callbacks(void) {
    int thid = sceKernelCreateThread("update_thread", callback_thread, 0x11, 0xFA0, 0, NULL);
    if (thid >= 0) {
        sceKernelStartThread(thid, 0, NULL);
    }
}

static uint32_t read_buttons_edge(uint32_t *prev_buttons) {
    SceCtrlData pad;
    if (sceCtrlPeekBufferPositive(&pad, 1) < 0) return 0;

    uint32_t cur = pad.Buttons;
    if (pad.Ly < 64)       cur |= PSP_CTRL_UP;
    else if (pad.Ly > 192) cur |= PSP_CTRL_DOWN;
    if (pad.Lx < 64)       cur |= PSP_CTRL_LEFT;
    else if (pad.Lx > 192) cur |= PSP_CTRL_RIGHT;

    uint32_t pressed = cur & ~(*prev_buttons);
    *prev_buttons = cur;
    return pressed;
}

static void show_toast(PspUiState *ui, const char *ja_msg, const char *zh_msg) {
    ui->toast_msg = (ui->locale == MNADV_LOCALE_ZH) ? zh_msg : ja_msg;
    ui->toast_timer = 120;
}

static void enter_gameplay(PspStory *story, PspUiState *ui, uint32_t node_id) {
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = (node_id < story->node_count) ? node_id : 0;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    ui->text_page = 0;
    ui->text_pages = 1;
    render_sync_scene(story, ui);
    const PspStoryNode *n = story_node(story, ui->node_id);
    if (n) audio_play_story_bgm(n->bgm_id);
}

static void switch_locale(PspStory *story, PspUiState *ui) {
    int next_loc = (ui->locale == MNADV_LOCALE_JA) ? MNADV_LOCALE_ZH : MNADV_LOCALE_JA;
    if (story_load(story, next_loc) == 0) {
        ui->locale = next_loc;
        ui->text_page = 0;
        if (ui->mode == SCREEN_GAMEPLAY || ui->mode == SCREEN_PAUSE) {
            if (ui->node_id >= story->node_count) ui->node_id = 0;
            render_sync_scene(story, ui);
            const PspStoryNode *n = story_node(story, ui->node_id);
            if (n) audio_play_story_bgm(n->bgm_id);
        }
    }
}

int main(int argc, char **argv) {
    setup_callbacks();
    sceCtrlSetSamplingCycle(0);
    sceCtrlSetSamplingMode(PSP_CTRL_MODE_ANALOG);

    psp_paths_init(argc > 0 ? argv[0] : NULL);

    PspStory story = {0};
    if (story_load(&story, MNADV_LOCALE_JA) != 0) {
        sceKernelExitGame();
        return 1;
    }

    if (render_init() != 0) {
        story_free(&story);
        sceKernelExitGame();
        return 1;
    }

    audio_init();

    PspUiState ui = {
        .mode = SCREEN_TITLE,
        .locale = MNADV_LOCALE_JA,
        .title_cursor = 0,
        .has_save = psp_save_exists(),
        .pause_cursor = 0,
        .choice_cursor = 0,
        .hide_ui = 0,
        .node_id = 0,
        .text_page = 0,
        .text_pages = 1,
        .frame_counter = 0,
        .toast_msg = NULL,
        .toast_timer = 0,
    };

    render_load_title();
    render_rebuild_ui(&story, &ui);
    audio_play_title_bgm();

    uint32_t prev_btn = 0;
    PspScreenMode qr_return_mode = SCREEN_TITLE;

    while (g_running) {
        uint32_t pressed = read_buttons_edge(&prev_btn);
        int dirty = 0;

        if (ui.toast_timer > 0) {
            ui.toast_timer--;
            if (ui.toast_timer == 0) {
                ui.toast_msg = NULL;
                dirty = 1;
            }
        }

        if (ui.mode == SCREEN_TITLE) {
            if (pressed & PSP_CTRL_UP) {
                ui.title_cursor = (ui.title_cursor + 3) % 4;
                audio_play_click();
                dirty = 1;
            } else if (pressed & PSP_CTRL_DOWN) {
                ui.title_cursor = (ui.title_cursor + 1) % 4;
                audio_play_click();
                dirty = 1;
            } else if (pressed & (PSP_CTRL_CROSS | PSP_CTRL_START)) {
                if (ui.title_cursor == 0) {
                    audio_play_confirm();
                    enter_gameplay(&story, &ui, 0);
                    dirty = 1;
                } else if (ui.title_cursor == 1) {
                    uint32_t loc = 0, nid = 0;
                    if (psp_save_read(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if ((int)loc != ui.locale) {
                            story_load(&story, (int)loc);
                            ui.locale = (int)loc;
                        }
                        enter_gameplay(&story, &ui, nid);
                    } else {
                        show_toast(&ui, "セーブが見つかりません", "未找到记忆棒存档");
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
            } else if (pressed & PSP_CTRL_SELECT) {
                audio_play_click();
                switch_locale(&story, &ui);
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_GAMEPLAY) {
            const PspStoryNode *n = story_node(&story, ui.node_id);
            if (pressed & PSP_CTRL_START) {
                audio_play_click();
                ui.mode = SCREEN_PAUSE;
                ui.pause_cursor = 0;
                dirty = 1;
            } else if (pressed & (PSP_CTRL_SQUARE | PSP_CTRL_CIRCLE)) {
                ui.hide_ui = !ui.hide_ui;
                dirty = 1;
            } else if (pressed & PSP_CTRL_TRIANGLE) {
                if (psp_save_write((uint32_t)ui.locale, ui.node_id) == 0) {
                    ui.has_save = 1;
                    audio_play_confirm();
                    show_toast(&ui, "セーブしました (MS)", "已保存至记忆棒");
                } else {
                    show_toast(&ui, "セーブが見つかりません", "未找到记忆棒存档");
                }
                dirty = 1;
            } else if (pressed & PSP_CTRL_SELECT) {
                audio_play_click();
                switch_locale(&story, &ui);
                dirty = 1;
            } else if (n && !ui.hide_ui) {
                if (n->choice_count > 0) {
                    int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                    if (pressed & PSP_CTRL_UP) {
                        ui.choice_cursor = (ui.choice_cursor + cnt - 1) % cnt;
                        audio_play_click();
                        dirty = 1;
                    } else if (pressed & PSP_CTRL_DOWN) {
                        ui.choice_cursor = (ui.choice_cursor + 1) % cnt;
                        audio_play_click();
                        dirty = 1;
                    } else if (pressed & PSP_CTRL_CROSS) {
                        uint16_t next_id = n->edges[ui.choice_cursor];
                        audio_play_confirm();
                        if (next_id < story.node_count) {
                            enter_gameplay(&story, &ui, next_id);
                        }
                        dirty = 1;
                    }
                } else if (pressed & PSP_CTRL_CROSS) {
                    if (ui.text_page + 1 < ui.text_pages) {
                        audio_play_click();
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
            } else if (ui.hide_ui && (pressed & PSP_CTRL_CROSS)) {
                ui.hide_ui = 0;
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_PAUSE) {
            if (pressed & (PSP_CTRL_CIRCLE | PSP_CTRL_START)) {
                audio_play_click();
                ui.mode = SCREEN_GAMEPLAY;
                dirty = 1;
            } else if (pressed & PSP_CTRL_UP) {
                ui.pause_cursor = (ui.pause_cursor + 5) % 6;
                audio_play_click();
                dirty = 1;
            } else if (pressed & PSP_CTRL_DOWN) {
                ui.pause_cursor = (ui.pause_cursor + 1) % 6;
                audio_play_click();
                dirty = 1;
            } else if (pressed & PSP_CTRL_CROSS) {
                if (ui.pause_cursor == 0) {
                    audio_play_click();
                    ui.mode = SCREEN_GAMEPLAY;
                } else if (ui.pause_cursor == 1) {
                    if (psp_save_write((uint32_t)ui.locale, ui.node_id) == 0) {
                        ui.has_save = 1;
                        audio_play_confirm();
                        show_toast(&ui, "セーブしました (MS)", "已保存至记忆棒");
                    } else {
                        show_toast(&ui, "セーブが見つかりません", "未找到记忆棒存档");
                    }
                    ui.mode = SCREEN_GAMEPLAY;
                } else if (ui.pause_cursor == 2) {
                    uint32_t loc = 0, nid = 0;
                    if (psp_save_read(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if ((int)loc != ui.locale) {
                            story_load(&story, (int)loc);
                            ui.locale = (int)loc;
                        }
                        enter_gameplay(&story, &ui, nid);
                        show_toast(&ui, "ロードしました (MS)", "已从记忆棒读取存档");
                    } else {
                        show_toast(&ui, "セーブが見つかりません", "未找到记忆棒存档");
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
                    ui.has_save = psp_save_exists();
                    render_load_title();
                    audio_play_title_bgm();
                }
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_STEAM_QR) {
            if (pressed & PSP_CTRL_SELECT) {
                audio_play_click();
                switch_locale(&story, &ui);
                dirty = 1;
            } else if (pressed & (PSP_CTRL_CROSS | PSP_CTRL_CIRCLE | PSP_CTRL_START)) {
                audio_play_click();
                if (qr_return_mode == SCREEN_TITLE) {
                    ui.mode = SCREEN_TITLE;
                    ui.title_cursor = 0;
                    ui.has_save = psp_save_exists();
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
    sceKernelExitGame();
    return 0;
}
