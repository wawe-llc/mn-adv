#include "audio.h"
#include "render.h"
#include "save.h"
#include "story.h"

#include <io/pad.h>
#include <stdio.h>
#include <sysutil/sysutil.h>

static volatile int g_running = 1;

static void sysutil_cb(u64 status, u64 param, void *usrdata) {
    (void)param; (void)usrdata;
    if (status == SYSUTIL_EXIT_GAME) g_running = 0;
}

static void show_toast(Ps3UiState *ui, const char *ja_msg, const char *zh_msg) {
    ui->toast_msg = (ui->locale == MNADV_LOCALE_ZH) ? zh_msg : ja_msg;
    ui->toast_timer = 120;
}

static void enter_gameplay(Ps3Story *story, Ps3UiState *ui, uint32_t node_id) {
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = (node_id < story->node_count) ? node_id : 0;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    ui->text_page = 0;
    ui->text_pages_total = render_count_text_pages(story, ui->node_id);
    render_sync_scene(story, ui);
    const Ps3StoryNode *n = story_node(story, ui->node_id);
    if (n) audio_play_story_bgm(n->bgm_id);
}

static void switch_locale(Ps3Story *story, Ps3UiState *ui, Ps3ScreenMode qr_return_mode) {
    int next_loc = (ui->locale == MNADV_LOCALE_JA) ? MNADV_LOCALE_ZH : MNADV_LOCALE_JA;
    if (story_load(story, next_loc) == 0) {
        ui->locale = next_loc;
        int in_story = (ui->mode == SCREEN_GAMEPLAY || ui->mode == SCREEN_PAUSE ||
                        (ui->mode == SCREEN_QR && qr_return_mode != SCREEN_TITLE));
        if (in_story) {
            if (ui->node_id >= story->node_count) ui->node_id = 0;
            ui->text_page = 0;
            ui->text_pages_total = render_count_text_pages(story, ui->node_id);
            render_sync_scene(story, ui);
            const Ps3StoryNode *n = story_node(story, ui->node_id);
            if (n) audio_play_story_bgm(n->bgm_id);
        }
    }
}

