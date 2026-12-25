#ifndef MNADV_NES_RENDER_H
#define MNADV_NES_RENDER_H

#include "story.h"

#define SCREEN_TITLE    0
#define SCREEN_GAMEPLAY 1
#define SCREEN_PAUSE    2
#define SCREEN_INFO     3

typedef struct {
    unsigned char mode;
    unsigned char title_cursor;
    unsigned char pause_cursor;
    unsigned char choice_cursor;
    unsigned char hide_ui;
    unsigned char dirty;
    unsigned int node_id;
    unsigned int page_idx;
    unsigned int page_count;
    unsigned char toast_timer;
    const char *toast_msg;
} NesUiState;

void render_init(void);
void render_draw(NesUiState *ui, const NesNode *node);

#endif
