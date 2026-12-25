#ifndef MNADV_APPLE2_STORY_H
#define MNADV_APPLE2_STORY_H

#define A2_MAX_CHOICES 4
#define A2_TEXT_BUF    256

typedef struct {
    unsigned char bg_id;
    unsigned char bgm_id;
    unsigned char sp_id;
    unsigned char choice_count;
    unsigned char flags;
    unsigned char choice_base;
    unsigned int tx_id;
    unsigned int edges[A2_MAX_CHOICES];
} A2Node;

typedef struct {
    unsigned int node_count;
    unsigned int str_count;
    unsigned char speaker_count;
    unsigned char scene_count;
    unsigned int choice_count;
    unsigned long dte_off;
    unsigned long sp_off;
    unsigned long scene_off;
    unsigned long choice_off;
    unsigned long nodes_off;
    unsigned long strtab_off;
    unsigned long pool_off;
} A2StoryMeta;

int story_open(void);
void story_close(void);
const A2StoryMeta *story_meta(void);
int story_get_node(unsigned int node_id, A2Node *out);
void story_unpack_str(unsigned int str_id, char *dst, unsigned int max_len);
void story_get_speaker(unsigned char sp_id, char *dst, unsigned int max_len);
void story_get_scene(unsigned char bg_id, char *dst, unsigned int max_len);
void story_get_choice(unsigned char choice_base, unsigned char idx, char *dst, unsigned int max_len);

#endif
