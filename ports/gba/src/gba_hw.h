#ifndef GBA_HW_H
#define GBA_HW_H

#include <stdint.h>

#define REG_DISPCNT    (*(volatile uint16_t *)0x04000000)
#define REG_DISPSTAT   (*(volatile uint16_t *)0x04000004)
#define REG_VCOUNT     (*(volatile uint16_t *)0x04000006)

#define REG_BG2CNT     (*(volatile uint16_t *)0x0400000C)
#define REG_BG2PA      (*(volatile int16_t  *)0x04000020)
#define REG_BG2PB      (*(volatile int16_t  *)0x04000022)
#define REG_BG2PC      (*(volatile int16_t  *)0x04000024)
#define REG_BG2PD      (*(volatile int16_t  *)0x04000026)

#define REG_SOUNDCNT_L (*(volatile uint16_t *)0x04000080)
#define REG_SOUNDCNT_H (*(volatile uint16_t *)0x04000082)
#define REG_SOUNDCNT_X (*(volatile uint16_t *)0x04000084)
#define REG_FIFO_A     0x040000A0u

#define REG_DMA1SAD    (*(volatile uint32_t *)0x040000BC)
#define REG_DMA1DAD    (*(volatile uint32_t *)0x040000C0)
#define REG_DMA1CNT    (*(volatile uint32_t *)0x040000C4)

#define REG_DMA3SAD    (*(volatile uint32_t *)0x040000D4)
#define REG_DMA3DAD    (*(volatile uint32_t *)0x040000D8)
#define REG_DMA3CNT    (*(volatile uint32_t *)0x040000DC)

#define REG_TM0CNT_L   (*(volatile uint16_t *)0x04000100)
#define REG_TM0CNT_H   (*(volatile uint16_t *)0x04000102)

#define REG_KEYINPUT   (*(volatile uint16_t *)0x04000130)

#define REG_IE         (*(volatile uint16_t *)0x04000200)
#define REG_IF         (*(volatile uint16_t *)0x04000202)
#define REG_WAITCNT    (*(volatile uint16_t *)0x04000204)
#define REG_IME        (*(volatile uint16_t *)0x04000208)
#define REG_IFBIOS     (*(volatile uint16_t *)0x03007FF8)

#define GBA_VRAM       ((volatile uint16_t *)0x06000000)
#define GBA_SRAM       ((volatile uint8_t  *)0x0E000000)

#define DISPCNT_MODE_3 0x0003u
#define DISPCNT_BG2    0x0400u

#define DISPSTAT_VBLANK_IRQ 0x0008u
#define IRQ_VBLANK          0x0001u

#define KEY_A      0x0001u
#define KEY_B      0x0002u
#define KEY_SELECT 0x0004u
#define KEY_START  0x0008u
#define KEY_RIGHT  0x0010u
#define KEY_LEFT   0x0020u
#define KEY_UP     0x0040u
#define KEY_DOWN   0x0080u
#define KEY_R      0x0100u
#define KEY_L      0x0200u

#define DMA_ENABLE       0x80000000u
#define DMA_REPEAT       0x02000000u
#define DMA_32BIT        0x04000000u
#define DMA_16BIT        0x00000000u
#define DMA_SPECIAL      0x30000000u
#define DMA_DST_FIXED    0x00400000u
#define DMA_SRC_INC      0x00000000u

#define GBA_W 240
#define GBA_H 160

#define RGB5(r, g, b) ((uint16_t)(((r) & 31) | (((g) & 31) << 5) | (((b) & 31) << 10)))

#define EWRAM_BSS __attribute__((section(".bss")))
#define IWRAM_CODE __attribute__((section(".iwram"), target("arm")))
#define IWRAM_DATA __attribute__((section(".sbss")))

extern const uint8_t __rom_end[];
void gba_vblank_intr_wait(void);

#endif
