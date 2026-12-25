#include <conio.h>
#include "audio.h"
#include "render.h"
#include "save.h"
#include "story.h"

static void show_toast(A2UiState *ui, const char *msg) {
    ui->toast_msg = msg;
    ui->toast_timer = 50;
    ui->dirty = 1;
}

static void enter_gameplay(A2UiState *ui, A2Node *node, unsigned int node_id) {
    if (node_id >= story_meta()->node_count) node_id = 0;
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = node_id;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    ui->page_idx = 0;
    ui->page_count = 1;
    ui->dirty = 1;
    story_get_node(node_id, node);
}

int main(void) {
    static A2UiState ui;
    static A2Node node;
    unsigned char info_ret = SCREEN_TITLE;
    unsigned char cnt;
    unsigned int next_id, saved_nid;
    unsigned char ch;
    unsigned int delay;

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

    for (;;) {
        if (ui.toast_timer > 0) {
            ui.toast_timer--;
            if (ui.toast_timer == 0) { ui.toast_msg = 0; ui.dirty = 1; }
        }

        if (kbhit()) {
            ch = (unsigned char)cgetc();
            if (ui.mode == SCREEN_TITLE) {
                if (ch == 0x0B || ch == 'w' || ch == 'W') {
                    ui.title_cursor = (unsigned char)((ui.title_cursor + 2) % 3);
                    audio_play_click(); ui.dirty = 1;
                } else if (ch == 0x0A || ch == 's' || ch == 'S') {
                    ui.title_cursor = (unsigned char)((ui.title_cursor + 1) % 3);
                    audio_play_click(); ui.dirty = 1;
                } else if (ch == 'q' || ch == 'Q') {
                    info_ret = SCREEN_TITLE; ui.mode = SCREEN_QR; ui.dirty = 1;
                } else if (ch == '\r' || ch == '\n' || ch == ' ') {
                    audio_play_confirm();
                    if (ui.title_cursor == 0) enter_gameplay(&ui, &node, 0);
                    else if (ui.title_cursor == 1) {
                        if (save_read(&saved_nid) == 0) enter_gameplay(&ui, &node, saved_nid);
                        else show_toast(&ui, "NO SAVE");
                    } else { info_ret = SCREEN_TITLE; ui.mode = SCREEN_QR; ui.dirty = 1; }
                }
            } else if (ui.mode == SCREEN_GAMEPLAY) {
                if (ch == 0x1B || ch == 'm' || ch == 'M') {
                    audio_play_click(); ui.mode = SCREEN_PAUSE; ui.pause_cursor = 0; ui.dirty = 1;
                } else if (ch == 'h' || ch == 'H') {
                    ui.hide_ui = (unsigned char)!ui.hide_ui; ui.dirty = 1;
                } else if (ch == 's' || ch == 'S') {
                    save_write(ui.node_id); audio_play_confirm(); show_toast(&ui, "SAVED");
                } else if (ui.hide_ui && (ch == '\r' || ch == '\n' || ch == ' ')) {
                    ui.hide_ui = 0; ui.dirty = 1;
                } else if (!ui.hide_ui) {
                    if (node.choice_count > 0 && ui.page_idx + 1u >= ui.page_count) {
                        cnt = node.choice_count > 4 ? 4 : node.choice_count;
                        if (ch == 0x0B || ch == 'w' || ch == 'W') {
                            ui.choice_cursor = (unsigned char)((ui.choice_cursor + cnt - 1) % cnt);
                            audio_play_click(); ui.dirty = 1;
                        } else if (ch == 0x0A || ch == 's' || ch == 'S') {
                            ui.choice_cursor = (unsigned char)((ui.choice_cursor + 1) % cnt);
                            audio_play_click(); ui.dirty = 1;
                        } else if (ch == '\r' || ch == '\n' || ch == ' ') {
                            next_id = node.edges[ui.choice_cursor];
                            audio_play_confirm();
                            if (next_id < story_meta()->node_count) enter_gameplay(&ui, &node, next_id);
                        }
                    } else if (ch == '\r' || ch == '\n' || ch == ' ') {
                        if (ui.page_idx + 1u < ui.page_count) { ui.page_idx++; ui.dirty = 1; }
                        else if ((node.flags & 1u) || node.edges[0] >= story_meta()->node_count) {
                            audio_play_confirm(); info_ret = SCREEN_TITLE; ui.mode = SCREEN_QR; ui.dirty = 1;
                        } else {
                            enter_gameplay(&ui, &node, node.edges[0]);
                        }
                    }
                }
            } else if (ui.mode == SCREEN_PAUSE) {
                if (ch == 0x1B || ch == 'm' || ch == 'M') {
                    ui.mode = SCREEN_GAMEPLAY; ui.dirty = 1;
                } else if (ch == 0x0B || ch == 'w' || ch == 'W') {
                    ui.pause_cursor = (unsigned char)((ui.pause_cursor + 4) % 5);
                    audio_play_click(); ui.dirty = 1;
                } else if (ch == 0x0A || ch == 's' || ch == 'S') {
                    ui.pause_cursor = (unsigned char)((ui.pause_cursor + 1) % 5);
                    audio_play_click(); ui.dirty = 1;
                } else if (ch == '\r' || ch == '\n' || ch == ' ') {
                    audio_play_confirm();
                    if (ui.pause_cursor == 0) { ui.mode = SCREEN_GAMEPLAY; ui.dirty = 1; }
                    else if (ui.pause_cursor == 1) { save_write(ui.node_id); ui.mode = SCREEN_GAMEPLAY; show_toast(&ui, "SAVED"); }
                    else if (ui.pause_cursor == 2) {
                        if (save_read(&saved_nid) == 0) { enter_gameplay(&ui, &node, saved_nid); show_toast(&ui, "LOADED"); }
                        else show_toast(&ui, "NO SAVE");
                    } else if (ui.pause_cursor == 3) { info_ret = SCREEN_PAUSE; ui.mode = SCREEN_QR; ui.dirty = 1; }
                    else { ui.mode = SCREEN_TITLE; ui.title_cursor = 0; ui.dirty = 1; }
                }
            } else if (ui.mode == SCREEN_QR) {
                if (ch == '\r' || ch == '\n' || ch == ' ' || ch == 0x1B || ch == 'm' || ch == 'M') {
                    ui.mode = info_ret; ui.dirty = 1;
                }
            }
        }

        render_draw(&ui, &node);
        for (delay = 0; delay < 600; delay++) {}
    }

    story_close();
    return 0;
}
