#ifndef MNADV_PS1_RENDER_H
#define MNADV_PS1_RENDER_H

#include "story.h"
#include <stdint.h>

typedef enum {
    SCREEN_TITLE = 0,
    SCREEN_GAMEPLAY = 1,
    SCREEN_PAUSE = 2,
    SCREEN_STEAM_QR = 3
} Ps1ScreenMode;

#define MNADV_MAX_PAGES 8

typedef struct {
    Ps1ScreenMode mode;
    int locale;
    int title_cursor;
    int has_save;
    int pause_cursor;
    int choice_cursor;
    int hide_ui;
    uint32_t node_id;
    int page_idx;
    int page_count;
    uint16_t page_starts[MNADV_MAX_PAGES + 1];
    uint32_t frame_counter;
    const char *toast_msg;
    int toast_timer;
} Ps1UiState;

void render_init_gpu(void);
int render_init(void);
void render_shutdown(void);
void render_load_title(void);
void render_sync_scene(const Ps1Story *story, const Ps1UiState *ui);
void render_compute_pages(const Ps1Story *story, Ps1UiState *ui);
void render_rebuild_ui(const Ps1Story *story, const Ps1UiState *ui);
void render_frame(const Ps1Story *story, const Ps1UiState *ui);

#endif
