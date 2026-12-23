#include "input.h"
#include <x68k/iocs.h>

static uint32_t g_prev_mask = 0;

uint32_t input_poll_pressed(void) {
    uint32_t cur = 0;

    int g0 = _iocs_bitsns(0);
    int g2 = _iocs_bitsns(2);
    int g3 = _iocs_bitsns(3);
    int g4 = _iocs_bitsns(4);
    int g5 = _iocs_bitsns(5);
    int g6 = _iocs_bitsns(6);
    int g7 = _iocs_bitsns(7);

    if (g7 & (1 << 4)) cur |= BTN_UP;     /* 0x3C UP */
    if (g7 & (1 << 6)) cur |= BTN_DOWN;   /* 0x3E DOWN */
    if (g7 & (1 << 3)) cur |= BTN_LEFT;   /* 0x3B LEFT */
    if (g7 & (1 << 5)) cur |= BTN_RIGHT;  /* 0x3D RIGHT */

    if ((g5 & (1 << 2)) || (g3 & (1 << 5)) || (g6 & (1 << 5))) {
        cur |= BTN_A; /* Z, RETURN, SPACE */
    }
    if (g5 & (1 << 3)) cur |= BTN_B;      /* X */
    if (g3 & (1 << 7)) cur |= BTN_SAVE;   /* S */
    if ((g4 & (1 << 6)) || (g2 & (1 << 6))) {
        cur |= BTN_LANG; /* L, Y */
    }
    if (g0 & (1 << 1)) cur |= BTN_START;  /* ESC */

    /* Joystick port 0 (active-low bits) */
    int joy = _iocs_joyget(0);
    uint8_t j = (uint8_t)(~joy);
    if (j & 0x01u) cur |= BTN_UP;
    if (j & 0x02u) cur |= BTN_DOWN;
    if (j & 0x04u) cur |= BTN_LEFT;
    if (j & 0x08u) cur |= BTN_RIGHT;
    if (j & 0x20u) cur |= BTN_A;
    if (j & 0x40u) cur |= BTN_B;

    uint32_t pressed = cur & ~g_prev_mask;
    g_prev_mask = cur;
    return pressed;
}