int main(int argc, char *argv[]) {
    (void)argc; (void)argv;
    sysUtilRegisterCallback(SYSUTIL_EVENT_SLOT0, sysutil_cb, NULL);
    ioPadInit(7);
    save_init();

    if (render_init() != 0) { ioPadEnd(); return 1; }

    Ps3Story story = { 0 };
    if (story_load(&story, MNADV_LOCALE_JA) != 0) {
        render_shutdown();
        ioPadEnd();
        return 1;
    }

    audio_init();

    Ps3UiState ui = {
        .mode = SCREEN_TITLE,
        .locale = MNADV_LOCALE_JA,
        .title_cursor = 0,
        .has_save = save_has_data(),
        .pause_cursor = 0,
        .choice_cursor = 0,
        .hide_ui = 0,
        .node_id = 0,
        .text_page = 0,
        .text_pages_total = 1,
        .frame_counter = 0,
        .toast_msg = NULL,
        .toast_timer = 0,
    };

    render_load_title();
    audio_play_title_bgm();

    int prev_up = 0, prev_down = 0, prev_cross = 0, prev_circle = 0, prev_square = 0, prev_tri = 0, prev_start = 0;
    Ps3ScreenMode qr_return_mode = SCREEN_TITLE;

    while (g_running) {
        sysUtilCheckCallback();
        padInfo padinfo;
        padData paddata;
        ioPadGetInfo(&padinfo);
        int c_up = 0, c_down = 0, c_cross = 0, c_circle = 0, c_square = 0, c_tri = 0, c_start = 0;
        if (padinfo.status[0]) {
            ioPadGetData(0, &paddata);
            c_up = paddata.BTN_UP || (paddata.ANA_L_V < 64);
            c_down = paddata.BTN_DOWN || (paddata.ANA_L_V > 192);
            c_cross = paddata.BTN_CROSS;
            c_circle = paddata.BTN_CIRCLE;
            c_square = paddata.BTN_SQUARE;
            c_tri = paddata.BTN_TRIANGLE;
            c_start = paddata.BTN_START;
        }
        int p_up = c_up && !prev_up; prev_up = c_up;
        int p_down = c_down && !prev_down; prev_down = c_down;
        int p_cross = c_cross && !prev_cross; prev_cross = c_cross;
        int p_circle = c_circle && !prev_circle; prev_circle = c_circle;
        int p_square = c_square && !prev_square; prev_square = c_square;
        int p_tri = c_tri && !prev_tri; prev_tri = c_tri;
        int p_start = c_start && !prev_start; prev_start = c_start;

        audio_update();

        if (ui.toast_timer > 0) {
            ui.toast_timer--;
            if (ui.toast_timer == 0) ui.toast_msg = NULL;
        }

        if (ui.mode == SCREEN_TITLE) {
            if (p_up) { ui.title_cursor = (ui.title_cursor + 3) % 4; audio_play_click(); }
            else if (p_down) { ui.title_cursor = (ui.title_cursor + 1) % 4; audio_play_click(); }
            else if (p_cross || p_start) {
                if (ui.title_cursor == 0) { audio_play_confirm(); enter_gameplay(&story, &ui, 0); }
                else if (ui.title_cursor == 1) {
                    int loc = 0; uint32_t nid = 0;
                    if (save_read(&loc, &nid) == 0) {
                        audio_play_confirm();
                        if (loc != ui.locale) { story_load(&story, loc); ui.locale = loc; }
                        enter_gameplay(&story, &ui, nid);
                    } else show_toast(&ui, "セーブがありません", "未找到存档");
                } else if (ui.title_cursor == 2) { audio_play_click(); switch_locale(&story, &ui, qr_return_mode); }
                else { audio_play_confirm(); qr_return_mode = SCREEN_TITLE; ui.mode = SCREEN_QR; }
            } else if (p_tri) switch_locale(&story, &ui, qr_return_mode);
        } else if (ui.mode == SCREEN_GAMEPLAY) {
            const Ps3StoryNode *n = story_node(&story, ui.node_id);
            if (p_start) { audio_play_click(); ui.mode = SCREEN_PAUSE; ui.pause_cursor = 0; }
            else if (p_circle) ui.hide_ui = !ui.hide_ui;
            else if (p_square) {
                if (save_write(ui.locale, ui.node_id) == 0) { ui.has_save = 1; audio_play_confirm(); show_toast(&ui, "セーブしました", "已存档"); }
            } else if (p_tri) switch_locale(&story, &ui, qr_return_mode);
            else if (n && !ui.hide_ui) {
                if (n->choice_count > 0 && ui.text_page + 1u >= ui.text_pages_total) {
                    int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                    if (p_up) { ui.choice_cursor = (ui.choice_cursor + cnt - 1) % cnt; audio_play_click(); }
                    else if (p_down) { ui.choice_cursor = (ui.choice_cursor + 1) % cnt; audio_play_click(); }
                    else if (p_cross) {
                        uint16_t next_id = n->edges[ui.choice_cursor];
                        audio_play_confirm();
                        if (next_id < story.node_count) enter_gameplay(&story, &ui, next_id);
                    }
                } else if (p_cross) {
                    if (ui.text_page + 1u < ui.text_pages_total) ui.text_page++;
                    else if (story_is_terminal(n) || n->edges[0] >= story.node_count) {
                        audio_play_confirm();
                        render_load_title();
                        audio_play_title_bgm();
                        qr_return_mode = SCREEN_TITLE;
                        ui.mode = SCREEN_QR;
                    } else enter_gameplay(&story, &ui, n->edges[0]);
                }
            } else if (ui.hide_ui && p_cross) ui.hide_ui = 0;
        } else if (ui.mode == SCREEN_PAUSE) {
            if (p_circle || p_start) ui.mode = SCREEN_GAMEPLAY;
            else if (p_up) { ui.pause_cursor = (ui.pause_cursor + 5) % 6; audio_play_click(); }
            else if (p_down) { ui.pause_cursor = (ui.pause_cursor + 1) % 6; audio_play_click(); }
            else if (p_cross) {
                if (ui.pause_cursor == 0) ui.mode = SCREEN_GAMEPLAY;
                else if (ui.pause_cursor == 1) {
                    if (save_write(ui.locale, ui.node_id) == 0) { ui.has_save = 1; show_toast(&ui, "セーブしました", "已存档"); }
                    ui.mode = SCREEN_GAMEPLAY;
                } else if (ui.pause_cursor == 2) {
                    int loc = 0; uint32_t nid = 0;
                    if (save_read(&loc, &nid) == 0) {
                        if (loc != ui.locale) { story_load(&story, loc); ui.locale = loc; }
                        enter_gameplay(&story, &ui, nid);
                        show_toast(&ui, "ロードしました", "已读档");
                    } else show_toast(&ui, "セーブがありません", "未找到存档");
                } else if (ui.pause_cursor == 3) switch_locale(&story, &ui, qr_return_mode);
                else if (ui.pause_cursor == 4) { qr_return_mode = SCREEN_PAUSE; ui.mode = SCREEN_QR; }
                else {
                    ui.mode = SCREEN_TITLE; ui.title_cursor = 0; ui.has_save = save_has_data();
                    render_load_title(); audio_play_title_bgm();
                }
            }
        } else if (ui.mode == SCREEN_QR) {
            if (p_tri) switch_locale(&story, &ui, qr_return_mode);
            else if (p_cross || p_circle || p_start) ui.mode = qr_return_mode;
        }

        render_frame(&story, &ui);
        ui.frame_counter++;
    }

    audio_shutdown();
    render_shutdown();
    story_free(&story);
    ioPadEnd();
    return 0;
}
