#include <conio.h>
#include "audio.h"
#include "render.h"
#include "story.h"

static void enter_gameplay(C64UiState *ui, C64Node *node, unsigned int node_id) {
    if (node_id >= C64_NODE_COUNT) node_id = 0;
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
    static C64UiState ui;
    static C64Node node;
    unsigned char info_ret = SCREEN_TITLE;
    unsigned char cnt;
    unsigned int next_id;
    unsigned char ch;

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

    for (;;) {
        if (kbhit()) {
            ch = (unsigned char)cgetc();
            if (ui.mode == SCREEN_TITLE) {
                if (ch == 0x91 || ch == 'w' || ch == 'W') {
                    ui.title_cursor = (unsigned char)((ui.title_cursor + 2) % 3);
                    audio_play_click(); ui.dirty = 1;
                } else if (ch == 0x11 || ch == 's' || ch == 'S') {
                    ui.title_cursor = (unsigned char)((ui.title_cursor + 1) % 3);
                    audio_play_click(); ui.dirty = 1;
                } else if (ch == 'q' || ch == 'Q') {
                    info_ret = SCREEN_TITLE; ui.mode = SCREEN_QR; ui.dirty = 1;
                } else if (ch == '\n' || ch == '\r' || ch == ' ') {
                    audio_play_confirm();
                    if (ui.title_cursor == 0 || ui.title_cursor == 1) {
                        enter_gameplay(&ui, &node, 0);
                    } else {
                        info_ret = SCREEN_TITLE; ui.mode = SCREEN_QR; ui.dirty = 1;
                    }
                }
            } else if (ui.mode == SCREEN_GAMEPLAY) {
                if (ch == 'm' || ch == 'M' || ch == 0x03) {
                    audio_play_click(); ui.mode = SCREEN_PAUSE; ui.pause_cursor = 0; ui.dirty = 1;
                } else if (ch == 'h' || ch == 'H') {
                    ui.hide_ui = (unsigned char)!ui.hide_ui; ui.dirty = 1;
                } else if (ui.hide_ui && (ch == '\n' || ch == '\r' || ch == ' ')) {
                    ui.hide_ui = 0; ui.dirty = 1;
                } else if (!ui.hide_ui) {
                    if (node.choice_count > 0 && ui.page_idx + 1u >= ui.page_count) {
                        cnt = node.choice_count > 4 ? 4 : node.choice_count;
                        if (ch == 0x91 || ch == 'w' || ch == 'W') {
                            ui.choice_cursor = (unsigned char)((ui.choice_cursor + cnt - 1) % cnt);
                            audio_play_click(); ui.dirty = 1;
                        } else if (ch == 0x11 || ch == 's' || ch == 'S') {
                            ui.choice_cursor = (unsigned char)((ui.choice_cursor + 1) % cnt);
                            audio_play_click(); ui.dirty = 1;
                        } else if (ch == '\n' || ch == '\r' || ch == ' ') {
                            next_id = node.edges[ui.choice_cursor];
                            audio_play_confirm();
                            if (next_id < C64_NODE_COUNT) enter_gameplay(&ui, &node, next_id);
                        }
                    } else if (ch == '\n' || ch == '\r' || ch == ' ') {
                        if (ui.page_idx + 1u < ui.page_count) { ui.page_idx++; ui.dirty = 1; }
                        else if ((node.flags & 1u) || node.edges[0] >= C64_NODE_COUNT) {
                            audio_play_confirm(); audio_play_title_bgm();
                            info_ret = SCREEN_TITLE; ui.mode = SCREEN_QR; ui.dirty = 1;
                        } else {
                            enter_gameplay(&ui, &node, node.edges[0]);
                        }
                    }
                }
            } else if (ui.mode == SCREEN_PAUSE) {
                if (ch == 'm' || ch == 'M' || ch == 0x03) {
                    ui.mode = SCREEN_GAMEPLAY; ui.dirty = 1;
                } else if (ch == 0x91 || ch == 'w' || ch == 'W') {
                    ui.pause_cursor = (unsigned char)((ui.pause_cursor + 3) % 4);
                    audio_play_click(); ui.dirty = 1;
                } else if (ch == 0x11 || ch == 's' || ch == 'S') {
                    ui.pause_cursor = (unsigned char)((ui.pause_cursor + 1) % 4);
                    audio_play_click(); ui.dirty = 1;
                } else if (ch == '\n' || ch == '\r' || ch == ' ') {
                    audio_play_confirm();
                    if (ui.pause_cursor == 0) { ui.mode = SCREEN_GAMEPLAY; ui.dirty = 1; }
                    else if (ui.pause_cursor == 1) { enter_gameplay(&ui, &node, 0); }
                    else if (ui.pause_cursor == 2) { info_ret = SCREEN_PAUSE; ui.mode = SCREEN_QR; ui.dirty = 1; }
                    else { ui.mode = SCREEN_TITLE; ui.title_cursor = 0; audio_play_title_bgm(); ui.dirty = 1; }
                }
            } else if (ui.mode == SCREEN_QR) {
                if (ch == '\n' || ch == '\r' || ch == ' ' || ch == 'm' || ch == 'M' || ch == 0x03) {
                    ui.mode = info_ret; ui.dirty = 1;
                }
            }
        }

        render_draw(&ui, &node);
        while (*(volatile unsigned char *)0xD012u != 250u) {}
        while (*(volatile unsigned char *)0xD012u == 250u) {}
        audio_update();
    }
    return 0;
}
