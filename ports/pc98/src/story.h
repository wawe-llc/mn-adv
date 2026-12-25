#ifndef MNADV_PC98_STORY_H
#define MNADV_PC98_STORY_H

#include <stdio.h>

#define MNADV_LOCALE_JA 0
#define MNADV_LOCALE_ZH 1
#define MNADV_MAX_CHOICES 4
#define PC98_MAX_STR 256

typedef unsigned char  u8;
typedef unsigned short u16;
typedef unsigned long  u32;
typedef signed short   s16;

typedef struct {
    s16 bg_id;
    s16 bgm_id;
    u8 actor_count;
    u8 choice_count;
    u8 flags;
    u16 edges[MNADV_MAX_CHOICES];
    u32 speaker_off;
    u32 speaker_len;
    u32 text_off;
    u32 text_len;
    u32 choice_off[MNADV_MAX_CHOICES];
    u32 choice_len[MNADV_MAX_CHOICES];
} Pc98StoryNode;

typedef struct {
    int loaded;
    int locale;
    FILE *fp;
    u32 node_count;
    u32 pool_base_off;
    u32 cp_count;
} Pc98Story;

FILE *pc98_open_data(const char *rel_path);
int story_load(Pc98Story *s, int locale);
void story_close(Pc98Story *s);
int story_read_node(Pc98Story *s, u32 node_id, Pc98StoryNode *out);
u32 story_read_str(Pc98Story *s, u32 off, u32 len, u32 *dst, u32 max_len);

#endif
