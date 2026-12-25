#ifndef MNADV_SWITCH_STORY_H
#define MNADV_SWITCH_STORY_H

#include <stdbool.h>
#include <stdint.h>

#define MNADV_LOCALE_JA 0
#define MNADV_LOCALE_ZH 1

#define MNADV_MAX_ACTORS  3
#define MNADV_MAX_CHOICES 4

#define NX_ACTOR_FLAG_FLIP   0x01u
#define NX_ACTOR_FLAG_DIMMED 0x02u

typedef struct {
    int16_t char_id;
    int16_t center_x_px;
    int16_t bottom_y_px;
    uint8_t flags;
    uint8_t scale_pct;
} NxActor;

typedef struct {
    int16_t bg_id;
    int16_t bgm_id;
    uint8_t actor_count;
    uint8_t choice_count;
    uint8_t flags;
    uint8_t reserved;
    NxActor actors[MNADV_MAX_ACTORS];
    uint16_t edges[MNADV_MAX_CHOICES];
    uint32_t speaker_off;
    uint32_t speaker_len;
    uint32_t text_off;
    uint32_t text_len;
    uint32_t choice_off[MNADV_MAX_CHOICES];
    uint32_t choice_len[MNADV_MAX_CHOICES];
} NxStoryNode;

typedef struct {
    int loaded;
    int locale;
    uint32_t node_count;
    uint32_t bg_count;
    uint32_t char_count;
    uint32_t bgm_count;
    uint32_t cp_count;
    NxStoryNode *nodes;
    uint32_t *cp_pool;
} NxStory;

int story_load(NxStory *s, int locale);
void story_free(NxStory *s);
const NxStoryNode *story_node(const NxStory *s, uint32_t node_id);
const uint32_t *story_str(const NxStory *s, uint32_t off);
bool story_is_terminal(const NxStoryNode *n);

#endif
