#include "story.h"
#include "render.h"
#include "audio.h"
#include "mc.h"

#include <tamtypes.h>
#include <kernel.h>
#include <sifrpc.h>
#include <loadfile.h>
#include <iopcontrol.h>
#include <iopheap.h>
#include <sbv_patches.h>
#include <libcdvd.h>
#include <libpad.h>
#include <stdio.h>
#include <string.h>

extern unsigned char freesio2_irx[];
extern unsigned int size_freesio2_irx;
extern unsigned char freepad_irx[];
extern unsigned int size_freepad_irx;
extern unsigned char mcman_irx[];
extern unsigned int size_mcman_irx;
extern unsigned char mcserv_irx[];
extern unsigned int size_mcserv_irx;
extern unsigned char libsd_irx[];
extern unsigned int size_libsd_irx;
extern unsigned char audsrv_irx[];
extern unsigned int size_audsrv_irx;
extern unsigned char cdfs_irx[];
extern unsigned int size_cdfs_irx;

static char g_pad_buf[256] __attribute__((aligned(64)));
static int g_pad_ready = 0;

static void init_iop_and_modules(void) {
    int ret = 0;
    sceSifInitRpc(0);
    SifLoadFileInit();
    SifInitIopHeap();

    sceCdInit(SCECdINIT);
    sceCdMmode(SCECdMmodeDvd);

    /* Prefer embedded open-source IRXs on real PS2; fall back to HLE rom0: on Play! */
    if (SifLoadModule("rom0:SIO2MAN", 0, NULL) < 0) {
        SifExecModuleBuffer(freesio2_irx, size_freesio2_irx, 0, NULL, &ret);
    }
    if (SifLoadModule("rom0:PADMAN", 0, NULL) < 0) {
        SifExecModuleBuffer(freepad_irx, size_freepad_irx, 0, NULL, &ret);
    }
    if (SifLoadModule("rom0:MCMAN", 0, NULL) < 0) {
        SifExecModuleBuffer(mcman_irx, size_mcman_irx, 0, NULL, &ret);
    }
    if (SifLoadModule("rom0:MCSERV", 0, NULL) < 0) {
        SifExecModuleBuffer(mcserv_irx, size_mcserv_irx, 0, NULL, &ret);
    }
    if (SifLoadModule("rom0:LIBSD", 0, NULL) < 0) {
        SifExecModuleBuffer(libsd_irx, size_libsd_irx, 0, NULL, &ret);
    }
    SifExecModuleBuffer(audsrv_irx, size_audsrv_irx, 0, NULL, &ret);
}

static void init_pad(void) {
    padInit(0);
    if (padPortOpen(0, 0, g_pad_buf) == 1) {
        g_pad_ready = 1;
    }
}

static uint32_t read_pad_edge(uint32_t *prev_buttons, uint32_t *prev_dir) {
    if (!g_pad_ready) return 0;
    int state = padGetState(0, 0);
    if (state != PAD_STATE_STABLE && state != PAD_STATE_FINDCTP1) {
        return 0;
    }
    struct padButtonStatus btns;
    if (padRead(0, 0, &btns) == 0) return 0;

    /* PS2 pad buttons are active-low */
    uint32_t cur = (uint32_t)(0xFFFFu ^ btns.btns);
    uint32_t dir = 0;
    if ((cur & PAD_UP)    || btns.ljoy_v < 0x40) dir |= PAD_UP;
    if ((cur & PAD_DOWN)  || btns.ljoy_v > 0xC0) dir |= PAD_DOWN;
    if ((cur & PAD_LEFT)  || btns.ljoy_h < 0x40) dir |= PAD_LEFT;
    if ((cur & PAD_RIGHT) || btns.ljoy_h > 0xC0) dir |= PAD_RIGHT;

    uint32_t pressed = (cur & ~(*prev_buttons)) | (dir & ~(*prev_dir));
    *prev_buttons = cur;
    *prev_dir = dir;
    return pressed;
}

