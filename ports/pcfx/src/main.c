#include "story.h"
#include "cdio.h"
#include "audio.h"
#include "bram.h"
#include "render.h"
#include "data_toc.h"

#include <eris/low/scsi.h>
#include <eris/pad.h>
#include <eris/tetsu.h>
#include <string.h>

#define FX_PAD_I      (1u << 0)
#define FX_PAD_II     (1u << 1)
#define FX_PAD_III    (1u << 2)
#define FX_PAD_IV     (1u << 3)
#define FX_PAD_V      (1u << 4)
#define FX_PAD_VI     (1u << 5)
#define FX_PAD_SELECT (1u << 6)
#define FX_PAD_RUN    (1u << 7)
#define FX_PAD_UP     (1u << 8)
#define FX_PAD_RIGHT  (1u << 9)
#define FX_PAD_DOWN   (1u << 10)
#define FX_PAD_LEFT   (1u << 11)

static PcfxStory g_story;
static PcfxUiState g_ui;

static void wait_vblank_tick(void) {
    uint32_t w;
    for (w = 0; w < 0x30000u; w++) {
        if (eris_tetsu_get_raster() < 240) break;
    }
    for (w = 0; w < 0x30000u; w++) {
        if (eris_tetsu_get_raster() >= 240) break;
    }
}

static uint32_t read_buttons_edge(uint32_t *prev_btn) {
    if (!eris_pad_connected(0)) {
        *prev_btn = 0;
        return 0;
    }
    uint32_t cur = eris_pad_read(0) & 0x0FFFu;
    uint32_t pressed = cur & ~(*prev_btn);
    *prev_btn = cur;
    return pressed;
}

static void show_toast(PcfxUiState *ui, const char *ja_msg, const char *zh_msg) {
    ui->toast_msg = (ui->locale == MNADV_LOCALE_ZH) ? zh_msg : ja_msg;
    ui->toast_timer = 120;
}

static void enter_gameplay(PcfxStory *story, PcfxUiState *ui, uint32_t node_id) {
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = (node_id < story->node_count) ? node_id : 0;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    render_compute_pages(story, ui);
    render_sync_scene(story, ui);
    const PcfxStoryNode *n = story_node(story, ui->node_id);
    if (n) audio_play_story_bgm(n->bgm_id);
}

static void switch_locale(PcfxStory *story, PcfxUiState *ui) {
    int next_loc = (ui->locale == MNADV_LOCALE_JA) ? MNADV_LOCALE_ZH : MNADV_LOCALE_JA;
    if (story_load(story, next_loc) == 0) {
        ui->locale = next_loc;
        if (ui->mode == SCREEN_GAMEPLAY || ui->mode == SCREEN_PAUSE) {
            if (ui->node_id >= story->node_count) ui->node_id = 0;
            render_compute_pages(story, ui);
            render_sync_scene(story, ui);
            const PcfxStoryNode *n = story_node(story, ui->node_id);
            if (n) audio_play_story_bgm(n->bgm_id);
        }
    }
}

#include <eris/king.h>

static void dbg_bar(int band, uint16_t yuv) {
    eris_king_set_kram_write((uint32_t)(band * 16 * 256), 1);
    for (int i = 0; i < 16 * 256; i++) {
        eris_king_kram_write(yuv);
    }
}

