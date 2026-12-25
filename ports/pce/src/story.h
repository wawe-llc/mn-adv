#ifndef MNADV_PCE_STORY_H
#define MNADV_PCE_STORY_H

#include "pce_meta.h"

#define PCE_BANK_WINDOW ((const unsigned char *)0x6000)
#define PCE_MAX_CHOICES 4
#define PCE_TEXT_BUF_SIZE 384

typedef struct {
    unsigned char bg_id;
    unsigned char bgm_id;
    unsigned char sp_id;
    unsigned char choice_count;
    unsigned char flags;
    unsigned char choice_base;
    unsigned int tx_id;
    unsigned int edges[PCE_MAX_CHOICES];
} PceNode;

void __fastcall__ pce_set_bank(unsigned char bank);
void story_get_node(unsigned int node_id, PceNode *out);
void story_unpack_str(unsigned int str_id, char *dst, unsigned int max_len);
void story_get_speaker(unsigned char sp_id, char *dst, unsigned int max_len);
void story_get_scene(unsigned char bg_id, char *dst, unsigned int max_len);
void story_get_choice(unsigned char choice_base, unsigned char idx, char *dst, unsigned int max_len);

#endif
