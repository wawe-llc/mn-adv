#ifndef MNADV_MSX_STORY_H
#define MNADV_MSX_STORY_H

#define MSX_MAX_CHOICES 4
#define MSX_TEXT_BUF    256
#define MSX_QR_MAX_BYTES 128

typedef struct {
    unsigned char bg_id;
    unsigned char bgm_id;
    unsigned char sp_id;
    unsigned char choice_count;
    unsigned char flags;
    unsigned char choice_base;
    unsigned int tx_id;
    unsigned int edges[MSX_MAX_CHOICES];
} MsxNode;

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
} MsxStoryMeta;

int story_open(void);
void story_close(void);
const MsxStoryMeta *story_meta(void);
int story_get_node(unsigned int node_id, MsxNode *out);
void story_unpack_str(unsigned int str_id, char *dst, unsigned int max_len);
void story_get_speaker(unsigned char sp_id, char *dst, unsigned int max_len);
void story_get_scene(unsigned char bg_id, char *dst, unsigned int max_len);
void story_get_choice(unsigned char choice_base, unsigned char idx, char *dst, unsigned int max_len);
int story_load_qr(unsigned char *out_size, unsigned char *out_bits, unsigned int max_bytes);

#endif
