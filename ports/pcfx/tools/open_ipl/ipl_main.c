/*
 * Clean-room MIT-licensed V810 IPL Loader for NEC PC-FX
 */
#include <eris/types.h>
#include <eris/low/scsi.h>
#include <eris/king.h>
#include <eris/tetsu.h>

extern void ipl_jump_exec(u32 exec_addr) __attribute__((noreturn));

typedef struct __attribute__((packed)) {
    char title[0x20];
    u32  load_lba;
    u32  load_sectors;
    u32  load_addr;
    u32  exec_addr;
} PcfxBootSector;

static inline void out16(u32 port, u16 val) {
    asm volatile("out.h %0, 0[%1]" :: "r"(val), "r"(port));
}

static inline u16 in16(u32 port) {
    u16 val;
    asm volatile("in.h 0[%1], %0" : "=r"(val) : "r"(port));
    return val;
}

static void spin_delay(u32 count) {
    volatile u32 i;
    for (i = 0; i < count; i++) asm volatile("nop");
}

static void halt_error(u16 c0) {
    u16 microprog[16];
    int i;
    for (i = 0; i < 16; i++) microprog[i] = KING_CODE_NOP;
    microprog[0] = KING_CODE_BG0_CG_0;
    eris_king_init();
    eris_tetsu_init();
    eris_tetsu_set_priorities(0, 0, 1, 0, 0, 0, 0);
    eris_tetsu_set_king_palette(0, 0, 0, 0);
    eris_king_set_bg_prio(KING_BGPRIO_3, KING_BGPRIO_HIDE, KING_BGPRIO_HIDE, KING_BGPRIO_HIDE, 0);
    eris_king_set_bg_mode(KING_BGMODE_4_PAL, 0, 0, 0);
    eris_king_set_kram_pages(0, 0, 0, 0);
    eris_king_disable_microprogram();
    eris_king_write_microprogram(microprog, 0, 16);
    eris_king_enable_microprogram();
    eris_tetsu_set_palette(0, c0);
    eris_tetsu_set_video_mode(TETSU_LINES_262, 0, TETSU_DOTCLOCK_5MHz,
                              TETSU_COLORS_16, TETSU_COLORS_16,
                              0, 0, 1, 0, 0, 0, 0);
    eris_king_set_bat_cg_addr(KING_BG0, 0, 0);
    eris_king_set_scroll(KING_BG0, 0, 0);
    eris_king_set_bg_size(KING_BG0, KING_BGSIZE_256, KING_BGSIZE_256, KING_BGSIZE_256, KING_BGSIZE_256);
    eris_king_set_kram_write(0, 1);
    for (i = 0; i < 0x1E00; i++) eris_king_kram_write(0);
    for (;;) asm volatile("halt");
}

static void scsi_send_cmd(const u8 *cdb, int len) {
    int i;
    out16(0x600, 3); out16(0x604, 0);
    out16(0x600, 0); out16(0x604, 0x84);
    spin_delay(0x4000);
    out16(0x600, 1); out16(0x604, 1);
    spin_delay(0x4000);
    out16(0x600, 1); out16(0x604, 5);
    spin_delay(0x4000);
    while (eris_low_scsi_get_phase() == SCSI_LOW_PHASE_BUS_FREE) {}
    spin_delay(0x4000);
    out16(0x600, 1); out16(0x604, 0);
    spin_delay(0x4000);
    while (eris_low_scsi_get_phase() != SCSI_LOW_PHASE_COMMAND) {}
    out16(0x600, 3); out16(0x604, 2);
    while ((in16(0x602) & 0x20) == 0) {}
    for (i = 0; eris_low_scsi_get_phase() == SCSI_LOW_PHASE_COMMAND; i++) {
        u8 b = (i < len) ? cdb[i] : 0;
        out16(0x600, 0); out16(0x604, b);
        out16(0x600, 1); out16(0x604, 1);
        out16(0x600, 1); out16(0x604, 0x11);
        while ((in16(0x602) & 0x20) != 0) {}
        out16(0x600, 1); out16(0x604, 1);
        while ((in16(0x602) & 0x20) == 0) {}
    }
    out16(0x600, 1); out16(0x604, 0);
    out16(0x600, 3); out16(0x604, 0);
}

static u32 scsi_read_sectors(u32 lba, u8 *dst, u32 sectors) {
    u8 cdb[10];
    u32 i;

    for (i = 0; i < 0x10000; i++) {
        scsi_low_phase ph = eris_low_scsi_get_phase();
        if (ph == SCSI_LOW_PHASE_BUS_FREE) break;
        if (ph == SCSI_LOW_PHASE_STATUS) eris_low_scsi_status();
    }

    for (i = 0; i < 10; i++) cdb[i] = 0;
    cdb[0] = 0x28;
    cdb[2] = (u8)((lba >> 24) & 0xFF);
    cdb[3] = (u8)((lba >> 16) & 0xFF);
    cdb[4] = (u8)((lba >> 8) & 0xFF);
    cdb[5] = (u8)(lba & 0xFF);
    cdb[7] = (u8)((sectors >> 8) & 0xFF);
    cdb[8] = (u8)(sectors & 0xFF);

    scsi_send_cmd(cdb, 10);
    spin_delay(0x800);
    u32 got = eris_low_scsi_data_in(dst, sectors * 2048);
    while (eris_low_scsi_get_phase() == SCSI_LOW_PHASE_DATA_IN) {
        u8 dummy[4];
        eris_low_scsi_data_in(dummy, 4);
    }
    spin_delay(0x800);
    eris_low_scsi_status();
    return got;
}

void ipl_main(void) {
    volatile u16 *cd_dir = (volatile u16 *)0x7C00;
    u8 *boot_buf = (u8 *)0x6600;
    u32 i;

    for (i = 0; i < 256; i++) cd_dir[i] = 0;

    eris_king_init();
    eris_low_scsi_reset();
    spin_delay(0x20000);

    u32 got = 0;
    for (int attempt = 0; attempt < 8; attempt++) {
        got = scsi_read_sectors(1, boot_buf, 1);
        if (got >= 2048) break;
        spin_delay(0x20000);
    }
    if (got < 2048) {
        halt_error(0x507F);
    }

    const PcfxBootSector *hdr = (const PcfxBootSector *)boot_buf;
    u32 lba = hdr->load_lba;
    u32 sectors = hdr->load_sectors;
    u32 load_addr = hdr->load_addr;
    u32 exec_addr = hdr->exec_addr;

    if (sectors == 0 || sectors > 1008 || load_addr < 0x8000 || load_addr >= 0x200000) {
        halt_error(0x602C);
    }

    u32 done = 0;
    while (done < sectors) {
        u32 chunk = sectors - done;
        if (chunk > 32) chunk = 32;
        u32 n = scsi_read_sectors(lba + done, (u8 *)(load_addr + done * 2048), chunk);
        if (n < chunk * 2048) {
            halt_error(0x9020);
        }
        done += chunk;
    }

    ipl_jump_exec(exec_addr);
}
