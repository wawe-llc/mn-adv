#include "gba_hw.h"
#include "story.h"
#include "render.h"
#include "audio.h"
#include "sram.h"

static volatile uint32_t g_frame_count = 0;

IWRAM_CODE void gba_irq_handler(void) {
    uint16_t flags = REG_IF & REG_IE;
    if (flags & IRQ_VBLANK) {
        audio_vblank_dma_swap();
        audio_mix_next_frame();
        g_frame_count++;
    }
    REG_IF = flags;
    REG_IFBIOS |= flags;
}

static uint16_t read_keys_edge(uint16_t *prev_keys) {
    uint16_t cur = (uint16_t)(~REG_KEYINPUT) & 0x03FFu;
    uint16_t pressed = cur & (uint16_t)(~(*prev_keys));
    *prev_keys = cur;
    return pressed;
}

static void show_toast(GbaUiState *ui, const char *ja_msg, const char *zh_msg) {
    ui->toast_msg = (ui->locale == MNADV_LOCALE_ZH) ? zh_msg : ja_msg;
    ui->toast_timer = 110;
}

static void enter_gameplay(GbaStory *story, GbaUiState *ui, uint32_t node_id) {
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = (node_id < story->node_count) ? node_id : 0;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    render_sync_scene(story, ui);
    const GbaStoryNode *n = story_node(story, ui->node_id);
    if (n) audio_play_story_bgm(n->bgm_id);
}

static void switch_locale(GbaStory *story, GbaUiState *ui) {
    int next_loc = (ui->locale == MNADV_LOCALE_JA) ? MNADV_LOCALE_ZH : MNADV_LOCALE_JA;
    if (story_load(story, next_loc) == 0) {
        ui->locale = next_loc;
        if (ui->mode == SCREEN_GAMEPLAY || ui->mode == SCREEN_PAUSE) {
            if (ui->node_id >= story->node_count) ui->node_id = 0;
            render_sync_scene(story, ui);
            const GbaStoryNode *n = story_node(story, ui->node_id);
            if (n) audio_play_story_bgm(n->bgm_id);
        }
    }
}

