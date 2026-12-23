#ifndef MNADV_X68K_RENDER_H
#define MNADV_X68K_RENDER_H

#include "story.h"

typedef enum {
    SCREEN_TITLE = 0,
    SCREEN_GAMEPLAY,
    SCREEN_PAUSE,
    SCREEN_STEAM_QR
} Mc2ScreenMode;

typedef struct {
    Mc2ScreenMode mode;
    int locale;
    int title_cursor;
    int has_save;
    int pause_cursor;
    int choice_cursor;
    int hide_ui;
    uint32_t node_id;
    const char *toast_msg;
    int toast_timer;
} MnadvUiState;

int render_init(void);
void render_shutdown(void);
void render_load_title(void);
void render_sync_scene(const MnadvStory *story, const MnadvUiState *ui);
void render_draw_frame(const MnadvStory *story, const MnadvUiState *ui);

#endif
