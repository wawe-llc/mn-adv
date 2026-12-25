#ifndef MNADV_SNES_STORY_H
#define MNADV_SNES_STORY_H

#include <snes.h>
#include "story_meta.h"

#define SNES_MAX_CHOICES 4
#define SNES_TEXT_BUF_SIZE 512

typedef struct {
    u8 bg_id;
    u8 bgm_id;
    u8 sp_id;
    u8 choice_count;
    u8 flags;
    u8 choice_base;
    u16 tx_id;
    u16 edges[SNES_MAX_CHOICES];
} SnesNode;

void story_get_node(u16 node_id, SnesNode *out);
void story_unpack_str(u16 str_id, char *dst, u16 max_len);
void story_get_speaker(u8 sp_id, char *dst, u16 max_len);
void story_get_choice(u8 choice_base, u8 idx, char *dst, u16 max_len);

#endif
