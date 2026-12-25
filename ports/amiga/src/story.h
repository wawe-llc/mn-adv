#ifndef MNADV_AMIGA_STORY_H
#define MNADV_AMIGA_STORY_H

#include <stdint.h>
#include <stdio.h>

#define MNADV_LOCALE_JA 0
#define MNADV_LOCALE_ZH 1
#define MNADV_MAX_ACTORS 3
#define MNADV_MAX_CHOICES 4

#define AMIGA_ACTOR_FLAG_FLIP   0x01u

typedef struct {
    int16_t char_id;
    int16_t center_x_px;
    int16_t bottom_y_px;
    uint8_t flags;
    uint8_t scale_pct;
} AmigaActor;

typedef struct {
    int16_t bg_id;
    int16_t bgm_id;
    uint8_t actor_count;
    uint8_t choice_count;
    uint8_t flags;
    uint8_t reserved;
    AmigaActor actors[MNADV_MAX_ACTORS];
    uint16_t edges[MNADV_MAX_CHOICES];
    uint32_t speaker_off;
    uint32_t speaker_len;
    uint32_t text_off;
    uint32_t text_len;
    uint32_t choice_off[MNADV_MAX_CHOICES];
    uint32_t choice_len[MNADV_MAX_CHOICES];
} AmigaStoryNode;

typedef struct {
    int loaded;
    int locale;
    uint32_t node_count;
    uint32_t cp_count;
    AmigaStoryNode *nodes;
    uint32_t *cp_pool;
} AmigaStory;

FILE *amiga_open_data(const char *rel_path);
int story_load(AmigaStory *s, int locale);
void story_free(AmigaStory *s);
const AmigaStoryNode *story_node(const AmigaStory *s, uint32_t node_id);
const uint32_t *story_str(const AmigaStory *s, uint32_t off);

#endif
