#ifndef MNADV_PSP_RENDER_H
#define MNADV_PSP_RENDER_H

#include "story.h"
#include <stdint.h>

typedef enum {
    SCREEN_TITLE = 0,
    SCREEN_GAMEPLAY = 1,
    SCREEN_PAUSE = 2,
    SCREEN_STEAM_QR = 3
} PspScreenMode;

typedef struct {
    PspScreenMode mode;
    int locale;
    int title_cursor;
    int has_save;
    int pause_cursor;
    int choice_cursor;
    int hide_ui;
    uint32_t node_id;
    int text_page;
    int text_pages;
    uint32_t frame_counter;
    const char *toast_msg;
    int toast_timer;
} PspUiState;

int render_init(void);
void render_shutdown(void);
void render_load_title(void);
void render_sync_scene(const PspStory *story, const PspUiState *ui);
void render_rebuild_ui(const PspStory *story, PspUiState *ui);
void render_frame(const PspStory *story, const PspUiState *ui);

#endif
