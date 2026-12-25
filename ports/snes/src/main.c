#include "render.h"
#include "save.h"

static void show_toast(SnesUiState *ui, const char *msg) {
    ui->toast_msg = msg;
    ui->toast_timer = 90;
    ui->dirty = 1;
}

static void enter_gameplay(SnesUiState *ui, SnesNode *node, u16 node_id) {
    if (node_id >= SNES_NODE_COUNT) node_id = 0;
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = node_id;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    ui->page_idx = 0;
    ui->page_count = 1;
    ui->dirty = 1;
    story_get_node(ui->node_id, node);
}

int main(void) {
    SnesUiState ui;
    SnesNode node;
    u16 prev_pad = 0;
    u16 cur_pad;
    u16 trig;
    u8 info_ret = SCREEN_TITLE;
    u8 cnt;
    u16 next_id;
    u16 saved_nid;

    render_init();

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

    render_draw(&ui, &node);

    while (1) {
        WaitForVBlank();
        scanPads();
        cur_pad = padsCurrent(0);
        trig = (u16)(cur_pad & (u16)(~prev_pad));
        prev_pad = cur_pad;

        if (ui.toast_timer > 0) {
            ui.toast_timer--;
            if (ui.toast_timer == 0) {
                ui.toast_msg = 0;
                ui.dirty = 1;
            }
        }

        if (ui.mode == SCREEN_TITLE) {
            if (trig & KEY_UP) { ui.title_cursor = (u8)((ui.title_cursor + 3) % 4); ui.dirty = 1; }
            else if (trig & KEY_DOWN) { ui.title_cursor = (u8)((ui.title_cursor + 1) % 4); ui.dirty = 1; }
            else if (trig & (KEY_A | KEY_START)) {
                if (ui.title_cursor == 0) { enter_gameplay(&ui, &node, 0); }
                else if (ui.title_cursor == 1) {
                    if (save_read(&saved_nid)) enter_gameplay(&ui, &node, saved_nid);
                    else show_toast(&ui, "NO SAVE");
                } else {
                    info_ret = SCREEN_TITLE;
                    ui.mode = SCREEN_INFO;
                    ui.dirty = 1;
                }
            }
        } else if (ui.mode == SCREEN_GAMEPLAY) {
            if (trig & KEY_START) { ui.mode = SCREEN_PAUSE; ui.pause_cursor = 0; ui.dirty = 1; }
            else if (trig & KEY_B) { ui.hide_ui = (u8)!ui.hide_ui; ui.dirty = 1; }
            else if (trig & KEY_X) { save_write(ui.node_id); show_toast(&ui, "SAVED"); }
            else if (trig & KEY_Y) {
                if (save_read(&saved_nid)) { enter_gameplay(&ui, &node, saved_nid); show_toast(&ui, "LOADED"); }
                else show_toast(&ui, "NO SAVE");
            } else if (ui.hide_ui && (trig & KEY_A)) {
                ui.hide_ui = 0;
                ui.dirty = 1;
            } else if (!ui.hide_ui) {
                if (node.choice_count > 0 && ui.page_idx + 1u >= ui.page_count) {
                    cnt = node.choice_count > 4 ? 4 : node.choice_count;
                    if (trig & KEY_UP) { ui.choice_cursor = (u8)((ui.choice_cursor + cnt - 1) % cnt); ui.dirty = 1; }
                    else if (trig & KEY_DOWN) { ui.choice_cursor = (u8)((ui.choice_cursor + 1) % cnt); ui.dirty = 1; }
                    else if (trig & KEY_A) {
                        next_id = node.edges[ui.choice_cursor];
                        if (next_id < SNES_NODE_COUNT) enter_gameplay(&ui, &node, next_id);
                    }
                } else if (trig & KEY_A) {
                    if (ui.page_idx + 1u < ui.page_count) {
                        ui.page_idx++;
                        ui.dirty = 1;
                    } else if ((node.flags & 1u) || node.edges[0] >= SNES_NODE_COUNT) {
                        info_ret = SCREEN_TITLE;
                        ui.mode = SCREEN_INFO;
                        ui.dirty = 1;
                    } else {
                        enter_gameplay(&ui, &node, node.edges[0]);
                    }
                }
            }
        } else if (ui.mode == SCREEN_PAUSE) {
            if (trig & (KEY_B | KEY_START)) { ui.mode = SCREEN_GAMEPLAY; ui.dirty = 1; }
            else if (trig & KEY_UP) { ui.pause_cursor = (u8)((ui.pause_cursor + 4) % 5); ui.dirty = 1; }
            else if (trig & KEY_DOWN) { ui.pause_cursor = (u8)((ui.pause_cursor + 1) % 5); ui.dirty = 1; }
            else if (trig & KEY_A) {
                if (ui.pause_cursor == 0) { ui.mode = SCREEN_GAMEPLAY; ui.dirty = 1; }
                else if (ui.pause_cursor == 1) { save_write(ui.node_id); ui.mode = SCREEN_GAMEPLAY; show_toast(&ui, "SAVED"); }
                else if (ui.pause_cursor == 2) {
                    if (save_read(&saved_nid)) { enter_gameplay(&ui, &node, saved_nid); show_toast(&ui, "LOADED"); }
                    else show_toast(&ui, "NO SAVE");
                } else if (ui.pause_cursor == 3) { info_ret = SCREEN_PAUSE; ui.mode = SCREEN_INFO; ui.dirty = 1; }
                else { ui.mode = SCREEN_TITLE; ui.title_cursor = 0; ui.dirty = 1; }
            }
        } else if (ui.mode == SCREEN_INFO) {
            if (trig & (KEY_A | KEY_B | KEY_START)) { ui.mode = info_ret; ui.dirty = 1; }
        }

        render_draw(&ui, &node);
    }
    return 0;
}