int main(void) {
    /* Optimal cartridge ROM waitstates + prefetch buffer */
    REG_WAITCNT = 0x4317u;

    /* Video Mode 3 (240x160 15-bit BGR555) + BG2 enabled, 1:1 affine identity */
    REG_DISPCNT = DISPCNT_MODE_3 | DISPCNT_BG2;
    REG_BG2PA = 0x0100;
    REG_BG2PB = 0x0000;
    REG_BG2PC = 0x0000;
    REG_BG2PD = 0x0100;

    GbaStory story = {0};
    story_load(&story, MNADV_LOCALE_JA);
    render_init();
    audio_init();

    /* Enable VBlank IRQ before entering loop */
    REG_DISPSTAT = DISPSTAT_VBLANK_IRQ;
    REG_IE = IRQ_VBLANK;
    REG_IME = 1;

    GbaUiState ui = {
        .mode = SCREEN_TITLE,
        .locale = MNADV_LOCALE_JA,
        .title_cursor = 0,
        .has_save = sram_has_save(),
        .pause_cursor = 0,
        .choice_cursor = 0,
        .hide_ui = 0,
        .node_id = 0,
        .page_idx = 0,
        .page_count = 1,
        .toast_msg = 0,
        .toast_timer = 0,
    };

    render_load_title();
    render_compose(&story, &ui);
    audio_play_title_bgm();

    /* Present initial frame immediately in VBlank */
    gba_vblank_intr_wait();
    render_present_vblank();

    uint16_t prev_keys = (uint16_t)(~REG_KEYINPUT) & 0x03FFu;
    GbaScreenMode qr_return_mode = SCREEN_TITLE;

    for (;;) {
        uint16_t pressed = read_keys_edge(&prev_keys);
        int dirty = 0;

        if (ui.toast_timer > 0) {
            ui.toast_timer--;
            if (ui.toast_timer == 0) {
                ui.toast_msg = 0;
                dirty = 1;
            }
        }

        if (ui.mode == SCREEN_TITLE) {
            if (pressed & KEY_UP) {
                ui.title_cursor = (ui.title_cursor + 3) % 4;
                audio_play_click();
                dirty = 1;
            } else if (pressed & KEY_DOWN) {
                ui.title_cursor = (ui.title_cursor + 1) % 4;
                audio_play_click();
                dirty = 1;
            } else if (pressed & (KEY_A | KEY_START)) {
                if (ui.title_cursor == 0) {
                    audio_play_confirm();
                    enter_gameplay(&story, &ui, 0);
                    dirty = 1;
                } else if (ui.title_cursor == 1) {
                    uint32_t loc = 0, nid = 0;
                    if (sram_load(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if ((int)loc != ui.locale) {
                            story_load(&story, (int)loc);
                            ui.locale = (int)loc;
                        }
                        enter_gameplay(&story, &ui, nid);
                    } else {
                        show_toast(&ui, "セーブデータがありません", "未找到 SRAM 存档");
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
            } else if (pressed & KEY_SELECT) {
                audio_play_click();
                switch_locale(&story, &ui);
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_GAMEPLAY) {
            const GbaStoryNode *n = story_node(&story, ui.node_id);
            if (pressed & KEY_START) {
                audio_play_click();
                ui.mode = SCREEN_PAUSE;
                ui.pause_cursor = 0;
                dirty = 1;
            } else if (pressed & KEY_B) {
                ui.hide_ui = !ui.hide_ui;
                dirty = 1;
            } else if (pressed & KEY_R) {
                if (sram_save((uint32_t)ui.locale, ui.node_id) == 0) {
                    ui.has_save = 1;
                    audio_play_confirm();
                    show_toast(&ui, "SRAM に保存しました", "已保存至 SRAM");
                } else {
                    show_toast(&ui, "セーブデータがありません", "未找到 SRAM 存档");
                }
                dirty = 1;
            } else if (pressed & KEY_SELECT) {
                audio_play_click();
                switch_locale(&story, &ui);
                dirty = 1;
            } else if (n && !ui.hide_ui) {
                int on_last_page = (ui.page_idx + 1 >= ui.page_count);
                if (pressed & KEY_L) {
                    if (ui.page_idx > 0) {
                        ui.page_idx--;
                        audio_play_click();
                        dirty = 1;
                    }
                } else if (n->choice_count > 0 && on_last_page) {
                    int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                    if (pressed & KEY_UP) {
                        ui.choice_cursor = (ui.choice_cursor + cnt - 1) % cnt;
                        audio_play_click();
                        dirty = 1;
                    } else if (pressed & KEY_DOWN) {
                        ui.choice_cursor = (ui.choice_cursor + 1) % cnt;
                        audio_play_click();
                        dirty = 1;
                    } else if (pressed & KEY_A) {
                        uint16_t next_id = n->edges[ui.choice_cursor];
                        audio_play_confirm();
                        if (next_id < story.node_count) {
                            enter_gameplay(&story, &ui, next_id);
                        }
                        dirty = 1;
                    }
                } else if (pressed & KEY_A) {
                    if (!on_last_page) {
                        ui.page_idx++;
                        audio_play_click();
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
            } else if (ui.hide_ui && (pressed & KEY_A)) {
                ui.hide_ui = 0;
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_PAUSE) {
            if (pressed & (KEY_B | KEY_START)) {
                audio_play_click();
                ui.mode = SCREEN_GAMEPLAY;
                dirty = 1;
            } else if (pressed & KEY_UP) {
                ui.pause_cursor = (ui.pause_cursor + 5) % 6;
                audio_play_click();
                dirty = 1;
            } else if (pressed & KEY_DOWN) {
                ui.pause_cursor = (ui.pause_cursor + 1) % 6;
                audio_play_click();
                dirty = 1;
            } else if (pressed & KEY_A) {
                if (ui.pause_cursor == 0) {
                    audio_play_click();
                    ui.mode = SCREEN_GAMEPLAY;
                } else if (ui.pause_cursor == 1) {
                    if (sram_save((uint32_t)ui.locale, ui.node_id) == 0) {
                        ui.has_save = 1;
                        audio_play_confirm();
                        show_toast(&ui, "SRAM に保存しました", "已保存至 SRAM");
                    } else {
                        show_toast(&ui, "セーブデータがありません", "未找到 SRAM 存档");
                    }
                    ui.mode = SCREEN_GAMEPLAY;
                } else if (ui.pause_cursor == 2) {
                    uint32_t loc = 0, nid = 0;
                    if (sram_load(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if ((int)loc != ui.locale) {
                            story_load(&story, (int)loc);
                            ui.locale = (int)loc;
                        }
                        enter_gameplay(&story, &ui, nid);
                        show_toast(&ui, "SRAM から読み込みました", "已读取 SRAM 存档");
                    } else {
                        show_toast(&ui, "セーブデータがありません", "未找到 SRAM 存档");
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
                    render_load_title();
                    audio_play_title_bgm();
                }
                dirty = 1;
            }
        } else if (ui.mode == SCREEN_STEAM_QR) {
            if (pressed & (KEY_A | KEY_B | KEY_START)) {
                audio_play_click();
                ui.mode = qr_return_mode;
                dirty = 1;
            } else if (pressed & KEY_SELECT) {
                audio_play_click();
                switch_locale(&story, &ui);
                dirty = 1;
            }
        }

        if (dirty) {
            render_compose(&story, &ui);
        }

        gba_vblank_intr_wait();
        if (dirty) {
            render_present_vblank();
        }
    }
    return 0;
}