int main(int argc, char *argv[]) {
    (void)argc;
    (void)argv;

    render_init_video();
    eris_pad_init(0);
    bram_init();

    if (cdio_init(PCFX_DATA_BASE_LBA) != 0) {
        dbg_bar(0, 0x507F);
        for (;;) {}
    }
    if (render_init_assets() != 0) {
        dbg_bar(1, 0x507F);
        for (;;) {}
    }

    audio_init();

    memset(&g_story, 0, sizeof(g_story));
    if (story_load(&g_story, MNADV_LOCALE_JA) != 0) {
        dbg_bar(2, 0x507F);
        for (;;) {}
    }

    memset(&g_ui, 0, sizeof(g_ui));
    g_ui.mode = SCREEN_TITLE;
    g_ui.locale = MNADV_LOCALE_JA;
    g_ui.has_save = bram_has_save();

    render_load_title();
    render_present(&g_story, &g_ui);
    audio_play_title_bgm();

    uint32_t prev_btn = eris_pad_read(0) & 0x0FFFu;
    PcfxScreenMode qr_return_mode = SCREEN_TITLE;

    for (;;) {
        wait_vblank_tick();
        audio_poll();
        uint32_t pressed = read_buttons_edge(&prev_btn);
        int dirty = 0;

        if (g_ui.toast_timer > 0) {
            g_ui.toast_timer--;
            if (g_ui.toast_timer == 0) {
                g_ui.toast_msg = NULL;
                dirty = 1;
            }
        }

        if (g_ui.mode == SCREEN_TITLE) {
            if (pressed & FX_PAD_UP) {
                g_ui.title_cursor = (g_ui.title_cursor + 3) % 4;
                audio_play_click();
                dirty = 1;
            } else if (pressed & FX_PAD_DOWN) {
                g_ui.title_cursor = (g_ui.title_cursor + 1) % 4;
                audio_play_click();
                dirty = 1;
            } else if (pressed & (FX_PAD_I | FX_PAD_RUN)) {
                if (g_ui.title_cursor == 0) {
                    audio_play_confirm();
                    enter_gameplay(&g_story, &g_ui, 0);
                    dirty = 1;
                } else if (g_ui.title_cursor == 1) {
                    uint32_t loc = 0, nid = 0;
                    if (bram_load(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if ((int)loc != g_ui.locale) {
                            story_load(&g_story, (int)loc);
                            g_ui.locale = (int)loc;
                        }
                        enter_gameplay(&g_story, &g_ui, nid);
                    } else {
                        audio_play_error();
                        show_toast(&g_ui, "セーブデータがありません", "未找到存档数据");
                    }
                    dirty = 1;
                } else if (g_ui.title_cursor == 2) {
                    audio_play_click();
                    switch_locale(&g_story, &g_ui);
                    dirty = 1;
                } else {
                    audio_play_confirm();
                    g_ui.toast_timer = 0;
                    g_ui.toast_msg = NULL;
                    qr_return_mode = SCREEN_TITLE;
                    g_ui.mode = SCREEN_STEAM_QR;
                    dirty = 1;
                }
            } else if (pressed & FX_PAD_IV) {
                audio_play_click();
                switch_locale(&g_story, &g_ui);
                dirty = 1;
            }
        } else if (g_ui.mode == SCREEN_GAMEPLAY) {
            const PcfxStoryNode *n = story_node(&g_story, g_ui.node_id);
            if (pressed & FX_PAD_RUN) {
                audio_play_click();
                g_ui.mode = SCREEN_PAUSE;
                g_ui.pause_cursor = 0;
                dirty = 1;
            } else if (pressed & FX_PAD_II) {
                g_ui.hide_ui = !g_ui.hide_ui;
                dirty = 1;
            } else if (pressed & FX_PAD_III) {
                if (bram_save((uint32_t)g_ui.locale, g_ui.node_id) == 0) {
                    g_ui.has_save = 1;
                    audio_play_confirm();
                    show_toast(&g_ui, "セーブしました (BRAM)", "已保存至备份记忆体");
                } else {
                    audio_play_error();
                    show_toast(&g_ui, "BRAM エラー", "备份记忆体读写失败");
                }
                dirty = 1;
            } else if (pressed & FX_PAD_IV) {
                audio_play_click();
                switch_locale(&g_story, &g_ui);
                dirty = 1;
            } else if (n && !g_ui.hide_ui) {
                int on_last_page = (g_ui.page_idx + 1 >= g_ui.page_count);
                if (!on_last_page) {
                    if (pressed & FX_PAD_I) {
                        g_ui.page_idx++;
                        audio_play_click();
                        dirty = 1;
                    }
                } else if (n->choice_count > 0) {
                    int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                    if (pressed & FX_PAD_UP) {
                        g_ui.choice_cursor = (g_ui.choice_cursor + cnt - 1) % cnt;
                        audio_play_click();
                        dirty = 1;
                    } else if (pressed & FX_PAD_DOWN) {
                        g_ui.choice_cursor = (g_ui.choice_cursor + 1) % cnt;
                        audio_play_click();
                        dirty = 1;
                    } else if (pressed & FX_PAD_I) {
                        uint16_t next_id = n->edges[g_ui.choice_cursor];
                        audio_play_confirm();
                        if (next_id < g_story.node_count) {
                            enter_gameplay(&g_story, &g_ui, next_id);
                        }
                        dirty = 1;
                    }
                } else if (pressed & FX_PAD_I) {
                    if (story_is_terminal(n) || n->edges[0] >= g_story.node_count) {
                        audio_play_confirm();
                        render_load_title();
                        audio_play_title_bgm();
                        qr_return_mode = SCREEN_TITLE;
                        g_ui.mode = SCREEN_STEAM_QR;
                    } else {
                        enter_gameplay(&g_story, &g_ui, n->edges[0]);
                    }
                    dirty = 1;
                }
            } else if (g_ui.hide_ui && (pressed & FX_PAD_I)) {
                g_ui.hide_ui = 0;
                dirty = 1;
            }
        } else if (g_ui.mode == SCREEN_PAUSE) {
            if (pressed & (FX_PAD_II | FX_PAD_RUN)) {
                audio_play_click();
                g_ui.mode = SCREEN_GAMEPLAY;
                dirty = 1;
            } else if (pressed & FX_PAD_UP) {
                g_ui.pause_cursor = (g_ui.pause_cursor + 5) % 6;
                audio_play_click();
                dirty = 1;
            } else if (pressed & FX_PAD_DOWN) {
                g_ui.pause_cursor = (g_ui.pause_cursor + 1) % 6;
                audio_play_click();
                dirty = 1;
            } else if (pressed & FX_PAD_I) {
                if (g_ui.pause_cursor == 0) {
                    audio_play_click();
                    g_ui.mode = SCREEN_GAMEPLAY;
                } else if (g_ui.pause_cursor == 1) {
                    if (bram_save((uint32_t)g_ui.locale, g_ui.node_id) == 0) {
                        g_ui.has_save = 1;
                        audio_play_confirm();
                        show_toast(&g_ui, "セーブしました (BRAM)", "已保存至备份记忆体");
                    } else {
                        audio_play_error();
                        show_toast(&g_ui, "BRAM エラー", "备份记忆体读写失败");
                    }
                    g_ui.mode = SCREEN_GAMEPLAY;
                } else if (g_ui.pause_cursor == 2) {
                    uint32_t loc = 0, nid = 0;
                    if (bram_load(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if ((int)loc != g_ui.locale) {
                            story_load(&g_story, (int)loc);
                            g_ui.locale = (int)loc;
                        }
                        enter_gameplay(&g_story, &g_ui, nid);
                        show_toast(&g_ui, "ロードしました (BRAM)", "已从备份记忆体读取存档");
                    } else {
                        audio_play_error();
                        show_toast(&g_ui, "セーブデータがありません", "未找到存档数据");
                    }
                } else if (g_ui.pause_cursor == 3) {
                    audio_play_click();
                    switch_locale(&g_story, &g_ui);
                } else if (g_ui.pause_cursor == 4) {
                    audio_play_confirm();
                    g_ui.toast_timer = 0;
                    g_ui.toast_msg = NULL;
                    qr_return_mode = SCREEN_PAUSE;
                    g_ui.mode = SCREEN_STEAM_QR;
                } else {
                    audio_play_confirm();
                    g_ui.mode = SCREEN_TITLE;
                    g_ui.title_cursor = 0;
                    g_ui.has_save = bram_has_save();
                    render_load_title();
                    audio_play_title_bgm();
                }
                dirty = 1;
            }
        } else if (g_ui.mode == SCREEN_STEAM_QR) {
            if (pressed & FX_PAD_IV) {
                audio_play_click();
                switch_locale(&g_story, &g_ui);
                dirty = 1;
            } else if (pressed & (FX_PAD_I | FX_PAD_II | FX_PAD_RUN)) {
                audio_play_click();
                if (qr_return_mode == SCREEN_TITLE) {
                    g_ui.mode = SCREEN_TITLE;
                    g_ui.title_cursor = 0;
                    g_ui.has_save = bram_has_save();
                } else {
                    g_ui.mode = qr_return_mode;
                }
                dirty = 1;
            }
        }

        if (dirty) {
            render_present(&g_story, &g_ui);
        }
        g_ui.frame_counter++;
    }

    return 0;
}
