#ifndef MNADV_PCFX_RENDER_H
#define MNADV_PCFX_RENDER_H

#include "story.h"

typedef enum {
    SCREEN_TITLE = 0,
    SCREEN_GAMEPLAY = 1,
    SCREEN_PAUSE = 2,
    SCREEN_STEAM_QR = 3
} PcfxScreenMode;

#define MNADV_MAX_PAGES 8

typedef struct {
    PcfxScreenMode mode;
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
    int page_idx;
    int page_count;
    uint16_t page_starts[MNADV_MAX_PAGES + 1];
} PcfxUiState;

void render_init_video(void);
int render_init_assets(void);
void render_load_title(void);
void render_sync_scene(const PcfxStory *story, const PcfxUiState *ui);
void render_compute_pages(const PcfxStory *story, PcfxUiState *ui);
void render_present(const PcfxStory *story, const PcfxUiState *ui);

#endif
