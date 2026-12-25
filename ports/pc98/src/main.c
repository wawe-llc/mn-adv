#include "audio.h"
#include "render.h"
#include "save.h"
#include "story.h"

#include <conio.h>
#include <i86.h>
#include <string.h>

static void show_toast(Pc98UiState *ui, const char *ja, const char *zh) {
    ui->toast_msg = (ui->locale == MNADV_LOCALE_ZH) ? zh : ja;
    ui->toast_timer = 90;
}

static void enter_gameplay(Pc98Story *story, Pc98UiState *ui, Pc98StoryNode *node, u32 node_id) {
    if (node_id >= story->node_count) node_id = 0;
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = node_id;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    ui->text_page = 0;
    ui->text_pages_total = 1;
    story_read_node(story, node_id, node);
    audio_play_story_bgm(node->bgm_id);
}

static void switch_locale(Pc98Story *story, Pc98UiState *ui, Pc98StoryNode *node, int qr_ret) {
    int next = (ui->locale == MNADV_LOCALE_JA) ? MNADV_LOCALE_ZH : MNADV_LOCALE_JA;
    if (story_load(story, next) == 0) {
        ui->locale = next;
        if (ui->mode == SCREEN_GAMEPLAY || ui->mode == SCREEN_PAUSE || (ui->mode == SCREEN_QR && qr_ret != SCREEN_TITLE)) {
            if (ui->node_id >= story->node_count) ui->node_id = 0;
            ui->text_page = 0;
            story_read_node(story, ui->node_id, node);
            audio_play_story_bgm(node->bgm_id);
        }
    }
}

