#ifndef MNADV_MD_AUDIO_H
#define MNADV_MD_AUDIO_H

#include <genesis.h>

void audio_init(void);
void audio_update(void);
void audio_play_title_bgm(void);
void audio_play_story_bgm(s16 bgm_id);
void audio_play_click(void);
void audio_play_confirm(void);

#endif
