#ifndef MNADV_N64_STORY_H
#define MNADV_N64_STORY_H

#include <stdint.h>
#include <stdbool.h>

#define MNADV_LOCALE_JA 0
#define MNADV_LOCALE_ZH 1

#define MNADV_MAX_ACTORS  3
#define MNADV_MAX_CHOICES 4

#define N64_ACTOR_FLAG_FLIP   0x01u
#define N64_ACTOR_FLAG_DIMMED 0x02u
#define N64_ACTOR_FLAG_FRONT  0x04u
#define N64_ACTOR_FLAG_PROP   0x08u

typedef struct __attribute__((packed)) {
    int16_t char_id;
    int16_t center_x_px;
    int16_t bottom_y_px;
    uint8_t flags;
    uint8_t scale_pct;
} N64Actor;

typedef struct __attribute__((packed)) {
    int16_t bg_id;
    int16_t bgm_id;
    uint8_t actor_count;
    uint8_t choice_count;
    uint8_t flags;
    uint8_t reserved;
    N64Actor actors[MNADV_MAX_ACTORS];
    uint16_t edges[MNADV_MAX_CHOICES];
    uint32_t speaker_off;
    uint32_t text_off;
    uint32_t choice_off[MNADV_MAX_CHOICES];
    uint16_t speaker_len;
    uint16_t text_len;
    uint16_t choice_len[MNADV_MAX_CHOICES];
} N64StoryNode;

typedef struct {
    int loaded;
    int locale;
    uint32_t node_count;
    uint32_t bg_count;
    uint32_t char_count;
    uint32_t bgm_count;
    uint32_t glyph_count;
    N64StoryNode *nodes;
    uint16_t *glyph_pool;
} N64Story;

int story_load(N64Story *s, int locale);
void story_free(N64Story *s);
const N64StoryNode *story_node(const N64Story *s, uint32_t node_id);
const uint16_t *story_str(const N64Story *s, uint32_t off);
bool story_is_terminal(const N64StoryNode *n);

#endif
