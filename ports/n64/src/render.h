#ifndef MNADV_N64_RENDER_H
#define MNADV_N64_RENDER_H

#include "story.h"
#include <stdint.h>

#define MNADV_MAX_PAGES 12

typedef enum {
    SCREEN_TITLE = 0,
    SCREEN_GAMEPLAY = 1,
    SCREEN_PAUSE = 2,
    SCREEN_STEAM_QR = 3
} N64ScreenMode;

typedef struct {
    N64ScreenMode mode;
    N64ScreenMode return_mode;
    int locale;
    int title_cursor;
    int has_save;
    int pause_cursor;
    int choice_cursor;
    int hide_ui;
    uint32_t node_id;
    int page_index;
    int page_count;
    uint16_t page_starts[MNADV_MAX_PAGES];
    const char *toast_msg;
    int toast_timer;
} N64UiState;

int render_init(void);
void render_shutdown(void);
void render_load_title(void);
void render_sync_scene(const N64Story *story, N64UiState *ui);
void render_update_pagination(const N64Story *story, N64UiState *ui);
void render_rebuild_ui(const N64Story *story, const N64UiState *ui);
void render_frame(const N64UiState *ui);

#endif
