#ifndef MNADV_VITA_STORY_H
#define MNADV_VITA_STORY_H

#include <stdbool.h>
#include <stdint.h>

#define MNADV_LOCALE_JA 0
#define MNADV_LOCALE_ZH 1

#define MNADV_MAX_ACTORS  3
#define MNADV_MAX_CHOICES 4

#define VITA_ACTOR_FLAG_FLIP   0x01u
#define VITA_ACTOR_FLAG_DIMMED 0x02u
#define VITA_ACTOR_FLAG_FRONT  0x04u

typedef struct __attribute__((packed)) {
    int16_t char_id;
    int16_t center_x_px;
    int16_t bottom_y_px;
    uint8_t flags;
    uint8_t scale_pct;
} VitaActor;

typedef struct __attribute__((packed)) {
    int16_t bg_id;
    int16_t bgm_id;
    uint8_t actor_count;
    uint8_t choice_count;
    uint8_t flags;
    uint8_t reserved;
    VitaActor actors[MNADV_MAX_ACTORS];
    uint16_t edges[MNADV_MAX_CHOICES];
    uint32_t speaker_off;
    uint32_t speaker_len;
    uint32_t text_off;
    uint32_t text_len;
    uint32_t choice_off[MNADV_MAX_CHOICES];
    uint32_t choice_len[MNADV_MAX_CHOICES];
} VitaStoryNode;

typedef struct {
    int loaded;
    int locale;
    uint32_t node_count;
    uint32_t bg_count;
    uint32_t char_count;
    uint32_t bgm_count;
    uint32_t cp_count;
    VitaStoryNode *nodes;
    uint32_t *cp_pool;
} VitaStory;

int story_load(VitaStory *s, int locale);
void story_free(VitaStory *s);
const VitaStoryNode *story_node(const VitaStory *s, uint32_t node_id);
const uint32_t *story_str(const VitaStory *s, uint32_t off);
bool story_is_terminal(const VitaStoryNode *n);

#endif
