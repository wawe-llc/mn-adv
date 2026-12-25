#include <conio.h>
#include "audio.h"
#include "render.h"

static void enter_gameplay(ZxUiState *ui, ZxNode *node, unsigned int node_id) {
    if (node_id >= ZX_NODE_COUNT) node_id = 0;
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
    static ZxUiState ui;
    static ZxNode node;
    unsigned char info_ret = SCREEN_TITLE;
    unsigned char cnt;
    unsigned int next_id;
    int last_k = 0;
    unsigned int delay;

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
    story_get_node(0, &node);
    audio_play_title_bgm();

    for (;;) {
        int ch = getk();
        if (ch != 0 && ch != last_k) {
            int p_up = (ch == 11 || ch == 'q' || ch == 'Q' || ch == 'w' || ch == 'W');
            int p_dn = (ch == 10 || ch == 'a' || ch == 'A' || ch == 's' || ch == 'S');
            int p_ok = (ch == 13 || ch == ' ');
            int p_esc = (ch == 27 || ch == 'm' || ch == 'M');
            int p_hide = (ch == 'h' || ch == 'H');

            if (ui.mode == SCREEN_TITLE) {
                if (p_up || p_dn) { ui.title_cursor ^= 1u; audio_play_click(); ui.dirty = 1; }
                else if (p_ok) {
                    audio_play_confirm();
                    if (ui.title_cursor == 0) enter_gameplay(&ui, &node, 0);
                    else { info_ret = SCREEN_TITLE; ui.mode = SCREEN_QR; ui.dirty = 1; }
                }
            } else if (ui.mode == SCREEN_GAMEPLAY) {
                if (p_esc) { audio_play_click(); ui.mode = SCREEN_PAUSE; ui.pause_cursor = 0; ui.dirty = 1; }
                else if (p_hide) { ui.hide_ui = (unsigned char)!ui.hide_ui; ui.dirty = 1; }
                else if (ui.hide_ui && p_ok) { ui.hide_ui = 0; ui.dirty = 1; }
                else if (!ui.hide_ui) {
                    if (node.choice_count > 0 && ui.page_idx + 1u >= ui.page_count) {
                        cnt = node.choice_count > 4 ? 4 : node.choice_count;
                        if (p_up) { ui.choice_cursor = (unsigned char)((ui.choice_cursor + cnt - 1) % cnt); audio_play_click(); ui.dirty = 1; }
                        else if (p_dn) { ui.choice_cursor = (unsigned char)((ui.choice_cursor + 1) % cnt); audio_play_click(); ui.dirty = 1; }
                        else if (p_ok) {
                            next_id = node.edges[ui.choice_cursor];
                            audio_play_confirm();
                            if (next_id < ZX_NODE_COUNT) enter_gameplay(&ui, &node, next_id);
                            else { info_ret = SCREEN_TITLE; ui.mode = SCREEN_QR; ui.dirty = 1; }
                        }
                    } else if (p_ok) {
                        if (ui.page_idx + 1u < ui.page_count) { ui.page_idx++; ui.dirty = 1; }
                        else if ((node.flags & 1u) || node.edges[0] >= ZX_NODE_COUNT) {
                            audio_play_confirm(); audio_play_title_bgm();
                            info_ret = SCREEN_TITLE; ui.mode = SCREEN_QR; ui.dirty = 1;
                        } else enter_gameplay(&ui, &node, node.edges[0]);
                    }
                }
            } else if (ui.mode == SCREEN_PAUSE) {
                if (p_esc) { ui.mode = SCREEN_GAMEPLAY; ui.dirty = 1; }
                else if (p_up) { ui.pause_cursor = (unsigned char)((ui.pause_cursor + 3) % 4); audio_play_click(); ui.dirty = 1; }
                else if (p_dn) { ui.pause_cursor = (unsigned char)((ui.pause_cursor + 1) % 4); audio_play_click(); ui.dirty = 1; }
                else if (p_ok) {
                    audio_play_confirm();
                    if (ui.pause_cursor == 0) { ui.mode = SCREEN_GAMEPLAY; ui.dirty = 1; }
                    else if (ui.pause_cursor == 1) enter_gameplay(&ui, &node, 0);
                    else if (ui.pause_cursor == 2) { info_ret = SCREEN_PAUSE; ui.mode = SCREEN_QR; ui.dirty = 1; }
                    else { ui.mode = SCREEN_TITLE; ui.title_cursor = 0; audio_play_title_bgm(); ui.dirty = 1; }
                }
            } else if (ui.mode == SCREEN_QR) {
                if (p_ok || p_esc) { ui.mode = info_ret; ui.dirty = 1; }
            }
        }
        last_k = ch;

        render_draw(&ui, &node);
        audio_update();
        for (delay = 0; delay < 1800; delay++) {}
    }
    return 0;
}
