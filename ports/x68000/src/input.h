#ifndef MNADV_X68K_INPUT_H
#define MNADV_X68K_INPUT_H

#include <stdint.h>

#define BTN_UP     0x0001u
#define BTN_DOWN   0x0002u
#define BTN_LEFT   0x0004u
#define BTN_RIGHT  0x0008u
#define BTN_A      0x0010u /* Z / Enter / Space / Joy1 */
#define BTN_B      0x0020u /* X / Joy2 */
#define BTN_SAVE   0x0040u /* S */
#define BTN_LANG   0x0080u /* L / Y */
#define BTN_START  0x0100u /* ESC */

uint32_t input_poll_pressed(void);

#endif
