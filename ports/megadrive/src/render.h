#ifndef MNADV_MD_RENDER_H
#define MNADV_MD_RENDER_H

#include "assets.h"

typedef enum {
    SCREEN_TITLE = 0,
    SCREEN_GAMEPLAY = 1,
    SCREEN_PAUSE = 2,
    SCREEN_QR = 3
} MdScreenMode;

typedef struct {
    MdScreenMode mode;
    u8 locale;
    u8 title_cursor;
    u8 pause_cursor;
    u8 choice_cursor;
    u8 hide_ui;
    u8 has_save;
    u8 dirty;
    u16 node_id;
    u16 text_page;
    u16 text_pages_total;
    u16 toast_timer;
    const u16 *toast_glyphs;
    u16 toast_len;
} MdUiState;

void render_init(void);
void render_load_title(void);
void render_sync_scene(const MdUiState *ui);
const MdStoryNode *md_get_node(u8 locale, u16 node_id);
u16 md_node_count(u8 locale);
u16 render_count_pages(u8 locale, u16 node_id);
void render_draw(MdUiState *ui);

#endif
