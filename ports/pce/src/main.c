#include <joystick.h>
#include <pce.h>
#include "audio.h"
#include "render.h"

static unsigned char g_has_bookmark = 0;
static unsigned int g_bookmark_node = 0;

static void show_toast(PceUiState *ui, const char *msg) {
    ui->toast_msg = msg;
    ui->toast_timer = 90;
    ui->dirty = 1;
}

static void enter_gameplay(PceUiState *ui, PceNode *node, unsigned int node_id) {
    if (node_id >= PCE_NODE_COUNT) node_id = 0;
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = node_id;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    ui->page_idx = 0;
    ui->page_count = 1;
    ui->dirty = 1;
    story_get_node(ui->node_id, node);
    audio_play_story_bgm(node->bgm_id);
}

int main(void) {
    PceUiState ui;
    PceNode node;
    unsigned char prev = 0;
    unsigned char cur;
    unsigned char trig;
    unsigned char info_ret = SCREEN_TITLE;
    unsigned char cnt;
    unsigned int next_id;

    joy_install(joy_static_stddrv);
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

    while (1) {
        waitvsync();
        audio_update();
        cur = joy_read(JOY_1);
        trig = (unsigned char)(cur & (unsigned char)(~prev));
        prev = cur;

        if (ui.toast_timer > 0) {
            ui.toast_timer--;
            if (ui.toast_timer == 0) {
                ui.toast_msg = 0;
                ui.dirty = 1;
            }
        }

        if (ui.mode == SCREEN_TITLE) {
            if (trig & JOY_UP_MASK) { ui.title_cursor = (unsigned char)((ui.title_cursor + 2) % 3); audio_play_click(); ui.dirty = 1; }
            else if (trig & JOY_DOWN_MASK) { ui.title_cursor = (unsigned char)((ui.title_cursor + 1) % 3); audio_play_click(); ui.dirty = 1; }
            else if (trig & (JOY_BTN_I_MASK | JOY_RUN_MASK)) {
                audio_play_confirm();
                if (ui.title_cursor == 0) enter_gameplay(&ui, &node, 0);
                else if (ui.title_cursor == 1) {
                    if (g_has_bookmark) enter_gameplay(&ui, &node, g_bookmark_node);
                    else show_toast(&ui, "NO SAVE");
                } else {
                    info_ret = SCREEN_TITLE;
                    ui.mode = SCREEN_INFO;
                    ui.dirty = 1;
                }
            }
        } else if (ui.mode == SCREEN_GAMEPLAY) {
            if (trig & JOY_RUN_MASK) { audio_play_click(); ui.mode = SCREEN_PAUSE; ui.pause_cursor = 0; ui.dirty = 1; }
            else if (trig & JOY_BTN_II_MASK) { ui.hide_ui = (unsigned char)!ui.hide_ui; ui.dirty = 1; }
            else if (trig & JOY_SELECT_MASK) { g_bookmark_node = ui.node_id; g_has_bookmark = 1; audio_play_confirm(); show_toast(&ui, "SAVED"); }
            else if (ui.hide_ui && (trig & JOY_BTN_I_MASK)) { ui.hide_ui = 0; ui.dirty = 1; }
            else if (!ui.hide_ui) {
                if (node.choice_count > 0 && ui.page_idx + 1u >= ui.page_count) {
                    cnt = node.choice_count > 4 ? 4 : node.choice_count;
                    if (trig & JOY_UP_MASK) { ui.choice_cursor = (unsigned char)((ui.choice_cursor + cnt - 1) % cnt); audio_play_click(); ui.dirty = 1; }
                    else if (trig & JOY_DOWN_MASK) { ui.choice_cursor = (unsigned char)((ui.choice_cursor + 1) % cnt); audio_play_click(); ui.dirty = 1; }
                    else if (trig & JOY_BTN_I_MASK) {
                        next_id = node.edges[ui.choice_cursor];
                        audio_play_confirm();
                        if (next_id < PCE_NODE_COUNT) enter_gameplay(&ui, &node, next_id);
                    }
                } else if (trig & JOY_BTN_I_MASK) {
                    if (ui.page_idx + 1u < ui.page_count) { ui.page_idx++; ui.dirty = 1; }
                    else if ((node.flags & 1u) || node.edges[0] >= PCE_NODE_COUNT) {
                        audio_play_confirm();
                        audio_play_title_bgm();
                        info_ret = SCREEN_TITLE;
                        ui.mode = SCREEN_INFO;
                        ui.dirty = 1;
                    } else {
                        enter_gameplay(&ui, &node, node.edges[0]);
                    }
                }
            }
        } else if (ui.mode == SCREEN_PAUSE) {
            if (trig & (JOY_BTN_II_MASK | JOY_RUN_MASK)) { ui.mode = SCREEN_GAMEPLAY; ui.dirty = 1; }
            else if (trig & JOY_UP_MASK) { ui.pause_cursor = (unsigned char)((ui.pause_cursor + 4) % 5); audio_play_click(); ui.dirty = 1; }
            else if (trig & JOY_DOWN_MASK) { ui.pause_cursor = (unsigned char)((ui.pause_cursor + 1) % 5); audio_play_click(); ui.dirty = 1; }
            else if (trig & JOY_BTN_I_MASK) {
                audio_play_confirm();
                if (ui.pause_cursor == 0) { ui.mode = SCREEN_GAMEPLAY; ui.dirty = 1; }
                else if (ui.pause_cursor == 1) { g_bookmark_node = ui.node_id; g_has_bookmark = 1; ui.mode = SCREEN_GAMEPLAY; show_toast(&ui, "SAVED"); }
                else if (ui.pause_cursor == 2) {
                    if (g_has_bookmark) { enter_gameplay(&ui, &node, g_bookmark_node); show_toast(&ui, "LOADED"); }
                    else show_toast(&ui, "NO SAVE");
                } else if (ui.pause_cursor == 3) { info_ret = SCREEN_PAUSE; ui.mode = SCREEN_INFO; ui.dirty = 1; }
                else { ui.mode = SCREEN_TITLE; ui.title_cursor = 0; audio_play_title_bgm(); ui.dirty = 1; }
            }
        } else if (ui.mode == SCREEN_INFO) {
            if (trig & (JOY_BTN_I_MASK | JOY_BTN_II_MASK | JOY_RUN_MASK)) { ui.mode = info_ret; ui.dirty = 1; }
        }

        render_draw(&ui, &node);
    }
    return 0;
}
