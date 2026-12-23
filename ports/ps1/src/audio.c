#include "audio.h"
#include "cdio.h"
#include <psxspu.h>
#include <psxcd.h>
#include <hwregs_c.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct __attribute__((packed)) {
    uint32_t magic;
    uint32_t version;
    uint32_t interleave;
    uint32_t size;
    uint32_t sample_rate;
    uint16_t reserved[5];
    uint16_t channels;
    char name[16];
} VagHeader;

static inline uint32_t bswap32(uint32_t x) {
    return ((x & 0x000000FFu) << 24) |
           ((x & 0x0000FF00u) <<  8) |
           ((x & 0x00FF0000u) >>  8) |
           ((x & 0xFF000000u) >> 24);
}

#define SPU_UPLOAD_BASE 0x1010u
#define MAX_CD_TRACKS   16

static uint32_t g_spu_next_addr = SPU_UPLOAD_BASE;
static uint32_t g_sfx_click_addr = 0;
static uint32_t g_sfx_click_sr = 22050;
static uint32_t g_sfx_confirm_addr = 0;
static uint32_t g_sfx_confirm_sr = 22050;

static CdlLOC g_toc[MAX_CD_TRACKS];
static int g_num_tracks = 0;
static int g_current_track = 0;
static CdlLOC g_resume_loc;
static int g_cdda_playing = 0;
static int g_cdda_suspended = 0;
static int g_poll_div = 0;

static void upload_vag_from_cd(const char *path, uint32_t *out_addr, uint32_t *out_sr) {
    size_t sz = 0;
    if (cdio_read_file_to_scratch(path, &sz) != 0 || sz < sizeof(VagHeader)) {
        *out_addr = 0;
        return;
    }
    const uint8_t *buf = cdio_scratch();
    VagHeader hdr;
    memcpy(&hdr, buf, sizeof(hdr));
    uint32_t data_sz = bswap32(hdr.size);
    uint32_t sr = bswap32(hdr.sample_rate);
    if (data_sz > sz - sizeof(VagHeader)) data_sz = (uint32_t)(sz - sizeof(VagHeader));
    uint32_t aligned_sz = (data_sz + 63u) & ~63u;

    uint32_t addr = g_spu_next_addr;
    SpuSetTransferMode(SPU_TRANSFER_BY_DMA);
    SpuSetTransferStartAddr(addr);
    SpuWrite((const uint32_t *)(buf + sizeof(VagHeader)), aligned_sz);
    SpuIsTransferCompleted(SPU_TRANSFER_WAIT);

    g_spu_next_addr = addr + aligned_sz;
    *out_addr = addr;
    *out_sr = sr ? sr : 22050u;
}

static void play_sfx(int ch, uint32_t addr, uint32_t sr) {
    if (!addr) return;
    SpuSetKey(0, 1u << ch);
    SPU_CH_FREQ(ch) = getSPUSampleRate(sr);
    SPU_CH_ADDR(ch) = getSPUAddr(addr);
    SPU_CH_VOL_L(ch) = 0x3000;
    SPU_CH_VOL_R(ch) = 0x3000;
    SPU_CH_ADSR1(ch) = 0x00FF;
    SPU_CH_ADSR2(ch) = 0x0000;
    SpuSetKey(1, 1u << ch);
}

void audio_init(void) {
    SpuInit();
    SpuSetCommonMasterVolume(0x3FFF, 0x3FFF);
    SpuSetCommonCDVolume(0x3000, 0x3000);
    SPU_CTRL |= 0x0001; /* Enable CD audio in SPU */

    CdlATV mix = { 128, 0, 128, 0 };
    CdMix(&mix);

    upload_vag_from_cd("\\DATA\\SFX\\CLICK.VAG;1", &g_sfx_click_addr, &g_sfx_click_sr);
    upload_vag_from_cd("\\DATA\\SFX\\CONFIRM.VAG;1", &g_sfx_confirm_addr, &g_sfx_confirm_sr);

    g_num_tracks = CdGetToc(g_toc);
    printf("audio: %d CD tracks detected\n", g_num_tracks);
}

static void start_cdda_track(int track) {
    if (track < 2 || track > g_num_tracks) return;
    g_current_track = track;
    g_resume_loc = g_toc[track - 1];
    g_cdda_playing = 1;
    g_cdda_suspended = 0;

    uint8_t mode = CdlModeDA | CdlModeAP;
    CdControlB(CdlSetmode, &mode, 0);
    CdControlB(CdlSetloc, &g_toc[track - 1], 0);
    CdControlB(CdlPlay, 0, 0);
}

void audio_play_title_bgm(void) {
    if (g_current_track == 2 && g_cdda_playing) return;
    start_cdda_track(2);
}

void audio_play_story_bgm(int bgm_id) {
    if (bgm_id < 0) {
        audio_stop_bgm();
        return;
    }
    int track = bgm_id + 3;
    if (track == g_current_track && g_cdda_playing) return;
    start_cdda_track(track);
}

void audio_stop_bgm(void) {
    if (g_cdda_playing) {
        CdControlB(CdlPause, 0, 0);
    }
    g_cdda_playing = 0;
    g_cdda_suspended = 0;
    g_current_track = 0;
}

void audio_suspend_cdda(void) {
    if (!g_cdda_playing || g_cdda_suspended) return;
    if (CdStatus() & CdlStatPlay) {
        CdlLOCINFOP lp;
        memset(&lp, 0, sizeof(lp));
        if (CdControlB(CdlGetlocP, 0, (uint8_t *)&lp) == 1 && lp.track >= 2 && (lp.minute || lp.second)) {
            g_resume_loc.minute = lp.minute;
            g_resume_loc.second = lp.second;
            g_resume_loc.sector = lp.sector;
        }
    }
    CdControlB(CdlPause, 0, 0);
    g_cdda_suspended = 1;
}

void audio_resume_cdda(void) {
    if (!g_cdda_playing || !g_cdda_suspended) return;
    g_cdda_suspended = 0;
    uint8_t mode = CdlModeDA | CdlModeAP;
    CdControlB(CdlSetmode, &mode, 0);
    CdControlB(CdlSetloc, &g_resume_loc, 0);
    CdControlB(CdlPlay, 0, 0);
}

void audio_play_click(void) {
    play_sfx(0, g_sfx_click_addr, g_sfx_click_sr);
}

void audio_play_confirm(void) {
    play_sfx(1, g_sfx_confirm_addr, g_sfx_confirm_sr);
}

void audio_poll(void) {
    if (!g_cdda_playing || g_cdda_suspended || g_current_track < 2) return;
    g_poll_div++;
    if (g_poll_div < 45) return;
    g_poll_div = 0;

    uint8_t stat = 0;
    CdControl(CdlNop, 0, &stat);
    if ((stat & CdlStatPlay) == 0) {
        start_cdda_track(g_current_track);
    }
}
