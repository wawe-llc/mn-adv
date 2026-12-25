#include "audio.h"
#include "render.h"
#include "save.h"

static void show_toast(MdUiState *ui, u16 sub_idx) {
    u16 loc_off = (ui->locale == MD_LOCALE_ZH) ? MD_UI_ZH_OFFSET : MD_UI_JA_OFFSET;
    u16 sid = loc_off + sub_idx;
    if (sid < MD_UI_COUNT) {
        ui->toast_glyphs = &g_md_pool[g_md_ui_strs[sid].off];
        ui->toast_len = g_md_ui_strs[sid].len;
        ui->toast_timer = 90;
        ui->dirty = 1;
    }
}

static void enter_gameplay(MdUiState *ui, u16 node_id) {
    u16 cnt = md_node_count(ui->locale);
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = (node_id < cnt) ? node_id : 0;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    ui->text_page = 0;
    ui->text_pages_total = render_count_pages(ui->locale, ui->node_id);
    ui->dirty = 1;
    render_sync_scene(ui);
    const MdStoryNode *n = md_get_node(ui->locale, ui->node_id);
    if (n) audio_play_story_bgm(n->bgm_id);
}

static void switch_locale(MdUiState *ui, MdScreenMode qr_ret) {
    ui->locale = (ui->locale == MD_LOCALE_JA) ? MD_LOCALE_ZH : MD_LOCALE_JA;
    if (ui->mode == SCREEN_GAMEPLAY || ui->mode == SCREEN_PAUSE ||
        (ui->mode == SCREEN_QR && qr_ret != SCREEN_TITLE)) {
        u16 cnt = md_node_count(ui->locale);
        if (ui->node_id >= cnt) ui->node_id = 0;
        ui->text_page = 0;
        ui->text_pages_total = render_count_pages(ui->locale, ui->node_id);
        render_sync_scene(ui);
    }
    ui->dirty = 1;
}

