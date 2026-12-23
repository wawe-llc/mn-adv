#include "audio.h"
#include "gba_hw.h"
#include "pack.h"

typedef struct __attribute__((packed)) {
    uint32_t sample_count;
    uint32_t data_bytes;
} AdpcmHeader;

typedef struct __attribute__((packed)) {
    uint32_t sample_count;
} SfxHeader;

static const int8_t ima_index_table[16] = {
    -1, -1, -1, -1, 2, 4, 6, 8,
    -1, -1, -1, -1, 2, 4, 6, 8
};

static const int16_t ima_step_table[89] = {
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31,
    34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130, 143,
    157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658,
    724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499, 2749, 3024,
    3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442, 11487, 12635, 13899,
    15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767
};

static int8_t g_pcm_buf[2][GBA_AUDIO_SAMPLES_PER_FRAME] __attribute__((aligned(4))) IWRAM_DATA;
static volatile uint8_t g_play_buf = 0;
static volatile uint8_t g_timer_started = 0;

static int g_cur_bgm_id = -99;
static const uint8_t *g_bgm_data = 0;
static uint32_t g_bgm_samples = 0;
static uint32_t g_bgm_pos = 0;
static int32_t g_bgm_pred = 0;
static int32_t g_bgm_step_idx = 0;

static const int8_t *g_sfx_data = 0;
static uint32_t g_sfx_len = 0;
static uint32_t g_sfx_pos = 0;

static void clear_bufs(void) {
    for (int b = 0; b < 2; b++) {
        for (int i = 0; i < GBA_AUDIO_SAMPLES_PER_FRAME; i++) {
            g_pcm_buf[b][i] = 0;
        }
    }
}

void audio_init(void) {
    clear_bufs();
    g_play_buf = 0;
    g_timer_started = 0;
    g_cur_bgm_id = -99;

    REG_SOUNDCNT_X = 0x0080u; /* Enable sound hardware */
    REG_SOUNDCNT_L = 0x0000u;
    /* Direct Sound A 100%, Enable Left & Right, Timer 0, Reset FIFO */
    REG_SOUNDCNT_H = 0x0B0Eu;

    REG_TM0CNT_H = 0;
    REG_TM0CNT_L = GBA_TM0_RELOAD;
}

static void start_bgm_pack(int pack_sub_id) {
    uint32_t sz = 0;
    const AdpcmHeader *hdr = (const AdpcmHeader *)pack_find(PACK_ID_BGM_BASE + (uint32_t)pack_sub_id, &sz);
    uint16_t old_ime = REG_IME;
    REG_IME = 0;
    if (!hdr || sz < sizeof(AdpcmHeader)) {
        g_bgm_data = 0;
        g_bgm_samples = 0;
        REG_IME = old_ime;
        return;
    }
    g_bgm_data = (const uint8_t *)(hdr + 1);
    g_bgm_samples = hdr->sample_count;
    g_bgm_pos = 0;
    g_bgm_pred = 0;
    g_bgm_step_idx = 0;
    REG_IME = old_ime;
}

void audio_play_title_bgm(void) {
    if (g_cur_bgm_id == 0) return;
    g_cur_bgm_id = 0;
    start_bgm_pack(0);
}

void audio_play_story_bgm(int bgm_id) {
    if (bgm_id < 0) return;
    if (g_cur_bgm_id == bgm_id) return;
    g_cur_bgm_id = bgm_id;
    start_bgm_pack(bgm_id);
}

void audio_stop_bgm(void) {
    uint16_t old_ime = REG_IME;
    REG_IME = 0;
    g_cur_bgm_id = -99;
    g_bgm_data = 0;
    g_bgm_samples = 0;
    REG_IME = old_ime;
}

static void trigger_sfx(int sfx_id) {
    uint32_t sz = 0;
    const SfxHeader *hdr = (const SfxHeader *)pack_find(PACK_ID_SFX_BASE + (uint32_t)sfx_id, &sz);
    if (!hdr || sz < sizeof(SfxHeader)) return;
    uint16_t old_ime = REG_IME;
    REG_IME = 0;
    g_sfx_data = (const int8_t *)(hdr + 1);
    g_sfx_len = hdr->sample_count;
    g_sfx_pos = 0;
    REG_IME = old_ime;
}

void audio_play_click(void) {
    trigger_sfx(0);
}

void audio_play_confirm(void) {
    trigger_sfx(1);
}

IWRAM_CODE void audio_vblank_dma_swap(void) {
    REG_DMA1CNT = 0;
    REG_DMA1SAD = (uint32_t)g_pcm_buf[g_play_buf];
    REG_DMA1DAD = REG_FIFO_A;
    REG_DMA1CNT = DMA_ENABLE | DMA_REPEAT | DMA_32BIT | DMA_SPECIAL | DMA_DST_FIXED | DMA_SRC_INC;
    if (!g_timer_started) {
        REG_TM0CNT_L = GBA_TM0_RELOAD;
        REG_TM0CNT_H = 0x0080u;
        g_timer_started = 1;
    }
    g_play_buf ^= 1u;
}

IWRAM_CODE void audio_mix_next_frame(void) {
    int8_t *dst = g_pcm_buf[g_play_buf];
    const uint8_t *bgm = g_bgm_data;
    uint32_t b_total = g_bgm_samples;
    uint32_t b_pos = g_bgm_pos;
    int32_t pred = g_bgm_pred;
    int32_t sidx = g_bgm_step_idx;

    const int8_t *sfx = g_sfx_data;
    uint32_t s_len = g_sfx_len;
    uint32_t s_pos = g_sfx_pos;

    for (int i = 0; i < GBA_AUDIO_SAMPLES_PER_FRAME; i++) {
        int32_t mix = 0;
        if (bgm && b_total > 0) {
            uint8_t byte = bgm[b_pos >> 1];
            uint8_t nibble = (b_pos & 1u) ? (byte >> 4) : (byte & 0x0Fu);
            int32_t step = ima_step_table[sidx];
            int32_t delta = step >> 3;
            if (nibble & 4u) delta += step;
            if (nibble & 2u) delta += step >> 1;
            if (nibble & 1u) delta += step >> 2;
            if (nibble & 8u) pred -= delta;
            else pred += delta;
            if (pred > 32767) pred = 32767;
            else if (pred < -32768) pred = -32768;

            sidx += ima_index_table[nibble];
            if (sidx < 0) sidx = 0;
            else if (sidx > 88) sidx = 88;

            mix = (pred >> 8);
            b_pos++;
            if (b_pos >= b_total) {
                b_pos = 0;
                pred = 0;
                sidx = 0;
            }
        }
        if (sfx && s_pos < s_len) {
            mix += (int32_t)sfx[s_pos++];
            if (s_pos >= s_len) {
                sfx = 0;
            }
        }
        if (mix > 127) mix = 127;
        else if (mix < -128) mix = -128;
        dst[i] = (int8_t)mix;
    }

    g_bgm_pos = b_pos;
    g_bgm_pred = pred;
    g_bgm_step_idx = sidx;
    if (!sfx) g_sfx_data = 0;
    g_sfx_pos = s_pos;
}
