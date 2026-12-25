#ifndef MNADV_AMIGA_RENDER_H
#define MNADV_AMIGA_RENDER_H

#include "story.h"
#include <intuition/intuition.h>

typedef enum {
    SCREEN_TITLE = 0,
    SCREEN_GAMEPLAY = 1,
    SCREEN_PAUSE = 2,
    SCREEN_QR = 3
} AmigaScreenMode;

typedef struct {
    AmigaScreenMode mode;
    int locale;
    int title_cursor;
    int pause_cursor;
    int choice_cursor;
    int hide_ui;
    uint32_t node_id;
    uint32_t text_page;
    uint32_t text_pages_total;
    const char *toast_msg;
    int toast_timer;
} AmigaUiState;

int render_init(void);
void render_shutdown(void);
struct Window *render_window(void);
void render_load_title(void);
void render_sync_scene(const AmigaStory *story, const AmigaUiState *ui);
uint32_t render_count_text_pages(const AmigaStory *story, uint32_t node_id);
void render_frame(const AmigaStory *story, AmigaUiState *ui);

#endif
