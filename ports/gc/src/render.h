#ifndef MNADV_GC_RENDER_H
#define MNADV_GC_RENDER_H

#include "story.h"
#include <stdint.h>

typedef enum {
    SCREEN_TITLE = 0,
    SCREEN_GAMEPLAY = 1,
    SCREEN_PAUSE = 2,
    SCREEN_STEAM_QR = 3
} GcScreenMode;

typedef struct {
    GcScreenMode mode;
    int locale;
    int title_cursor;
    int has_save;
    int pause_cursor;
    int choice_cursor;
    int hide_ui;
    uint32_t node_id;
    uint32_t text_page;
    uint32_t text_pages_total;
    uint32_t frame_counter;
    const char *toast_msg;
    int toast_timer;
} GcUiState;

int render_init(void);
void render_shutdown(void);
void render_load_title(void);
void render_sync_scene(const GcStory *story, const GcUiState *ui);
uint32_t render_count_text_pages(const GcStory *story, uint32_t node_id);
void render_rebuild_ui(const GcStory *story, GcUiState *ui);
void render_frame(const GcStory *story, const GcUiState *ui);

#endif
