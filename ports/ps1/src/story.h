#ifndef MNADV_PS1_STORY_H
#define MNADV_PS1_STORY_H

#include <stdint.h>
#include <stdbool.h>

#define MNADV_LOCALE_JA 0
#define MNADV_LOCALE_ZH 1

#define MNADV_MAX_ACTORS  3
#define MNADV_MAX_CHOICES 4

#define PS1_ACTOR_FLAG_FLIP   0x01u
#define PS1_ACTOR_FLAG_DIMMED 0x02u
#define PS1_ACTOR_FLAG_FRONT  0x04u

typedef struct __attribute__((packed)) {
    int16_t char_id;
    int16_t center_x_px;
    int16_t bottom_y_px;
    uint8_t flags;
    uint8_t scale_pct; /* 0 or 100 = 1.0x; e.g. 84 = 0.84x */
} Ps1Actor;

typedef struct __attribute__((packed)) {
    int16_t bg_id;
    int16_t bgm_id;
    uint8_t actor_count;
    uint8_t choice_count;
    uint8_t flags;
    uint8_t reserved;
    Ps1Actor actors[MNADV_MAX_ACTORS];
    uint16_t edges[MNADV_MAX_CHOICES];
    uint32_t speaker_off;
    uint32_t text_off;
    uint32_t choice_off[MNADV_MAX_CHOICES];
    uint16_t speaker_len;
    uint16_t text_len;
    uint16_t choice_len[MNADV_MAX_CHOICES];
} Ps1StoryNode;

typedef struct {
    int loaded;
    int locale;
    uint32_t node_count;
    uint32_t bg_count;
    uint32_t char_count;
    uint32_t bgm_count;
    uint32_t idx_count;
    uint32_t nodes_cap;
    uint32_t pool_cap;
    Ps1StoryNode *nodes;
    uint16_t *glyph_pool;
} Ps1Story;

int story_load(Ps1Story *s, int locale);
void story_free(Ps1Story *s);
const Ps1StoryNode *story_node(const Ps1Story *s, uint32_t node_id);
const uint16_t *story_str(const Ps1Story *s, uint32_t off);
bool story_is_terminal(const Ps1StoryNode *n);

#endif
