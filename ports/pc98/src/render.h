#ifndef MNADV_PC98_RENDER_H
#define MNADV_PC98_RENDER_H

#include "story.h"

#define SCREEN_TITLE    0
#define SCREEN_GAMEPLAY 1
#define SCREEN_PAUSE    2
#define SCREEN_QR       3

typedef struct {
    int mode;
    int locale;
    int title_cursor;
    int pause_cursor;
    int choice_cursor;
    int hide_ui;
    u32 node_id;
    u32 text_page;
    u32 text_pages_total;
    const char *toast_msg;
    int toast_timer;
} Pc98UiState;

int render_init(void);
void render_shutdown(void);
void render_load_title(void);
void render_draw(Pc98Story *story, Pc98UiState *ui, const Pc98StoryNode *node);

#endif
