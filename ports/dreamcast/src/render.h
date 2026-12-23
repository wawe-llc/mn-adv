#ifndef MNADV_DC_RENDER_H
#define MNADV_DC_RENDER_H

#include "story.h"
#include <stdint.h>

typedef enum {
    SCREEN_TITLE = 0,
    SCREEN_GAMEPLAY = 1,
    SCREEN_PAUSE = 2,
    SCREEN_STEAM_QR = 3
} DcScreenMode;

typedef struct {
    DcScreenMode mode;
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
} DcUiState;

int render_init(void);
void render_shutdown(void);
void render_load_title(void);
void render_sync_scene(const DcStory *story, const DcUiState *ui);
void render_rebuild_ui(const DcStory *story, const DcUiState *ui);
void render_frame(const DcStory *story, const DcUiState *ui);

#endif
