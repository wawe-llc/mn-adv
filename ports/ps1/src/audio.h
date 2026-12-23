#ifndef MNADV_PS1_AUDIO_H
#define MNADV_PS1_AUDIO_H

void audio_init(void);
void audio_play_title_bgm(void);
void audio_play_story_bgm(int bgm_id);
void audio_stop_bgm(void);
void audio_play_click(void);
void audio_play_confirm(void);
void audio_poll(void);

void audio_suspend_cdda(void);
void audio_resume_cdda(void);

#endif
