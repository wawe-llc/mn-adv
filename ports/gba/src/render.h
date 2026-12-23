#ifndef MNADV_GBA_RENDER_H
#define MNADV_GBA_RENDER_H

#include "story.h"
#include <stdint.h>

typedef enum {
    SCREEN_TITLE = 0,
    SCREEN_GAMEPLAY = 1,
    SCREEN_PAUSE = 2,
    SCREEN_STEAM_QR = 3
} GbaScreenMode;

typedef struct {
    GbaScreenMode mode;
    int locale;
    int title_cursor;
    int has_save;
    int pause_cursor;
    int choice_cursor;
    int hide_ui;
    uint32_t node_id;
    uint16_t page_idx;
    uint16_t page_count;
    uint16_t page_starts[MNADV_MAX_PAGES];
    const char *toast_msg;
    int toast_timer;
} GbaUiState;

int render_init(void);
void render_load_title(void);
void render_sync_scene(const GbaStory *story, GbaUiState *ui);
void render_calc_pages(const GbaStory *story, GbaUiState *ui);
void render_compose(const GbaStory *story, const GbaUiState *ui);
void render_present_vblank(void);

#endif
