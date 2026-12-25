#ifndef MNADV_NES_STORY_H
#define MNADV_NES_STORY_H

#include "nes_meta.h"

#define NES_BANK_WINDOW ((const unsigned char *)0x8000)
#define NES_MAX_CHOICES 4
#define NES_TEXT_BUF_SIZE 384

typedef struct {
    unsigned char bg_id;
    unsigned char bgm_id;
    unsigned char sp_id;
    unsigned char choice_count;
    unsigned char flags;
    unsigned char choice_base;
    unsigned int tx_id;
    unsigned int edges[NES_MAX_CHOICES];
} NesNode;

void story_get_node(unsigned int node_id, NesNode *out);
void story_unpack_str(unsigned int str_id, char *dst, unsigned int max_len);
void story_get_speaker(unsigned char sp_id, char *dst, unsigned int max_len);
void story_get_scene(unsigned char bg_id, char *dst, unsigned int max_len);
void story_get_choice(unsigned char choice_base, unsigned char idx, char *dst, unsigned int max_len);

#endif
