#ifndef MNADV_PS2_RENDER_H
#define MNADV_PS2_RENDER_H

#include "story.h"
#include <stdint.h>

#define PS2_SCREEN_W 640
#define PS2_SCREEN_H 448

typedef enum {
    SCREEN_TITLE = 0,
    SCREEN_GAMEPLAY = 1,
    SCREEN_PAUSE = 2,
    SCREEN_STEAM_QR = 3
} Ps2ScreenMode;

typedef struct {
    Ps2ScreenMode mode;
    int locale;
    int title_cursor;
    int has_save;
    int pause_cursor;
    int choice_cursor;
    int hide_ui;
    uint32_t node_id;
    uint32_t frame_counter;
    const char *toast_msg;
    int toast_timer;
} Ps2UiState;

int render_init(void);
void render_shutdown(void);
void render_load_title(void);
void render_sync_scene(const Ps2Story *story, const Ps2UiState *ui);
void render_rebuild_ui(const Ps2Story *story, const Ps2UiState *ui);
void render_frame(const Ps2Story *story, const Ps2UiState *ui);

#endif
