#include "audio.h"
#include "render.h"
#include "save.h"
#include "story.h"

#include <conio.h>
#include <pc.h>

static void show_toast(DosUiState *ui, const char *ja, const char *zh) {
    ui->toast_msg = (ui->locale == MNADV_LOCALE_ZH) ? zh : ja;
    ui->toast_timer = 100;
}

static void enter_gameplay(DosStory *story, DosUiState *ui, uint32_t node_id) {
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = (node_id < story->node_count) ? node_id : 0;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    ui->text_page = 0;
    ui->text_pages_total = render_count_text_pages(story, ui->node_id);
    render_sync_scene(story, ui);
    const DosStoryNode *n = story_node(story, ui->node_id);
    if (n) audio_play_story_bgm(n->bgm_id);
}

static void switch_locale(DosStory *story, DosUiState *ui, DosScreenMode qr_ret) {
    int next = (ui->locale == MNADV_LOCALE_JA) ? MNADV_LOCALE_ZH : MNADV_LOCALE_JA;
    if (story_load(story, next) == 0) {
        ui->locale = next;
        if (ui->mode == SCREEN_GAMEPLAY || ui->mode == SCREEN_PAUSE || (ui->mode == SCREEN_QR && qr_ret != SCREEN_TITLE)) {
            if (ui->node_id >= story->node_count) ui->node_id = 0;
            ui->text_page = 0;
            ui->text_pages_total = render_count_text_pages(story, ui->node_id);
            render_sync_scene(story, ui);
            const DosStoryNode *n = story_node(story, ui->node_id);
            if (n) audio_play_story_bgm(n->bgm_id);
        }
    }
}

