#ifndef MNADV_PC88_AUDIO_H
#define MNADV_PC88_AUDIO_H

void audio_init(void);
void audio_play_title_bgm(void);
void audio_play_story_bgm(unsigned char bgm_id);
void audio_play_click(void);
void audio_play_confirm(void);
void audio_update(void);

#endif
