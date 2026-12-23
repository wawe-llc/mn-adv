#ifndef MNADV_SATURN_AUDIO_H
#define MNADV_SATURN_AUDIO_H

void audio_init(void);
void audio_play_title_bgm(void);
void audio_play_story_bgm(int bgm_id);
void audio_stop_bgm(void);
void audio_play_click(void);
void audio_play_confirm(void);

#endif
