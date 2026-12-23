#ifndef MNADV_NDS_RENDER_H
#define MNADV_NDS_RENDER_H

#include "story.h"

#define NDS_SCREEN_W 256
#define NDS_SCREEN_H 192

typedef enum {
    SCREEN_TITLE = 0,
    SCREEN_GAMEPLAY = 1,
    SCREEN_PAUSE = 2,
    SCREEN_STEAM_QR = 3
} NdsScreenMode;

/* Touch zone action IDs */
#define TOUCH_NONE        0
#define TOUCH_TITLE_0     10
#define TOUCH_TITLE_1     11
#define TOUCH_TITLE_2     12
#define TOUCH_TITLE_3     13
#define TOUCH_CHOICE_0    20
#define TOUCH_CHOICE_1    21
#define TOUCH_CHOICE_2    22
#define TOUCH_CHOICE_3    23
#define TOUCH_ACT_NEXT    30
#define TOUCH_ACT_HIDE    31
#define TOUCH_ACT_SAVE    32
#define TOUCH_ACT_LANG    33
#define TOUCH_ACT_MENU    34
#define TOUCH_PAUSE_0     40
#define TOUCH_PAUSE_1     41
#define TOUCH_PAUSE_2     42
#define TOUCH_PAUSE_3     43
#define TOUCH_PAUSE_4     44
#define TOUCH_PAUSE_5     45
#define TOUCH_QR_BACK     50
#define TOUCH_QR_LANG     51
#define TOUCH_UNHIDE      60

#define MNADV_MAX_TEXT_PAGES 8

typedef struct {
    NdsScreenMode mode;
    int locale;
    int title_cursor;
    int has_save;
    int pause_cursor;
    int choice_cursor;
    int hide_ui;
    uint32_t node_id;
    uint32_t text_page;
    uint32_t text_page_count;
    uint32_t page_starts[MNADV_MAX_TEXT_PAGES];
    uint32_t frame_counter;
    const char *toast_msg;
    int toast_timer;
} NdsUiState;

int render_init(void);
void render_shutdown(void);
void render_load_title(void);
void render_sync_scene(const NdsStory *story, NdsUiState *ui);
void render_rebuild_top(const NdsStory *story, const NdsUiState *ui);
void render_rebuild_sub(const NdsStory *story, NdsUiState *ui);
void render_present(void);
int render_hit_test(int tx, int ty);

#endif
