#ifndef MNADV_SNES_RENDER_H
#define MNADV_SNES_RENDER_H

#include "story.h"

#define SCREEN_TITLE    0
#define SCREEN_GAMEPLAY 1
#define SCREEN_PAUSE    2
#define SCREEN_INFO     3

typedef struct {
    u8 mode;
    u8 title_cursor;
    u8 pause_cursor;
    u8 choice_cursor;
    u8 hide_ui;
    u8 dirty;
    u16 node_id;
    u16 page_idx;
    u16 page_count;
    u16 toast_timer;
    const char *toast_msg;
} SnesUiState;

void render_init(void);
void render_load_bg(u8 bg_id);
void render_draw(SnesUiState *ui, const SnesNode *node);

#endif
