#include "audio.h"
#include "render.h"
#include "save.h"
#include "story.h"
#include <conio.h>

static void show_toast(MsxUiState *ui, const char *msg) {
    ui->toast_msg = msg;
    ui->toast_timer = 50;
    ui->dirty = 1;
}

static void enter_gameplay(MsxUiState *ui, MsxNode *node, unsigned int node_id) {
    if (node_id >= story_meta()->node_count) node_id = 0;
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = node_id;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    ui->page_idx = 0;
    ui->page_count = 1;
    ui->dirty = 1;
    story_get_node(node_id, node);
    audio_play_story_bgm(node->bgm_id);
}

int main(void) {
    MsxUiState ui;
    MsxNode node;
    unsigned char info_ret = SCREEN_TITLE;
    unsigned char cnt;
    unsigned int next_id, saved_nid;
    int running = 1;
    int delay;

    if (story_open() != 0) return 1;
    render_init();
    audio_init();

    ui.mode = SCREEN_TITLE;
    ui.title_cursor = 0;
    ui.pause_cursor = 0;
    ui.choice_cursor = 0;
    ui.hide_ui = 0;
    ui.dirty = 1;
    ui.node_id = 0;
    ui.page_idx = 0;
    ui.page_count = 1;
    ui.toast_timer = 0;
    ui.toast_msg = 0;
    story_get_node(0, &node);
    audio_play_title_bgm();

    while (running) {
        int ch = getk();
        int p_up = (ch == 30 || ch == 'w' || ch == 'W');
        int p_down = (ch == 31 || ch == 'd' || ch == 'D');
        int p_ok = (ch == 13 || ch == ' ');
        int p_esc = (ch == 27 || ch == 'm' || ch == 'M');
        int p_hide = (ch == 'h' || ch == 'H');
        int p_save = (ch == 's' || ch == 'S');
        int p_quit = (ch == 'q' || ch == 'Q');

        if (ui.toast_timer > 0) {
            ui.toast_timer--;
            if (ui.toast_timer == 0) { ui.toast_msg = 0; ui.dirty = 1; }
        }

        if (ui.mode == SCREEN_TITLE) {
            if (p_quit || p_esc) running = 0;
            else if (p_up) { ui.title_cursor = (unsigned char)((ui.title_cursor + 2) % 3); audio_play_click(); ui.dirty = 1; }
            else if (p_down) { ui.title_cursor = (unsigned char)((ui.title_cursor + 1) % 3); audio_play_click(); ui.dirty = 1; }
            else if (p_ok) {
                audio_play_confirm();
                if (ui.title_cursor == 0) enter_gameplay(&ui, &node, 0);
                else if (ui.title_cursor == 1) {
                    if (save_read(&saved_nid) == 0) enter_gameplay(&ui, &node, saved_nid);
                    else show_toast(&ui, "NO SAVE");
                } else { info_ret = SCREEN_TITLE; ui.mode = SCREEN_QR; ui.dirty = 1; }
            }
        } else if (ui.mode == SCREEN_GAMEPLAY) {
            if (p_esc) { audio_play_click(); ui.mode = SCREEN_PAUSE; ui.pause_cursor = 0; ui.dirty = 1; }
            else if (p_hide) { ui.hide_ui = (unsigned char)!ui.hide_ui; ui.dirty = 1; }
            else if (p_save) { save_write(ui.node_id); audio_play_confirm(); show_toast(&ui, "SAVED"); }
            else if (ui.hide_ui && p_ok) { ui.hide_ui = 0; ui.dirty = 1; }
            else if (!ui.hide_ui) {
                if (node.choice_count > 0 && ui.page_idx + 1u >= ui.page_count) {
                    cnt = node.choice_count > 4 ? 4 : node.choice_count;
                    if (p_up) { ui.choice_cursor = (unsigned char)((ui.choice_cursor + cnt - 1) % cnt); audio_play_click(); ui.dirty = 1; }
                    else if (p_down) { ui.choice_cursor = (unsigned char)((ui.choice_cursor + 1) % cnt); audio_play_click(); ui.dirty = 1; }
                    else if (p_ok) {
                        next_id = node.edges[ui.choice_cursor];
                        audio_play_confirm();
                        if (next_id < story_meta()->node_count) enter_gameplay(&ui, &node, next_id);
                    }
                } else if (p_ok) {
                    if (ui.page_idx + 1u < ui.page_count) { ui.page_idx++; ui.dirty = 1; }
                    else if ((node.flags & 1u) || node.edges[0] >= story_meta()->node_count) {
                        audio_play_confirm(); audio_play_title_bgm(); info_ret = SCREEN_TITLE; ui.mode = SCREEN_QR; ui.dirty = 1;
                    } else enter_gameplay(&ui, &node, node.edges[0]);
                }
            }
        } else if (ui.mode == SCREEN_PAUSE) {
            if (p_esc) { ui.mode = SCREEN_GAMEPLAY; ui.dirty = 1; }
            else if (p_up) { ui.pause_cursor = (unsigned char)((ui.pause_cursor + 4) % 5); audio_play_click(); ui.dirty = 1; }
            else if (p_down) { ui.pause_cursor = (unsigned char)((ui.pause_cursor + 1) % 5); audio_play_click(); ui.dirty = 1; }
            else if (p_ok) {
                audio_play_confirm();
                if (ui.pause_cursor == 0) { ui.mode = SCREEN_GAMEPLAY; ui.dirty = 1; }
                else if (ui.pause_cursor == 1) { save_write(ui.node_id); ui.mode = SCREEN_GAMEPLAY; show_toast(&ui, "SAVED"); }
                else if (ui.pause_cursor == 2) {
                    if (save_read(&saved_nid) == 0) { enter_gameplay(&ui, &node, saved_nid); show_toast(&ui, "LOADED"); }
                    else show_toast(&ui, "NO SAVE");
                } else if (ui.pause_cursor == 3) { info_ret = SCREEN_PAUSE; ui.mode = SCREEN_QR; ui.dirty = 1; }
                else { ui.mode = SCREEN_TITLE; ui.title_cursor = 0; audio_play_title_bgm(); ui.dirty = 1; }
            }
        } else if (ui.mode == SCREEN_QR) {
            if (p_ok || p_esc) { ui.mode = info_ret; ui.dirty = 1; }
        }

        render_draw(&ui, &node);
        audio_update();
        for (delay = 0; delay < 1500; delay++) {}
    }

    story_close();
    return 0;
}
