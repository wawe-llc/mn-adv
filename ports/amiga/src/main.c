#include "render.h"
#include "save.h"
#include "story.h"

#include <proto/exec.h>

static void show_toast(AmigaUiState *ui, const char *ja, const char *zh) {
    ui->toast_msg = (ui->locale == MNADV_LOCALE_ZH) ? zh : ja;
    ui->toast_timer = 90;
}

static void enter_gameplay(AmigaStory *story, AmigaUiState *ui, uint32_t node_id) {
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = (node_id < story->node_count) ? node_id : 0;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    ui->text_page = 0;
    ui->text_pages_total = render_count_text_pages(story, ui->node_id);
    render_sync_scene(story, ui);
}

static void switch_locale(AmigaStory *story, AmigaUiState *ui, AmigaScreenMode qr_ret) {
    int next = (ui->locale == MNADV_LOCALE_JA) ? MNADV_LOCALE_ZH : MNADV_LOCALE_JA;
    if (story_load(story, next) == 0) {
        ui->locale = next;
        if (ui->mode == SCREEN_GAMEPLAY || ui->mode == SCREEN_PAUSE || (ui->mode == SCREEN_QR && qr_ret != SCREEN_TITLE)) {
            if (ui->node_id >= story->node_count) ui->node_id = 0;
            ui->text_page = 0;
            ui->text_pages_total = render_count_text_pages(story, ui->node_id);
            render_sync_scene(story, ui);
        }
    }
}

int main(void) {
    AmigaStory story = { 0 };
    if (story_load(&story, MNADV_LOCALE_JA) != 0) return 1;
    if (render_init() != 0) { render_shutdown(); story_free(&story); return 1; }

    AmigaUiState ui = {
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

    AmigaScreenMode qr_ret = SCREEN_TITLE;
    int running = 1;
    struct Window *win = render_window();

    while (running) {
        int p_up = 0, p_down = 0, p_ok = 0, p_esc = 0, p_hide = 0, p_save = 0, p_lang = 0, p_quit = 0;
        struct IntuiMessage *msg;
        while ((msg = (struct IntuiMessage *)GetMsg(win->UserPort)) != NULL) {
            if (msg->Class == IDCMP_RAWKEY && !(msg->Code & 0x80)) {
                UWORD code = msg->Code;
                if (code == 0x4C) p_up = 1;
                else if (code == 0x4D) p_down = 1;
                else if (code == 0x44 || code == 0x40) p_ok = 1;
                else if (code == 0x45) p_esc = 1;
                else if (code == 0x25) p_hide = 1; /* H */
                else if (code == 0x21) p_save = 1; /* S */
                else if (code == 0x28) p_lang = 1; /* L */
                else if (code == 0x10) p_quit = 1; /* Q */
            }
            ReplyMsg((struct Message *)msg);
        }

        if (ui.toast_timer > 0) { ui.toast_timer--; if (ui.toast_timer == 0) ui.toast_msg = NULL; }

        if (ui.mode == SCREEN_TITLE) {
            if (p_quit || p_esc) running = 0;
            else if (p_up) ui.title_cursor = (ui.title_cursor + 3) % 4;
            else if (p_down) ui.title_cursor = (ui.title_cursor + 1) % 4;
            else if (p_lang) switch_locale(&story, &ui, qr_ret);
            else if (p_ok) {
                if (ui.title_cursor == 0) enter_gameplay(&story, &ui, 0);
                else if (ui.title_cursor == 1) {
                    int loc = 0; uint32_t nid = 0;
                    if (save_read(&loc, &nid) == 0) {
                        if (loc != ui.locale) { story_load(&story, loc); ui.locale = loc; }
                        enter_gameplay(&story, &ui, nid);
                    } else show_toast(&ui, "セーブなし", "无存档");
                } else if (ui.title_cursor == 2) switch_locale(&story, &ui, qr_ret);
                else { qr_ret = SCREEN_TITLE; ui.mode = SCREEN_QR; }
            }
        } else if (ui.mode == SCREEN_GAMEPLAY) {
            const AmigaStoryNode *n = story_node(&story, ui.node_id);
            if (p_esc) { ui.mode = SCREEN_PAUSE; ui.pause_cursor = 0; }
            else if (p_hide) ui.hide_ui = !ui.hide_ui;
            else if (p_save) { if (save_write(ui.locale, ui.node_id) == 0) show_toast(&ui, "セーブしました", "已存档"); }
            else if (p_lang) switch_locale(&story, &ui, qr_ret);
            else if (ui.hide_ui && p_ok) ui.hide_ui = 0;
            else if (n && !ui.hide_ui) {
                if (n->choice_count > 0 && ui.text_page + 1u >= ui.text_pages_total) {
                    int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                    if (p_up) ui.choice_cursor = (ui.choice_cursor + cnt - 1) % cnt;
                    else if (p_down) ui.choice_cursor = (ui.choice_cursor + 1) % cnt;
                    else if (p_ok) {
                        uint16_t next_id = n->edges[ui.choice_cursor];
                        if (next_id < story.node_count) enter_gameplay(&story, &ui, next_id);
                    }
                } else if (p_ok) {
                    if (ui.text_page + 1u < ui.text_pages_total) ui.text_page++;
                    else if ((n->flags & 1u) || n->edges[0] >= story.node_count) {
                        render_load_title();
                        qr_ret = SCREEN_TITLE;
                        ui.mode = SCREEN_QR;
                    } else enter_gameplay(&story, &ui, n->edges[0]);
                }
            }
        } else if (ui.mode == SCREEN_PAUSE) {
            if (p_esc) ui.mode = SCREEN_GAMEPLAY;
            else if (p_up) ui.pause_cursor = (ui.pause_cursor + 5) % 6;
            else if (p_down) ui.pause_cursor = (ui.pause_cursor + 1) % 6;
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
                else { ui.mode = SCREEN_TITLE; ui.title_cursor = 0; render_load_title(); }
            }
        } else if (ui.mode == SCREEN_QR) {
            if (p_lang) switch_locale(&story, &ui, qr_ret);
            else if (p_ok || p_esc) ui.mode = qr_ret;
        }

        render_frame(&story, &ui);
    }

    render_shutdown();
    story_free(&story);
    return 0;
}
