#ifndef MNADV_PC88_RENDER_H
#define MNADV_PC88_RENDER_H

#include "pc88_story.h"

#define SCREEN_TITLE    0
#define SCREEN_GAMEPLAY 1
#define SCREEN_PAUSE    2
#define SCREEN_QR       3

#define PC88_TEXT_BUF 256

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
} Pc88UiState;

void story_get_node(unsigned int node_id, Pc88Node *out);
void story_unpack_str(unsigned int str_id, char *dst, unsigned int max_len);
void story_get_speaker(unsigned char sp_id, char *dst, unsigned int max_len);
void story_get_scene(unsigned char bg_id, char *dst, unsigned int max_len);
void story_get_choice(unsigned char choice_base, unsigned char idx, char *dst, unsigned int max_len);

void render_init(void);
void render_draw(Pc88UiState *ui, const Pc88Node *node);

#endif
