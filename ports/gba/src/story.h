#ifndef MNADV_GBA_STORY_H
#define MNADV_GBA_STORY_H

#include <stdint.h>
#include <stdbool.h>

#define MNADV_LOCALE_JA 0
#define MNADV_LOCALE_ZH 1

#define MNADV_MAX_ACTORS  3
#define MNADV_MAX_CHOICES 4
#define MNADV_MAX_PAGES   16

#define GBA_ACTOR_FLAG_FLIP   0x01u
#define GBA_ACTOR_FLAG_DIMMED 0x02u
#define GBA_ACTOR_FLAG_FRONT  0x04u
#define GBA_ACTOR_FLAG_PROP   0x08u

typedef struct __attribute__((packed)) {
    int16_t char_id;
    int16_t center_x_px;
    int16_t bottom_y_px;
    uint8_t flags;
    uint8_t scale_pct;
} GbaActor;

typedef struct __attribute__((packed)) {
    int16_t bg_id;
    int16_t bgm_id;
    uint8_t actor_count;
    uint8_t choice_count;
    uint8_t flags;
    uint8_t reserved;
    GbaActor actors[MNADV_MAX_ACTORS];
    uint16_t edges[MNADV_MAX_CHOICES];
    uint32_t speaker_off;
    uint16_t speaker_len;
    uint16_t text_len;
    uint32_t text_off;
    uint32_t choice_off[MNADV_MAX_CHOICES];
    uint16_t choice_len[MNADV_MAX_CHOICES];
} GbaStoryNode;

typedef struct {
    int loaded;
    int locale;
    uint32_t node_count;
    uint32_t bg_count;
    uint32_t char_count;
    uint32_t bgm_count;
    uint32_t cp_count;
    const GbaStoryNode *nodes;
    const uint16_t *cp_pool;
} GbaStory;

int story_load(GbaStory *s, int locale);
const GbaStoryNode *story_node(const GbaStory *s, uint32_t node_id);
const uint16_t *story_str(const GbaStory *s, uint32_t off);
bool story_is_terminal(const GbaStoryNode *n);

#endif
