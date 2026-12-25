#include "audio.h"
#include "render.h"
#include "save.h"
#include "story.h"

#include <SDL.h>
#include <hal/xbox.h>
#include <stdbool.h>
#include <stdint.h>

static void show_toast(XboxUiState *ui, const char *ja_msg, const char *zh_msg) {
    ui->toast_msg = (ui->locale == MNADV_LOCALE_ZH) ? zh_msg : ja_msg;
    ui->toast_timer = 120;
}

static void enter_gameplay(XboxStory *story, XboxUiState *ui, uint32_t node_id) {
    ui->mode = SCREEN_GAMEPLAY;
    ui->node_id = (node_id < story->node_count) ? node_id : 0;
    ui->choice_cursor = 0;
    ui->hide_ui = 0;
    ui->text_page = 0;
    ui->text_pages_total = render_count_text_pages(story, ui->node_id);
    render_sync_scene(story, ui);
    const XboxStoryNode *n = story_node(story, ui->node_id);
    if (n) audio_play_story_bgm(n->bgm_id);
}

static void switch_locale(XboxStory *story, XboxUiState *ui, XboxScreenMode qr_return_mode) {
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
            const XboxStoryNode *n = story_node(story, ui->node_id);
            if (n) audio_play_story_bgm(n->bgm_id);
        }
    }
}

int main(void) {
    save_init();
    if (SDL_Init(SDL_INIT_GAMECONTROLLER) != 0) return 1;
    if (render_init() != 0) { SDL_Quit(); return 1; }

    XboxStory story = { 0 };
    if (story_load(&story, MNADV_LOCALE_JA) != 0) {
        render_shutdown();
        SDL_Quit();
        return 1;
    }

    audio_init();

    XboxUiState ui = {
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

    SDL_GameController *pad = NULL;
    for (int i = 0; i < SDL_NumJoysticks(); i++) {
        if (SDL_IsGameController(i)) {
            pad = SDL_GameControllerOpen(i);
            if (pad) break;
        }
    }

    int prev_up = 0, prev_down = 0, prev_a = 0, prev_b = 0, prev_x = 0, prev_y = 0, prev_start = 0;
    XboxScreenMode qr_return_mode = SCREEN_TITLE;
    bool running = true;

    while (running) {
        SDL_Event e;
        while (SDL_PollEvent(&e)) {
            if (e.type == SDL_QUIT) running = false;
            else if (e.type == SDL_CONTROLLERDEVICEADDED) {
                SDL_GameController *np = SDL_GameControllerOpen(e.cdevice.which);
                if (!pad) pad = np;
            } else if (e.type == SDL_CONTROLLERDEVICEREMOVED) {
                SDL_GameController *rp = SDL_GameControllerFromInstanceID(e.cdevice.which);
                if (rp == pad) pad = NULL;
                if (rp) SDL_GameControllerClose(rp);
            }
        }
        SDL_GameControllerUpdate();

        int c_up = 0, c_down = 0, c_a = 0, c_b = 0, c_x = 0, c_y = 0, c_start = 0;
        if (pad) {
            int16_t ly = SDL_GameControllerGetAxis(pad, SDL_CONTROLLER_AXIS_LEFTY);
            c_up = SDL_GameControllerGetButton(pad, SDL_CONTROLLER_BUTTON_DPAD_UP) || (ly < -16000);
            c_down = SDL_GameControllerGetButton(pad, SDL_CONTROLLER_BUTTON_DPAD_DOWN) || (ly > 16000);
            c_a = SDL_GameControllerGetButton(pad, SDL_CONTROLLER_BUTTON_A);
            c_b = SDL_GameControllerGetButton(pad, SDL_CONTROLLER_BUTTON_B);
            c_x = SDL_GameControllerGetButton(pad, SDL_CONTROLLER_BUTTON_X);
            c_y = SDL_GameControllerGetButton(pad, SDL_CONTROLLER_BUTTON_Y);
            c_start = SDL_GameControllerGetButton(pad, SDL_CONTROLLER_BUTTON_START);
        }

        int p_up = c_up && !prev_up; prev_up = c_up;
        int p_down = c_down && !prev_down; prev_down = c_down;
        int p_a = c_a && !prev_a; prev_a = c_a;
        int p_b = c_b && !prev_b; prev_b = c_b;
        int p_x = c_x && !prev_x; prev_x = c_x;
        int p_y = c_y && !prev_y; prev_y = c_y;
        int p_start = c_start && !prev_start; prev_start = c_start;

        audio_update();

        if (ui.toast_timer > 0) {
            ui.toast_timer--;
            if (ui.toast_timer == 0) ui.toast_msg = NULL;
        }

        if (ui.mode == SCREEN_TITLE) {
            if (p_up) { ui.title_cursor = (ui.title_cursor + 3) % 4; audio_play_click(); }
            else if (p_down) { ui.title_cursor = (ui.title_cursor + 1) % 4; audio_play_click(); }
            else if (p_a || p_start) {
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
            } else if (p_y) switch_locale(&story, &ui, qr_return_mode);
        } else if (ui.mode == SCREEN_GAMEPLAY) {
            const XboxStoryNode *n = story_node(&story, ui.node_id);
            if (p_start) { audio_play_click(); ui.mode = SCREEN_PAUSE; ui.pause_cursor = 0; }
            else if (p_b) ui.hide_ui = !ui.hide_ui;
            else if (p_x) {
                if (save_write(ui.locale, ui.node_id) == 0) { ui.has_save = 1; audio_play_confirm(); show_toast(&ui, "セーブしました", "已存档"); }
            } else if (p_y) switch_locale(&story, &ui, qr_return_mode);
            else if (n && !ui.hide_ui) {
                if (n->choice_count > 0 && ui.text_page + 1u >= ui.text_pages_total) {
                    int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                    if (p_up) { ui.choice_cursor = (ui.choice_cursor + cnt - 1) % cnt; audio_play_click(); }
                    else if (p_down) { ui.choice_cursor = (ui.choice_cursor + 1) % cnt; audio_play_click(); }
                    else if (p_a) {
                        uint16_t next_id = n->edges[ui.choice_cursor];
                        audio_play_confirm();
                        if (next_id < story.node_count) enter_gameplay(&story, &ui, next_id);
                    }
                } else if (p_a) {
                    if (ui.text_page + 1u < ui.text_pages_total) ui.text_page++;
                    else if (story_is_terminal(n) || n->edges[0] >= story.node_count) {
                        audio_play_confirm();
                        render_load_title();
                        audio_play_title_bgm();
                        qr_return_mode = SCREEN_TITLE;
                        ui.mode = SCREEN_QR;
                    } else enter_gameplay(&story, &ui, n->edges[0]);
                }
            } else if (ui.hide_ui && p_a) ui.hide_ui = 0;
        } else if (ui.mode == SCREEN_PAUSE) {
            if (p_b || p_start) ui.mode = SCREEN_GAMEPLAY;
            else if (p_up) { ui.pause_cursor = (ui.pause_cursor + 5) % 6; audio_play_click(); }
            else if (p_down) { ui.pause_cursor = (ui.pause_cursor + 1) % 6; audio_play_click(); }
            else if (p_a) {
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
            if (p_y) switch_locale(&story, &ui, qr_return_mode);
            else if (p_a || p_b || p_start) ui.mode = qr_return_mode;
        }

        render_frame(&story, &ui);
        ui.frame_counter++;
    }

    if (pad) SDL_GameControllerClose(pad);
    audio_shutdown();
    render_shutdown();
    story_free(&story);
    SDL_Quit();
    return 0;
}
