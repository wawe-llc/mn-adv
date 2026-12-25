#include "mmc3.h"

#define MMC3_BANK_SEL  (*(volatile unsigned char *)0x8000)
#define MMC3_BANK_DATA (*(volatile unsigned char *)0x8001)
#define MMC3_MIRROR    (*(volatile unsigned char *)0xA000)
#define MMC3_PRG_RAM   (*(volatile unsigned char *)0xA001)
#define MMC3_IRQ_DIS   (*(volatile unsigned char *)0xE000)

void mmc3_init(void) {
    MMC3_IRQ_DIS = 0x00;
    MMC3_MIRROR = 0x01;  /* Horizontal mirroring */
    MMC3_PRG_RAM = 0x80; /* Enable $6000-$7FFF WRAM/SRAM (read/write) */

    /* Map 8 KB CHR-ROM 1:1 to PPU $0000-$1FFF */
    MMC3_BANK_SEL = 0; MMC3_BANK_DATA = 0;
    MMC3_BANK_SEL = 1; MMC3_BANK_DATA = 2;
    MMC3_BANK_SEL = 2; MMC3_BANK_DATA = 4;
    MMC3_BANK_SEL = 3; MMC3_BANK_DATA = 5;
    MMC3_BANK_SEL = 4; MMC3_BANK_DATA = 6;
    MMC3_BANK_SEL = 5; MMC3_BANK_DATA = 7;

    /* Initial PRG banks: R6 ($8000-$9FFF) = 0, R7 ($A000-$BFFF) = 1 */
    MMC3_BANK_SEL = 7; MMC3_BANK_DATA = 1;
    MMC3_BANK_SEL = 6; MMC3_BANK_DATA = 0;
}

void mmc3_set_bank(unsigned char bank) {
    MMC3_BANK_SEL = 6;
    MMC3_BANK_DATA = bank;
}
