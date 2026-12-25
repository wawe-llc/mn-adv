#include <apple2.h>
#include "audio.h"

/* Apple IIe speaker soft-switch toggle ($C030) */
static void speaker_tone(unsigned char period, unsigned char cycles) {
    unsigned char i, j;
    volatile unsigned char dummy;
    for (i = 0; i < cycles; i++) {
        dummy = *(volatile unsigned char *)0xC030u;
        for (j = 0; j < period; j++) {}
    }
    (void)dummy;
}

void audio_init(void) {
}

void audio_play_click(void) {
    speaker_tone(18, 12);
}

void audio_play_confirm(void) {
    speaker_tone(24, 18);
    speaker_tone(14, 18);
}