int main(bool hardReset) {
    (void)hardReset;
    JOY_init();
    save_init();
    render_init();
    audio_init();

    MdUiState ui;
    memset(&ui, 0, sizeof(ui));
    ui.mode = SCREEN_TITLE;
    ui.locale = MD_LOCALE_JA;
    ui.has_save = save_has_data() ? 1 : 0;
    ui.text_pages_total = 1;
    ui.dirty = 1;

    render_load_title();
    audio_play_title_bgm();

    u16 prev = 0;
    MdScreenMode qr_ret = SCREEN_TITLE;

    while (TRUE) {
        u16 cur = JOY_readJoypad(JOY_1);
        u16 trig = cur & (u16)(~prev);
        prev = cur;

        bool p_up = (trig & BUTTON_UP) != 0;
        bool p_down = (trig & BUTTON_DOWN) != 0;
        bool p_left = (trig & BUTTON_LEFT) != 0;
        bool p_right = (trig & BUTTON_RIGHT) != 0;
        bool p_ok = (trig & (BUTTON_A | BUTTON_C)) != 0;
        bool p_cancel = (trig & BUTTON_B) != 0;
        bool p_start = (trig & BUTTON_START) != 0;
        bool p_x = (trig & BUTTON_X) != 0;
        bool p_y = (trig & BUTTON_Y) != 0;

        if (ui.toast_timer > 0) {
            ui.toast_timer--;
            if (ui.toast_timer == 0) {
                ui.toast_glyphs = NULL;
                ui.toast_len = 0;
                ui.dirty = 1;
            }
        }

        if (ui.mode == SCREEN_TITLE) {
            if (p_up || p_down) { ui.title_cursor ^= 2; audio_play_click(); ui.dirty = 1; }
            else if (p_left || p_right) { ui.title_cursor ^= 1; audio_play_click(); ui.dirty = 1; }
            else if (p_y) { audio_play_click(); switch_locale(&ui, qr_ret); }
            else if (p_ok || p_start) {
                if (ui.title_cursor == 0) { audio_play_confirm(); enter_gameplay(&ui, 0); }
                else if (ui.title_cursor == 1) {
                    u8 loc = 0; u16 nid = 0;
                    if (save_read(&loc, &nid)) {
                        audio_play_confirm();
                        ui.locale = (loc == MD_LOCALE_ZH) ? MD_LOCALE_ZH : MD_LOCALE_JA;
                        enter_gameplay(&ui, nid);
                    } else show_toast(&ui, MD_UI_NO_SAVE);
                } else if (ui.title_cursor == 2) { audio_play_click(); switch_locale(&ui, qr_ret); }
                else { audio_play_confirm(); qr_ret = SCREEN_TITLE; ui.mode = SCREEN_QR; ui.dirty = 1; }
            }
        } else if (ui.mode == SCREEN_GAMEPLAY) {
            const MdStoryNode *n = md_get_node(ui.locale, ui.node_id);
            if (p_start) { audio_play_click(); ui.mode = SCREEN_PAUSE; ui.pause_cursor = 0; ui.dirty = 1; }
            else if (p_cancel) { ui.hide_ui = !ui.hide_ui; ui.dirty = 1; }
            else if (p_x) { save_write(ui.locale, ui.node_id); ui.has_save = 1; audio_play_confirm(); show_toast(&ui, MD_UI_SAVED); }
            else if (p_y) { audio_play_click(); switch_locale(&ui, qr_ret); }
            else if (ui.hide_ui && p_ok) { ui.hide_ui = 0; ui.dirty = 1; }
            else if (n && !ui.hide_ui) {
                if (n->choice_count > 0 && ui.text_page + 1u >= ui.text_pages_total) {
                    u8 cnt = (n->choice_count > MD_MAX_CHOICES) ? MD_MAX_CHOICES : n->choice_count;
                    if (p_up) { ui.choice_cursor = (ui.choice_cursor + cnt - 1) % cnt; audio_play_click(); ui.dirty = 1; }
                    else if (p_down) { ui.choice_cursor = (ui.choice_cursor + 1) % cnt; audio_play_click(); ui.dirty = 1; }
                    else if (p_ok) {
                        u16 next_id = n->edges[ui.choice_cursor];
                        audio_play_confirm();
                        if (next_id < md_node_count(ui.locale)) enter_gameplay(&ui, next_id);
                    }
                } else if (p_ok) {
                    if (ui.text_page + 1u < ui.text_pages_total) {
                        ui.text_page++;
                        ui.dirty = 1;
                    } else if ((n->flags & 1u) || n->edges[0] >= md_node_count(ui.locale)) {
                        audio_play_confirm();
                        render_load_title();
                        audio_play_title_bgm();
                        qr_ret = SCREEN_TITLE;
                        ui.mode = SCREEN_QR;
                        ui.dirty = 1;
                    } else {
                        enter_gameplay(&ui, n->edges[0]);
                    }
                }
            }
        } else if (ui.mode == SCREEN_PAUSE) {
            if (p_cancel || p_start) { ui.mode = SCREEN_GAMEPLAY; ui.dirty = 1; }
            else if (p_left || p_right) { ui.pause_cursor ^= 1; audio_play_click(); ui.dirty = 1; }
            else if (p_up) { ui.pause_cursor = (ui.pause_cursor + 4) % 6; audio_play_click(); ui.dirty = 1; }
            else if (p_down) { ui.pause_cursor = (ui.pause_cursor + 2) % 6; audio_play_click(); ui.dirty = 1; }
            else if (p_ok) {
                if (ui.pause_cursor == 0) { ui.mode = SCREEN_GAMEPLAY; ui.dirty = 1; }
                else if (ui.pause_cursor == 1) {
                    save_write(ui.locale, ui.node_id);
                    ui.has_save = 1;
                    ui.mode = SCREEN_GAMEPLAY;
                    show_toast(&ui, MD_UI_SAVED);
                } else if (ui.pause_cursor == 2) {
                    u8 loc = 0; u16 nid = 0;
                    if (save_read(&loc, &nid)) {
                        ui.locale = (loc == MD_LOCALE_ZH) ? MD_LOCALE_ZH : MD_LOCALE_JA;
                        enter_gameplay(&ui, nid);
                        show_toast(&ui, MD_UI_LOADED);
                    } else show_toast(&ui, MD_UI_NO_SAVE);
                } else if (ui.pause_cursor == 3) { switch_locale(&ui, qr_ret); }
                else if (ui.pause_cursor == 4) { qr_ret = SCREEN_PAUSE; ui.mode = SCREEN_QR; ui.dirty = 1; }
                else {
                    ui.mode = SCREEN_TITLE;
                    ui.title_cursor = 0;
                    ui.has_save = save_has_data() ? 1 : 0;
                    ui.dirty = 1;
                    render_load_title();
                    audio_play_title_bgm();
                }
            }
        } else if (ui.mode == SCREEN_QR) {
            if (p_y) switch_locale(&ui, qr_ret);
            else if (p_ok || p_cancel || p_start) { ui.mode = qr_ret; ui.dirty = 1; }
        }

        render_draw(&ui);
        audio_update();
        SYS_doVBlankProcess();
    }
    return 0;
}