static void show_toast(Ps2UiState *ui, const char *ja_msg, const char *zh_msg) {
    ui->toast_msg = (ui->locale == MNADV_LOCALE_ZH) ? zh_msg : ja_msg;
    ui->toast_timer = 120;
}

static void enter_gameplay(Ps2Story *story, Ps2UiState *ui, uint32_t node_id) {
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = (node_id < story->node_count) ? node_id : 0;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    render_sync_scene(story, ui);
    const Ps2StoryNode *n = story_node(story, ui->node_id);
    if (n) audio_play_story_bgm(n->bgm_id);
}

static void switch_locale(Ps2Story *story, Ps2UiState *ui) {
    int next_loc = (ui->locale == MNADV_LOCALE_JA) ? MNADV_LOCALE_ZH : MNADV_LOCALE_JA;
    if (story_load(story, next_loc) == 0) {
        ui->locale = next_loc;
        if (ui->mode == SCREEN_GAMEPLAY || ui->mode == SCREEN_PAUSE) {
            if (ui->node_id >= story->node_count) ui->node_id = 0;
            render_sync_scene(story, ui);
            const Ps2StoryNode *n = story_node(story, ui->node_id);
            if (n) audio_play_story_bgm(n->bgm_id);
        }
    }
}

int main(int argc, char **argv) {
    (void)argc;
    (void)argv;

    init_iop_and_modules();
    init_pad();
    mc_init_system();

    Ps2Story story = {0};
    if (story_load(&story, MNADV_LOCALE_JA) != 0) {
        printf("Fatal: failed to load DATA/STORY_JA.BIN\n");
        SleepThread();
        return 1;
    }

    if (render_init() != 0) {
        printf("Fatal: render_init failed\n");
        SleepThread();
        return 1;
    }

    audio_init();

    Ps2UiState ui = {
        .mode = SCREEN_TITLE,
        .locale = MNADV_LOCALE_JA,
        .title_cursor = 0,
        .has_save = mc_has_save(),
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
    Ps2ScreenMode qr_return_mode = SCREEN_TITLE;

    for (;;) {
        audio_poll();
        uint32_t pressed = read_pad_edge(&prev_btn, &prev_dir);
        int dirty = 0;

        if (ui.toast_timer > 0) {
            ui.toast_timer--;
            if (ui.toast_timer == 0) {
                ui.toast_msg = NULL;
                dirty = 1;
            }
        }

        if (ui.mode == SCREEN_TITLE) {
            if (pressed & PAD_UP) {
                ui.title_cursor = (ui.title_cursor + 3) % 4;
                audio_play_click();
                dirty = 1;
            } else if (pressed & PAD_DOWN) {
                ui.title_cursor = (ui.title_cursor + 1) % 4;
                audio_play_click();
                dirty = 1;
            } else if (pressed & (PAD_CROSS | PAD_START)) {
                if (ui.title_cursor == 0) {
                    audio_play_confirm();
                    enter_gameplay(&story, &ui, 0);
                    dirty = 1;
                } else if (ui.title_cursor == 1) {
                    uint32_t loc = 0, nid = 0;
                    if (mc_load(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if ((int)loc != ui.locale) {
                            story_load(&story, (int)loc);
                            ui.locale = (int)loc;
                        }
                        enter_gameplay(&story, &ui, nid);
                    } else {
                        show_toast(&ui, "セーブデータが見つかりません", "未找到记忆卡存档");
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
            } else if (pressed & PAD_TRIANGLE) {
                audio_play_click();
                switch_locale(&story, &ui);
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_GAMEPLAY) {
            const Ps2StoryNode *n = story_node(&story, ui.node_id);
            if (pressed & PAD_START) {
                audio_play_click();
                ui.mode = SCREEN_PAUSE;
                ui.pause_cursor = 0;
                dirty = 1;
            } else if (pressed & PAD_CIRCLE) {
                ui.hide_ui = !ui.hide_ui;
                dirty = 1;
            } else if (pressed & PAD_SQUARE) {
                if (mc_save((uint32_t)ui.locale, ui.node_id) == 0) {
                    ui.has_save = 1;
                    audio_play_confirm();
                    show_toast(&ui, "メモリーカードにセーブしました", "已保存至记忆卡");
                } else {
                    show_toast(&ui, "セーブデータが見つかりません", "未找到记忆卡存档");
                }
                dirty = 1;
            } else if (pressed & PAD_TRIANGLE) {
                audio_play_click();
                switch_locale(&story, &ui);
                dirty = 1;
            } else if (n && !ui.hide_ui) {
                if (n->choice_count > 0) {
                    int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                    if (pressed & PAD_UP) {
                        ui.choice_cursor = (ui.choice_cursor + cnt - 1) % cnt;
                        audio_play_click();
                        dirty = 1;
                    } else if (pressed & PAD_DOWN) {
                        ui.choice_cursor = (ui.choice_cursor + 1) % cnt;
                        audio_play_click();
                        dirty = 1;
                    } else if (pressed & PAD_CROSS) {
                        uint16_t next_id = n->edges[ui.choice_cursor];
                        audio_play_confirm();
                        if (next_id < story.node_count) {
                            enter_gameplay(&story, &ui, next_id);
                        }
                        dirty = 1;
                    }
                } else if (pressed & PAD_CROSS) {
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
            } else if (ui.hide_ui && (pressed & PAD_CROSS)) {
                ui.hide_ui = 0;
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_PAUSE) {
            if (pressed & (PAD_CIRCLE | PAD_START)) {
                audio_play_click();
                ui.mode = SCREEN_GAMEPLAY;
                dirty = 1;
            } else if (pressed & PAD_UP) {
                ui.pause_cursor = (ui.pause_cursor + 5) % 6;
                audio_play_click();
                dirty = 1;
            } else if (pressed & PAD_DOWN) {
                ui.pause_cursor = (ui.pause_cursor + 1) % 6;
                audio_play_click();
                dirty = 1;
            } else if (pressed & PAD_CROSS) {
                if (ui.pause_cursor == 0) {
                    audio_play_click();
                    ui.mode = SCREEN_GAMEPLAY;
                } else if (ui.pause_cursor == 1) {
                    if (mc_save((uint32_t)ui.locale, ui.node_id) == 0) {
                        ui.has_save = 1;
                        audio_play_confirm();
                        show_toast(&ui, "メモリーカードにセーブしました", "已保存至记忆卡");
                    } else {
                        show_toast(&ui, "セーブデータが見つかりません", "未找到记忆卡存档");
                    }
                    ui.mode = SCREEN_GAMEPLAY;
                } else if (ui.pause_cursor == 2) {
                    uint32_t loc = 0, nid = 0;
                    if (mc_load(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if ((int)loc != ui.locale) {
                            story_load(&story, (int)loc);
                            ui.locale = (int)loc;
                        }
                        enter_gameplay(&story, &ui, nid);
                        show_toast(&ui, "メモリーカードからロードしました", "已从记忆卡读取存档");
                    } else {
                        show_toast(&ui, "セーブデータが見つかりません", "未找到记忆卡存档");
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
                    ui.has_save = mc_has_save();
                    render_load_title();
                    audio_play_title_bgm();
                }
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_STEAM_QR) {
            if (pressed & PAD_TRIANGLE) {
                audio_play_click();
                switch_locale(&story, &ui);
                dirty = 1;
            } else if (pressed & (PAD_CROSS | PAD_CIRCLE | PAD_START)) {
                audio_play_click();
                if (qr_return_mode == SCREEN_TITLE) {
                    ui.mode = SCREEN_TITLE;
                    ui.title_cursor = 0;
                    ui.has_save = mc_has_save();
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