int main(void) {
    DosStory story = { 0 };
    if (story_load(&story, MNADV_LOCALE_JA) != 0) return 1;
    if (render_init() != 0) { story_free(&story); return 1; }
    audio_init();

    DosUiState ui = {
        .mode = SCREEN_TITLE,
        .locale = MNADV_LOCALE_JA,
        .title_cursor = 0,
        .pause_cursor = 0,
        .choice_cursor = 0,
        .hide_ui = 0,
        .node_id = 0,
        .text_page = 0,
        .text_pages_total = 1,
        .toast_msg = NULL,
        .toast_timer = 0,
    };
    render_load_title();
    audio_play_title_bgm();

    DosScreenMode qr_ret = SCREEN_TITLE;
    int running = 1;

    while (running) {
        int p_up = 0, p_down = 0, p_ok = 0, p_esc = 0, p_hide = 0, p_save = 0, p_lang = 0, p_quit = 0;
        while (kbhit()) {
            int ch = getch();
            if (ch == 0 || ch == 0xE0) {
                int sc = getch();
                if (sc == 0x48) p_up = 1;
                else if (sc == 0x50) p_down = 1;
            } else if (ch == '\r' || ch == ' ') p_ok = 1;
            else if (ch == 27) p_esc = 1;
            else if (ch == 'h' || ch == 'H') p_hide = 1;
            else if (ch == 's' || ch == 'S') p_save = 1;
            else if (ch == 'l' || ch == 'L') p_lang = 1;
            else if (ch == 'q' || ch == 'Q') p_quit = 1;
            else if (ch == 'w' || ch == 'W') p_up = 1;
        }

        if (ui.toast_timer > 0) { ui.toast_timer--; if (ui.toast_timer == 0) ui.toast_msg = NULL; }

        if (ui.mode == SCREEN_TITLE) {
            if (p_quit || p_esc) running = 0;
            else if (p_up) { ui.title_cursor = (ui.title_cursor + 3) % 4; audio_play_click(); }
            else if (p_down) { ui.title_cursor = (ui.title_cursor + 1) % 4; audio_play_click(); }
            else if (p_lang) { audio_play_click(); switch_locale(&story, &ui, qr_ret); }
            else if (p_ok) {
                if (ui.title_cursor == 0) { audio_play_confirm(); enter_gameplay(&story, &ui, 0); }
                else if (ui.title_cursor == 1) {
                    int loc = 0; uint32_t nid = 0;
                    if (save_read(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if (loc != ui.locale) { story_load(&story, loc); ui.locale = loc; }
                        enter_gameplay(&story, &ui, nid);
                    } else show_toast(&ui, "セーブなし", "无存档");
                } else if (ui.title_cursor == 2) { audio_play_click(); switch_locale(&story, &ui, qr_ret); }
                else { audio_play_confirm(); qr_ret = SCREEN_TITLE; ui.mode = SCREEN_QR; }
            }
        } else if (ui.mode == SCREEN_GAMEPLAY) {
            const DosStoryNode *n = story_node(&story, ui.node_id);
            if (p_esc) { audio_play_click(); ui.mode = SCREEN_PAUSE; ui.pause_cursor = 0; }
            else if (p_hide) ui.hide_ui = !ui.hide_ui;
            else if (p_save) { if (save_write(ui.locale, ui.node_id) == 0) { audio_play_confirm(); show_toast(&ui, "セーブしました", "已存档"); } }
            else if (p_lang) { audio_play_click(); switch_locale(&story, &ui, qr_ret); }
            else if (ui.hide_ui && p_ok) ui.hide_ui = 0;
            else if (n && !ui.hide_ui) {
                if (n->choice_count > 0 && ui.text_page + 1u >= ui.text_pages_total) {
                    int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                    if (p_up) { ui.choice_cursor = (ui.choice_cursor + cnt - 1) % cnt; audio_play_click(); }
                    else if (p_down) { ui.choice_cursor = (ui.choice_cursor + 1) % cnt; audio_play_click(); }
                    else if (p_ok) {
                        uint16_t next_id = n->edges[ui.choice_cursor];
                        audio_play_confirm();
                        if (next_id < story.node_count) enter_gameplay(&story, &ui, next_id);
                    }
                } else if (p_ok) {
                    if (ui.text_page + 1u < ui.text_pages_total) ui.text_page++;
                    else if ((n->flags & 1u) || n->edges[0] >= story.node_count) {
                        audio_play_confirm();
                        render_load_title();
                        audio_play_title_bgm();
                        qr_ret = SCREEN_TITLE;
                        ui.mode = SCREEN_QR;
                    } else enter_gameplay(&story, &ui, n->edges[0]);
                }
            }
        } else if (ui.mode == SCREEN_PAUSE) {
            if (p_esc) ui.mode = SCREEN_GAMEPLAY;
            else if (p_up) { ui.pause_cursor = (ui.pause_cursor + 5) % 6; audio_play_click(); }
            else if (p_down) { ui.pause_cursor = (ui.pause_cursor + 1) % 6; audio_play_click(); }
            else if (p_ok) {
                if (ui.pause_cursor == 0) ui.mode = SCREEN_GAMEPLAY;
                else if (ui.pause_cursor == 1) { if (save_write(ui.locale, ui.node_id) == 0) show_toast(&ui, "セーブしました", "已存档"); ui.mode = SCREEN_GAMEPLAY; }
                else if (ui.pause_cursor == 2) {
                    int loc = 0; uint32_t nid = 0;
                    if (save_read(&loc, &nid) == 0) {
                        if (loc != ui.locale) { story_load(&story, loc); ui.locale = loc; }
                        enter_gameplay(&story, &ui, nid);
                        show_toast(&ui, "ロードしました", "已读档");
                    } else show_toast(&ui, "セーブなし", "无存档");
                } else if (ui.pause_cursor == 3) switch_locale(&story, &ui, qr_ret);
                else if (ui.pause_cursor == 4) { qr_ret = SCREEN_PAUSE; ui.mode = SCREEN_QR; }
                else { ui.mode = SCREEN_TITLE; ui.title_cursor = 0; render_load_title(); audio_play_title_bgm(); }
            }
        } else if (ui.mode == SCREEN_QR) {
            if (p_lang) switch_locale(&story, &ui, qr_ret);
            else if (p_ok || p_esc) ui.mode = qr_ret;
        }

        audio_update();
        render_frame(&story, &ui);
    }

    audio_shutdown();
    render_shutdown();
    story_free(&story);
    return 0;
}
