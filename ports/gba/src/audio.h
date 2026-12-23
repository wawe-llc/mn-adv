#ifndef MNADV_GBA_AUDIO_H
#define MNADV_GBA_AUDIO_H

#include <stdint.h>

#define GBA_AUDIO_SAMPLES_PER_FRAME 224
#define GBA_TM0_RELOAD ((uint16_t)(65536u - 1254u))

void audio_init(void);
void audio_play_title_bgm(void);
void audio_play_story_bgm(int bgm_id);
void audio_stop_bgm(void);
void audio_play_click(void);
void audio_play_confirm(void);

/* Called from VBlank IRQ handler (time-critical) and main loop */
void audio_vblank_dma_swap(void);
void audio_mix_next_frame(void);

#endif