int main(void) {
    Pc98Story story;
    Pc98StoryNode node;
    Pc98UiState ui;
    union REGS r;
    int qr_ret = SCREEN_TITLE;
    int running = 1;
    int dirty = 1;

    memset(&story, 0, sizeof(story));
    memset(&node, 0, sizeof(node));
    memset(&ui, 0, sizeof(ui));
    if (story_load(&story, MNADV_LOCALE_JA) != 0) return 1;
    if (render_init() != 0) { story_close(&story); return 1; }
    audio_init();

    ui.mode = SCREEN_TITLE;
    ui.locale = MNADV_LOCALE_JA;
    ui.text_pages_total = 1;
    story_read_node(&story, 0, &node);
    render_load_title();
    audio_play_title_bgm();

    while (running) {
        int p_up = 0, p_down = 0, p_ok = 0, p_esc = 0, p_hide = 0, p_save = 0, p_lang = 0, p_quit = 0;
        memset(&r, 0, sizeof(r));
        r.h.ah = 0x01;
        int86(0x18, &r, &r);
        if (r.h.bh != 0) {
            r.h.ah = 0x00;
            int86(0x18, &r, &r);
            if (r.h.ah == 0x3A) p_up = 1;
            else if (r.h.ah == 0x3D) p_down = 1;
            else if (r.h.ah == 0x1C || r.h.ah == 0x34 || r.h.al == '\r' || r.h.al == ' ') p_ok = 1;
            else if (r.h.ah == 0x00 || r.h.al == 27) p_esc = 1;
            else if (r.h.al == 'h' || r.h.al == 'H') p_hide = 1;
            else if (r.h.al == 's' || r.h.al == 'S') p_save = 1;
            else if (r.h.al == 'l' || r.h.al == 'L') p_lang = 1;
            else if (r.h.al == 'q' || r.h.al == 'Q') p_quit = 1;
        }

        if (ui.toast_timer > 0) {
            ui.toast_timer--;
            if (ui.toast_timer == 0) { ui.toast_msg = NULL; dirty = 1; }
        }

        if (ui.mode == SCREEN_TITLE) {
            if (p_quit || p_esc) running = 0;
            else if (p_up) { ui.title_cursor = (ui.title_cursor + 3) % 4; audio_play_click(); dirty = 1; }
            else if (p_down) { ui.title_cursor = (ui.title_cursor + 1) % 4; audio_play_click(); dirty = 1; }
            else if (p_lang) { audio_play_click(); switch_locale(&story, &ui, &node, qr_ret); dirty = 1; }
            else if (p_ok) {
                if (ui.title_cursor == 0) { audio_play_confirm(); enter_gameplay(&story, &ui, &node, 0); dirty = 1; }
                else if (ui.title_cursor == 1) {
                    int loc = 0; u32 nid = 0;
                    if (save_read(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if (loc != ui.locale) { story_load(&story, loc); ui.locale = loc; }
                        enter_gameplay(&story, &ui, &node, nid);
                    } else show_toast(&ui, "セーブなし", "无存档");
                    dirty = 1;
                } else if (ui.title_cursor == 2) { audio_play_click(); switch_locale(&story, &ui, &node, qr_ret); dirty = 1; }
                else { audio_play_confirm(); qr_ret = SCREEN_TITLE; ui.mode = SCREEN_QR; dirty = 1; }
            }
        } else if (ui.mode == SCREEN_GAMEPLAY) {
            if (p_esc) { audio_play_click(); ui.mode = SCREEN_PAUSE; ui.pause_cursor = 0; dirty = 1; }
            else if (p_hide) { ui.hide_ui = !ui.hide_ui; dirty = 1; }
            else if (p_save) { if (save_write(ui.locale, ui.node_id) == 0) { audio_play_confirm(); show_toast(&ui, "セーブしました", "已存档"); dirty = 1; } }
            else if (p_lang) { audio_play_click(); switch_locale(&story, &ui, &node, qr_ret); dirty = 1; }
            else if (ui.hide_ui && p_ok) { ui.hide_ui = 0; dirty = 1; }
            else if (!ui.hide_ui) {
                if (node.choice_count > 0 && ui.text_page + 1UL >= ui.text_pages_total) {
                    int cnt = node.choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : node.choice_count;
                    if (p_up) { ui.choice_cursor = (ui.choice_cursor + cnt - 1) % cnt; audio_play_click(); dirty = 1; }
                    else if (p_down) { ui.choice_cursor = (ui.choice_cursor + 1) % cnt; audio_play_click(); dirty = 1; }
                    else if (p_ok) {
                        u16 next_id = node.edges[ui.choice_cursor];
                        audio_play_confirm();
                        if (next_id < story.node_count) enter_gameplay(&story, &ui, &node, next_id);
                        dirty = 1;
                    }
                } else if (p_ok) {
                    if (ui.text_page + 1UL < ui.text_pages_total) { ui.text_page++; dirty = 1; }
                    else if ((node.flags & 1u) || node.edges[0] >= story.node_count) {
                        audio_play_confirm(); audio_play_title_bgm(); qr_ret = SCREEN_TITLE; ui.mode = SCREEN_QR; dirty = 1;
                    } else { enter_gameplay(&story, &ui, &node, node.edges[0]); dirty = 1; }
                }
            }
        } else if (ui.mode == SCREEN_PAUSE) {
            if (p_esc) { ui.mode = SCREEN_GAMEPLAY; dirty = 1; }
            else if (p_up) { ui.pause_cursor = (ui.pause_cursor + 5) % 6; audio_play_click(); dirty = 1; }
            else if (p_down) { ui.pause_cursor = (ui.pause_cursor + 1) % 6; audio_play_click(); dirty = 1; }
            else if (p_ok) {
                if (ui.pause_cursor == 0) { ui.mode = SCREEN_GAMEPLAY; dirty = 1; }
                else if (ui.pause_cursor == 1) { if (save_write(ui.locale, ui.node_id) == 0) show_toast(&ui, "セーブしました", "已存档"); ui.mode = SCREEN_GAMEPLAY; dirty = 1; }
                else if (ui.pause_cursor == 2) {
                    int loc = 0; u32 nid = 0;
                    if (save_read(&loc, &nid) == 0) {
                        if (loc != ui.locale) { story_load(&story, loc); ui.locale = loc; }
                        enter_gameplay(&story, &ui, &node, nid);
                        show_toast(&ui, "ロードしました", "已读档");
                    } else show_toast(&ui, "セーブなし", "无存档");
                    dirty = 1;
                } else if (ui.pause_cursor == 3) { switch_locale(&story, &ui, &node, qr_ret); dirty = 1; }
                else if (ui.pause_cursor == 4) { qr_ret = SCREEN_PAUSE; ui.mode = SCREEN_QR; dirty = 1; }
                else { ui.mode = SCREEN_TITLE; ui.title_cursor = 0; render_load_title(); audio_play_title_bgm(); dirty = 1; }
            }
        } else if (ui.mode == SCREEN_QR) {
            if (p_lang) { switch_locale(&story, &ui, &node, qr_ret); dirty = 1; }
            else if (p_ok || p_esc) { ui.mode = qr_ret; dirty = 1; }
        }

        if (dirty) { render_draw(&story, &ui, &node); dirty = 0; }
        audio_update();
        while ((inp(0x60) & 0x20) == 0) {}
        while ((inp(0x60) & 0x20) != 0) {}
    }

    audio_shutdown();
    render_shutdown();
    story_close(&story);
    return 0;
}
