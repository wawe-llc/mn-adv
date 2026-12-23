#include "render.h"
#include <gsKit.h>
#include <dmaKit.h>
#include <kernel.h>
#include <malloc.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define BG_W   640
#define BG_H   448
#define CH_W   512
#define CH_H   448
#define LOGO_W 512
#define LOGO_H 256
#define QR_W   256
#define QR_H   256
#define UI_W   640
#define UI_H   448

#define GLYPH_CELL 24
#define GLYPH_PACKED_BYTES 288

typedef struct __attribute__((packed)) {
    char magic[4];
    uint16_t width;
    uint16_t height;
    uint16_t psm;
    uint16_t flags;
    uint32_t data_bytes;
} Ps2TexHeader;

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t version;
    uint32_t glyph_count;
    uint32_t line_height;
} Ps2FontHeader;

typedef struct __attribute__((packed)) {
    uint32_t codepoint;
    uint8_t advance;
    int8_t bearing_x;
    int8_t bearing_y;
    uint8_t pad;
    uint8_t bitmap[GLYPH_PACKED_BYTES];
} Ps2Glyph;

/* UI 256-entry CLUT color indices */
enum {
    CI_TRANSP      = 0,
    CI_PAPER       = 1,  /* translucent parchment */
    CI_PAPER_SOL   = 2,  /* opaque parchment */
    CI_BTN_SEL     = 3,  /* warm gold selection */
    CI_BLUE        = 4,  /* cobalt blue #284C7D */
    CI_INK         = 5,  /* deep ink #182C4C */
    CI_MUTED       = 6,  /* muted slate */
    CI_BORDER_DIM  = 7,  /* unselected border */
    CI_DIM_SCRIM   = 8,  /* pause/QR backdrop scrim */
    CI_TOAST_BG    = 9,  /* toast panel */
    CI_GOLD        = 10, /* gold border */
    CI_WHITE       = 11, /* pure white */
    CI_SUB_BG      = 12, /* subtitle pill */

    /* 16-entry anti-aliased glyph ramps (base + alpha4 0..15) */
    RAMP_INK_PAPER     = 16,
    RAMP_INK_PAPERSOL  = 32,
    RAMP_INK_BTNSEL    = 48,
    RAMP_BLUE_PAPERSOL = 64,
    RAMP_BLUE_BTNSEL   = 80,
    RAMP_BLUE_PAPER    = 96,
    RAMP_MUTED_PAPER   = 112,
    RAMP_MUTED_PAPSOL  = 128,
    RAMP_MUTED_BTNSEL  = 144,
    RAMP_WHITE_TOAST   = 160,
    RAMP_WHITE_SUBBG   = 176,
    RAMP_WHITE_SCRIM   = 192
};

typedef struct {
    uint8_t r, g, b, a; /* GS alpha 0..128 */
} RgbaGs;

static const RgbaGs k_ui_base_colors[13] = {
    [CI_TRANSP]     = {   0,   0,   0,   0 },
    [CI_PAPER]      = { 255, 253, 245, 114 },
    [CI_PAPER_SOL]  = { 255, 253, 245, 128 },
    [CI_BTN_SEL]    = { 254, 246, 224, 128 },
    [CI_BLUE]       = {  40,  76, 125, 128 },
    [CI_INK]        = {  24,  44,  76, 128 },
    [CI_MUTED]      = {  92, 109, 136, 128 },
    [CI_BORDER_DIM] = {  90, 118, 154, 128 },
    [CI_DIM_SCRIM]  = {   0,   0,   0,  76 },
    [CI_TOAST_BG]   = {  24,  44,  76, 118 },
    [CI_GOLD]       = { 212, 168,  72, 128 },
    [CI_WHITE]      = { 255, 255, 255, 128 },
    [CI_SUB_BG]     = {   0,   0,   0,  88 },
};

static GSGLOBAL *g_gs = NULL;
static GSTEXTURE g_tex_bg;
static GSTEXTURE g_tex_logo;
static GSTEXTURE g_tex_qr;
static GSTEXTURE g_tex_ui;
static GSTEXTURE g_tex_actors[MNADV_MAX_ACTORS];

static Ps2FontHeader g_font_hdr;
static Ps2Glyph *g_glyphs = NULL;

static int g_loaded_bg_id = -99;
static int g_loaded_char_ids[MNADV_MAX_ACTORS] = { -99, -99, -99 };
static int g_active_actor_count = 0;
static Ps2Actor g_active_actors[MNADV_MAX_ACTORS];

/*
 * PS2 GS CSM1 CLUT hardware stores each 32-entry block with entries [8..15]
 * and [16..23] swapped. We swizzle linear CLUTs into hardware order unless
 * disabled for debugging.
 */
static void swizzle_clut_csm1(const u32 *src_linear, u32 *dst_csm1) {
    for (int i = 0; i < 256; i++) {
        int hw = (i & 0xE7) | ((i & 0x08) << 1) | ((i & 0x10) >> 1);
        dst_csm1[hw] = src_linear[i];
    }
}

static u32 pack_rgba_gs(uint8_t r, uint8_t g, uint8_t b, uint8_t a) {
    return (u32)r | ((u32)g << 8) | ((u32)b << 16) | ((u32)a << 24);
}

static void build_ramp(u32 *linear_clut, int base, int fg_ci, int bg_ci) {
    RgbaGs fg = k_ui_base_colors[fg_ci];
    RgbaGs bg = k_ui_base_colors[bg_ci];
    for (int a4 = 0; a4 < 16; a4++) {
        uint8_t r = (uint8_t)((fg.r * a4 + bg.r * (15 - a4)) / 15);
        uint8_t g = (uint8_t)((fg.g * a4 + bg.g * (15 - a4)) / 15);
        uint8_t b = (uint8_t)((fg.b * a4 + bg.b * (15 - a4)) / 15);
        uint8_t a = (uint8_t)(bg.a + ((128 - bg.a) * a4) / 15);
        if (bg_ci == CI_TRANSP) {
            r = fg.r; g = fg.g; b = fg.b;
            a = (uint8_t)((fg.a * a4) / 15);
        }
        linear_clut[base + a4] = pack_rgba_gs(r, g, b, a);
    }
}

static void init_ui_clut(u32 *clut_dst) {
    u32 linear[256];
    memset(linear, 0, sizeof(linear));
    for (int i = 0; i < 13; i++) {
        linear[i] = pack_rgba_gs(k_ui_base_colors[i].r, k_ui_base_colors[i].g,
                                 k_ui_base_colors[i].b, k_ui_base_colors[i].a);
    }
    build_ramp(linear, RAMP_INK_PAPER,     CI_INK,   CI_PAPER);
    build_ramp(linear, RAMP_INK_PAPERSOL,  CI_INK,   CI_PAPER_SOL);
    build_ramp(linear, RAMP_INK_BTNSEL,    CI_INK,   CI_BTN_SEL);
    build_ramp(linear, RAMP_BLUE_PAPERSOL, CI_BLUE,  CI_PAPER_SOL);
    build_ramp(linear, RAMP_BLUE_BTNSEL,   CI_BLUE,  CI_BTN_SEL);
    build_ramp(linear, RAMP_BLUE_PAPER,    CI_BLUE,  CI_PAPER);
    build_ramp(linear, RAMP_MUTED_PAPER,   CI_MUTED, CI_PAPER);
    build_ramp(linear, RAMP_MUTED_PAPSOL,  CI_MUTED, CI_PAPER_SOL);
    build_ramp(linear, RAMP_MUTED_BTNSEL,  CI_MUTED, CI_BTN_SEL);
    build_ramp(linear, RAMP_WHITE_TOAST,   CI_WHITE, CI_TOAST_BG);
    build_ramp(linear, RAMP_WHITE_SUBBG,   CI_WHITE, CI_SUB_BG);
    build_ramp(linear, RAMP_WHITE_SCRIM,   CI_WHITE, CI_DIM_SCRIM);
    swizzle_clut_csm1(linear, clut_dst);
}

static int alloc_texture_buffers(GSTEXTURE *tex, int w, int h, u8 psm, u32 filter) {
    memset(tex, 0, sizeof(*tex));
    tex->Width = (u32)w;
    tex->Height = (u32)h;
    tex->PSM = psm;
    tex->Filter = filter;
    tex->Delayed = 0;
    gsKit_setup_tbw(tex);

    u32 sz = gsKit_texture_size(w, h, psm);
    tex->Mem = (u32 *)memalign(128, sz);
    if (!tex->Mem) return -1;
    memset(tex->Mem, 0, sz);

    tex->Vram = gsKit_vram_alloc(g_gs, sz, GSKIT_ALLOC_USERBUFFER);
    if (tex->Vram == GSKIT_ALLOC_ERROR) return -1;

    if (psm == GS_PSM_T8) {
        tex->ClutPSM = GS_PSM_CT32;
        tex->ClutStorageMode = GS_CLUT_STORAGE_CSM1;
        tex->Clut = (u32 *)memalign(128, 1024);
        if (!tex->Clut) return -1;
        memset(tex->Clut, 0, 1024);
        tex->VramClut = gsKit_vram_alloc(g_gs, gsKit_texture_size(16, 16, GS_PSM_CT32), GSKIT_ALLOC_USERBUFFER);
        if (tex->VramClut == GSKIT_ALLOC_ERROR) return -1;
    }
    return 0;
}

static int load_ps2_texture(const char *rel_path, GSTEXTURE *tex) {
    FILE *f = ps2_fopen_data(rel_path, "rb");
    if (!f) {
        printf("render: missing %s\n", rel_path);
        return -1;
    }
    Ps2TexHeader hdr;
    if (fread(&hdr, sizeof(hdr), 1, f) != 1 || memcmp(hdr.magic, "MC2T", 4) != 0) {
        printf("render: bad tex header %s\n", rel_path);
        fclose(f);
        return -1;
    }
    if (hdr.width != tex->Width || hdr.height != tex->Height || hdr.psm != tex->PSM) {
        printf("render: tex dim/psm mismatch %s (%ux%u psm=%u)\n",
               rel_path, hdr.width, hdr.height, hdr.psm);
        fclose(f);
        return -1;
    }
    if (fread(tex->Mem, 1, hdr.data_bytes, f) != hdr.data_bytes) {
        printf("render: short pixel read %s\n", rel_path);
        fclose(f);
        return -1;
    }
    if (hdr.psm == GS_PSM_T8) {
        u32 linear[256];
        if (fread(linear, 1, 1024, f) != 1024) {
            printf("render: short clut read %s\n", rel_path);
            fclose(f);
            return -1;
        }
        swizzle_clut_csm1(linear, tex->Clut);
    }
    fclose(f);

    SyncDCache(tex->Mem, (u8 *)tex->Mem + hdr.data_bytes);
    if (tex->Clut) {
        SyncDCache(tex->Clut, (u8 *)tex->Clut + 1024);
    }
    gsKit_texture_upload(g_gs, tex);
    return 0;
}

static int load_font_bin(const char *rel_path) {
    FILE *f = ps2_fopen_data(rel_path, "rb");
    if (!f) {
        printf("render: missing %s\n", rel_path);
        return -1;
    }
    if (fread(&g_font_hdr, sizeof(g_font_hdr), 1, f) != 1 ||
        memcmp(g_font_hdr.magic, "MC2F", 4) != 0) {
        fclose(f);
        return -1;
    }
    g_glyphs = (Ps2Glyph *)malloc((size_t)g_font_hdr.glyph_count * sizeof(Ps2Glyph));
    if (!g_glyphs) {
        fclose(f);
        return -1;
    }
    if (fread(g_glyphs, sizeof(Ps2Glyph), g_font_hdr.glyph_count, f) != g_font_hdr.glyph_count) {
        free(g_glyphs);
        g_glyphs = NULL;
        fclose(f);
        return -1;
    }
    fclose(f);
    printf("render: loaded %u glyphs\n", (unsigned)g_font_hdr.glyph_count);
    return 0;
}

static const Ps2Glyph *find_glyph(uint32_t cp) {
    if (!g_glyphs || g_font_hdr.glyph_count == 0) return NULL;
    uint32_t lo = 0, hi = g_font_hdr.glyph_count;
    while (lo < hi) {
        uint32_t mid = lo + ((hi - lo) >> 1);
        uint32_t m_cp = g_glyphs[mid].codepoint;
        if (m_cp == cp) return &g_glyphs[mid];
        if (m_cp < cp) lo = mid + 1;
        else hi = mid;
    }
    return NULL;
}

static uint8_t pick_ramp_base(uint8_t dst_ci, uint8_t fg_ci) {
    /* Recover underlying panel index if dst is already in a ramp */
    uint8_t bg_ci = dst_ci;
    if (dst_ci >= RAMP_INK_PAPER) {
        int r = (dst_ci - 16) / 16;
        static const uint8_t ramp_bg[12] = {
            CI_PAPER, CI_PAPER_SOL, CI_BTN_SEL,
            CI_PAPER_SOL, CI_BTN_SEL, CI_PAPER,
            CI_PAPER, CI_PAPER_SOL, CI_BTN_SEL,
            CI_TOAST_BG, CI_SUB_BG, CI_DIM_SCRIM
        };
        if (r >= 0 && r < 12) bg_ci = ramp_bg[r];
    }

    if (fg_ci == CI_INK) {
        if (bg_ci == CI_PAPER) return RAMP_INK_PAPER;
        if (bg_ci == CI_BTN_SEL) return RAMP_INK_BTNSEL;
        return RAMP_INK_PAPERSOL;
    }
    if (fg_ci == CI_BLUE) {
        if (bg_ci == CI_PAPER) return RAMP_BLUE_PAPER;
        if (bg_ci == CI_BTN_SEL) return RAMP_BLUE_BTNSEL;
        return RAMP_BLUE_PAPERSOL;
    }
    if (fg_ci == CI_MUTED) {
        if (bg_ci == CI_PAPER) return RAMP_MUTED_PAPER;
        if (bg_ci == CI_BTN_SEL) return RAMP_MUTED_BTNSEL;
        return RAMP_MUTED_PAPSOL;
    }
    /* CI_WHITE */
    if (bg_ci == CI_TOAST_BG) return RAMP_WHITE_TOAST;
    if (bg_ci == CI_SUB_BG) return RAMP_WHITE_SUBBG;
    return RAMP_WHITE_SCRIM;
}

static void ui_fill_rect(int x, int y, int w, int h, uint8_t ci) {
    if (x < 0) { w += x; x = 0; }
    if (y < 0) { h += y; y = 0; }
    if (x + w > UI_W) w = UI_W - x;
    if (y + h > UI_H) h = UI_H - y;
    if (w <= 0 || h <= 0) return;

    uint8_t *buf = (uint8_t *)g_tex_ui.Mem;
    for (int py = y; py < y + h; py++) {
        memset(buf + py * UI_W + x, ci, (size_t)w);
    }
}

static void ui_stroke_rect(int x, int y, int w, int h, int thick, uint8_t ci) {
    ui_fill_rect(x, y, w, thick, ci);
    ui_fill_rect(x, y + h - thick, w, thick, ci);
    ui_fill_rect(x, y, thick, h, ci);
    ui_fill_rect(x + w - thick, y, thick, h, ci);
}

static void ui_draw_panel(int x, int y, int w, int h, uint8_t fill_ci, uint8_t border_ci) {
    ui_fill_rect(x, y, w, h, fill_ci);
    ui_stroke_rect(x, y, w, h, 2, border_ci);
    ui_stroke_rect(x + 4, y + 4, w - 8, h - 8, 1, border_ci);
}

static void ui_draw_glyph(int pen_x, int top_y, const Ps2Glyph *g, uint8_t fg_ci) {
    if (!g) return;
    uint8_t *buf = (uint8_t *)g_tex_ui.Mem;
    int gx0 = pen_x + g->bearing_x;
    int gy0 = top_y;
    for (int cy = 0; cy < GLYPH_CELL; cy++) {
        int dy = gy0 + cy;
        if (dy < 0 || dy >= UI_H) continue;
        uint8_t *row = buf + dy * UI_W;
        const uint8_t *src = g->bitmap + cy * (GLYPH_CELL / 2);
        for (int cx = 0; cx < GLYPH_CELL; cx += 2) {
            uint8_t byte = src[cx >> 1];
            if (!byte) continue;
            uint32_t a0 = (byte >> 4) & 0xF;
            uint32_t a1 = byte & 0xF;
            int dx0 = gx0 + cx;
            if (a0 && dx0 >= 0 && dx0 < UI_W) {
                uint8_t base = pick_ramp_base(row[dx0], fg_ci);
                uint8_t cur_a = (row[dx0] >= base && row[dx0] < base + 16) ? (uint8_t)(row[dx0] - base) : 0;
                uint8_t na = (a0 > cur_a) ? (uint8_t)a0 : cur_a;
                row[dx0] = (uint8_t)(base + na);
            }
            int dx1 = dx0 + 1;
            if (a1 && dx1 >= 0 && dx1 < UI_W) {
                uint8_t base = pick_ramp_base(row[dx1], fg_ci);
                uint8_t cur_a = (row[dx1] >= base && row[dx1] < base + 16) ? (uint8_t)(row[dx1] - base) : 0;
                uint8_t na = (a1 > cur_a) ? (uint8_t)a1 : cur_a;
                row[dx1] = (uint8_t)(base + na);
            }
        }
    }
}

static int measure_cp_str(const uint32_t *cps, uint32_t len) {
    int w = 0;
    for (uint32_t i = 0; i < len; i++) {
        if (cps[i] == '\n') break;
        const Ps2Glyph *g = find_glyph(cps[i]);
        w += g ? g->advance : 10;
    }
    return w;
}

static void ui_draw_cp_wrapped(int x, int y, int max_w, int line_h,
                               const uint32_t *cps, uint32_t len, uint8_t fg_ci, int max_lines) {
    int cx = x;
    int cy = y;
    int line = 0;
    for (uint32_t i = 0; i < len; i++) {
        uint32_t cp = cps[i];
        if (cp == '\r') continue;
        if (cp == '\n') {
            cx = x;
            cy += line_h;
            line++;
            if (line >= max_lines) break;
            continue;
        }
        const Ps2Glyph *g = find_glyph(cp);
        int adv = g ? g->advance : 10;
        if (cx > x && cx + adv > x + max_w) {
            cx = x;
            cy += line_h;
            line++;
            if (line >= max_lines) break;
            if (cp == ' ') continue;
        }
        ui_draw_glyph(cx, cy, g, fg_ci);
        cx += adv;
    }
}

static uint32_t next_utf8(const char **p) {
    const uint8_t *s = (const uint8_t *)*p;
    if (*s == 0) return 0;
    uint32_t cp;
    if (s[0] < 0x80) {
        cp = s[0]; *p += 1;
    } else if ((s[0] & 0xE0) == 0xC0 && s[1]) {
        cp = ((s[0] & 0x1F) << 6) | (s[1] & 0x3F); *p += 2;
    } else if ((s[0] & 0xF0) == 0xE0 && s[1] && s[2]) {
        cp = ((s[0] & 0x0F) << 12) | ((s[1] & 0x3F) << 6) | (s[2] & 0x3F); *p += 3;
    } else {
        cp = '?'; *p += 1;
    }
    return cp;
}

static int measure_utf8(const char *str) {
    int w = 0;
    const char *p = str;
    uint32_t cp;
    while ((cp = next_utf8(&p)) != 0) {
        const Ps2Glyph *g = find_glyph(cp);
        w += g ? g->advance : 10;
    }
    return w;
}

static void ui_draw_utf8(int x, int y, const char *str, uint8_t fg_ci) {
    int cx = x;
    const char *p = str;
    uint32_t cp;
    while ((cp = next_utf8(&p)) != 0) {
        const Ps2Glyph *g = find_glyph(cp);
        ui_draw_glyph(cx, y, g, fg_ci);
        cx += g ? g->advance : 10;
    }
}

int render_init(void) {
    dmaKit_init(D_CTRL_RELE_OFF, D_CTRL_MFD_OFF, D_CTRL_STS_UNSPEC,
                D_CTRL_STD_OFF, D_CTRL_RCYC_8, 1 << DMA_CHANNEL_GIF);
    dmaKit_chan_init(DMA_CHANNEL_GIF);

    g_gs = gsKit_init_global();
    g_gs->Mode = GS_MODE_NTSC;
    g_gs->Interlace = GS_INTERLACED;
    g_gs->Field = GS_FIELD;
    g_gs->Width = PS2_SCREEN_W;
    g_gs->Height = PS2_SCREEN_H;
    g_gs->PSM = GS_PSM_CT32;
    g_gs->PSMZ = GS_PSMZ_16S;
    g_gs->ZBuffering = GS_SETTING_OFF;
    g_gs->DoubleBuffering = GS_SETTING_ON;
    g_gs->PrimAlphaEnable = GS_SETTING_ON;
    g_gs->Dithering = GS_SETTING_OFF;

    gsKit_init_screen(g_gs);
    gsKit_mode_switch(g_gs, GS_ONESHOT);
    gsKit_set_test(g_gs, GS_ZTEST_OFF);
    gsKit_set_primalpha(g_gs, GS_SETREG_ALPHA(0, 1, 0, 1, 0), 0);
    gsKit_set_clamp(g_gs, GS_CMODE_CLAMP);

    if (alloc_texture_buffers(&g_tex_bg, BG_W, BG_H, GS_PSM_CT16, GS_FILTER_NEAREST) != 0 ||
        alloc_texture_buffers(&g_tex_logo, LOGO_W, LOGO_H, GS_PSM_T8, GS_FILTER_LINEAR) != 0 ||
        alloc_texture_buffers(&g_tex_qr, QR_W, QR_H, GS_PSM_T8, GS_FILTER_NEAREST) != 0 ||
        alloc_texture_buffers(&g_tex_ui, UI_W, UI_H, GS_PSM_T8, GS_FILTER_NEAREST) != 0) {
        printf("render_init: VRAM/RAM alloc failed\n");
        return -1;
    }
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) {
        if (alloc_texture_buffers(&g_tex_actors[i], CH_W, CH_H, GS_PSM_T8, GS_FILTER_LINEAR) != 0) {
            printf("render_init: actor %d alloc failed\n", i);
            return -1;
        }
    }

    init_ui_clut(g_tex_ui.Clut);
    SyncDCache(g_tex_ui.Clut, (u8 *)g_tex_ui.Clut + 1024);

    if (load_font_bin("DATA/FONT.BIN") != 0) return -1;
    load_ps2_texture("DATA/TITLELG.PS2", &g_tex_logo);
    load_ps2_texture("DATA/STEAMQR.PS2", &g_tex_qr);
    printf("render_init: OK (VRAM used=%u / 4194304)\n", (unsigned)g_gs->CurrentPointer);
    return 0;
}

void render_shutdown(void) {
    free(g_glyphs);
    g_glyphs = NULL;
    free(g_tex_bg.Mem);
    free(g_tex_logo.Mem); free(g_tex_logo.Clut);
    free(g_tex_qr.Mem);   free(g_tex_qr.Clut);
    free(g_tex_ui.Mem);   free(g_tex_ui.Clut);
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) {
        free(g_tex_actors[i].Mem);
        free(g_tex_actors[i].Clut);
    }
    if (g_gs) {
        gsKit_deinit_global(g_gs);
        g_gs = NULL;
    }
}

void render_load_title(void) {
    g_loaded_bg_id = -2;
    g_active_actor_count = 0;
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) g_loaded_char_ids[i] = -99;
    load_ps2_texture("DATA/TITLEBG.PS2", &g_tex_bg);
}

void render_sync_scene(const Ps2Story *story, const Ps2UiState *ui) {
    const Ps2StoryNode *n = story_node(story, ui->node_id);
    if (!n) return;

    if (n->bg_id >= 0 && n->bg_id != g_loaded_bg_id) {
        char rel[64];
        snprintf(rel, sizeof(rel), "DATA/B%d/BG%03d.PS2", n->bg_id / 10, n->bg_id);
        if (load_ps2_texture(rel, &g_tex_bg) == 0) {
            g_loaded_bg_id = n->bg_id;
        }
    }

    int count = n->actor_count;
    if (count > MNADV_MAX_ACTORS) count = MNADV_MAX_ACTORS;
    g_active_actor_count = count;
    for (int i = 0; i < count; i++) {
        g_active_actors[i] = n->actors[i];
        int cid = n->actors[i].char_id;
        if (cid >= 0 && cid != g_loaded_char_ids[i]) {
            char rel[64];
            snprintf(rel, sizeof(rel), "DATA/C%d/CH%03d.PS2", cid / 10, cid);
            if (load_ps2_texture(rel, &g_tex_actors[i]) == 0) {
                g_loaded_char_ids[i] = cid;
            }
        }
    }
}

void render_rebuild_ui(const Ps2Story *story, const Ps2UiState *ui) {
    memset(g_tex_ui.Mem, 0, UI_W * UI_H);

    if (ui->mode == SCREEN_TITLE) {
        const char *items_ja[4] = {
            "はじめから",
            "つづきから",
            "言語：日本語",
            "Steam 製品版 (QR)"
        };
        const char *items_zh[4] = {
            "开始游戏",
            "继续游戏",
            "语言：简体中文",
            "Steam 完整版 (QR)"
        };
        const char **items = (ui->locale == MNADV_LOCALE_ZH) ? items_zh : items_ja;

        for (int i = 0; i < 4; i++) {
            int bx = 190;
            int by = 240 + i * 40;
            int bw = 260;
            int bh = 34;
            int selected = (ui->title_cursor == i);
            int disabled = (i == 1 && !ui->has_save);
            uint8_t fill = selected ? CI_BTN_SEL : CI_PAPER;
            uint8_t border = selected ? CI_BLUE : CI_BORDER_DIM;
            uint8_t fg = disabled ? CI_MUTED : CI_INK;

            ui_draw_panel(bx, by, bw, bh, fill, border);
            int tw = measure_utf8(items[i]);
            ui_draw_utf8(bx + (bw - tw) / 2, by + 7, items[i], fg);
        }

        const char *sub = "PlayStation 2 Free Edition (Ch.1-2)";
        int sw = measure_utf8(sub);
        ui_fill_rect(320 - sw / 2 - 12, 412, sw + 24, 24, CI_SUB_BG);
        ui_draw_utf8(320 - sw / 2, 414, sub, CI_WHITE);
    } else if (ui->mode == SCREEN_GAMEPLAY) {
        const Ps2StoryNode *n = story_node(story, ui->node_id);
        if (n && !ui->hide_ui) {
            if (n->choice_count > 0) {
                int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                int start_y = (cnt == 1) ? 182 : (182 - cnt * 24);
                for (int i = 0; i < cnt; i++) {
                    int bx = 130;
                    int by = start_y + i * 50;
                    int bw = 380;
                    int bh = 40;
                    int sel = (ui->choice_cursor == i);
                    ui_draw_panel(bx, by, bw, bh, sel ? CI_BTN_SEL : CI_PAPER_SOL, CI_BLUE);
                    const uint32_t *cs = story_str(story, n->choice_off[i]);
                    if (cs) {
                        int tw = measure_cp_str(cs, n->choice_len[i]);
                        int tx = bx + (bw - tw) / 2;
                        if (tx < bx + 12) tx = bx + 12;
                        ui_draw_cp_wrapped(tx, by + 10, bw - 24, 22, cs, n->choice_len[i], CI_INK, 1);
                    }
                }
            }

            /* Speaker nameplate tab above dialogue box */
            if (n->speaker_len > 0) {
                const uint32_t *spk = story_str(story, n->speaker_off);
                if (spk) {
                    int sw = measure_cp_str(spk, n->speaker_len);
                    int pw = sw + 34;
                    if (pw < 120) pw = 120;
                    if (pw > 280) pw = 280;
                    ui_draw_panel(32, 287, pw, 30, CI_PAPER_SOL, CI_BLUE);
                    ui_draw_cp_wrapped(48, 292, pw - 28, 22, spk, n->speaker_len, CI_BLUE, 1);
                }
            }

            /* Main parchment dialogue box */
            ui_draw_panel(32, 320, 576, 124, CI_PAPER, CI_BLUE);
            if (n->text_len > 0) {
                const uint32_t *txt = story_str(story, n->text_off);
                if (txt) {
                    ui_draw_cp_wrapped(52, 326, 536, 22, txt, n->text_len, CI_INK, 4);
                }
            }

            /* Bottom prompt hint + advance marker */
            const char *hint = (ui->locale == MNADV_LOCALE_ZH)
                ? "×:确定/推进  ○:隐藏框  □:存档  △:语言  START:菜单"
                : "×:決定  ○:非表示  □:セーブ  △:言語  START:メニュー";
            ui_draw_utf8(52, 419, hint, CI_MUTED);
            if (n->choice_count == 0) {
                ui_draw_utf8(580, 418, "▼", CI_BLUE);
            }
        }
    } else if (ui->mode == SCREEN_PAUSE) {
        ui_fill_rect(0, 0, UI_W, UI_H, CI_DIM_SCRIM);
        ui_draw_panel(144, 56, 352, 336, CI_PAPER_SOL, CI_BLUE);
        const char *hdr = "PAUSE MENU";
        int hw = measure_utf8(hdr);
        ui_draw_utf8(320 - hw / 2, 70, hdr, CI_BLUE);

        const char *opts_ja[6] = {
            "ゲームに戻る",
            "メモリーカードにセーブ (mc0:)",
            "メモリーカードからロード",
            "言語切替：日本語 / 简体中文",
            "Steam 製品版 (QR)",
            "タイトルへ戻る"
        };
        const char *opts_zh[6] = {
            "继续游戏（返回剧情）",
            "保存至记忆卡 (mc0:)",
            "从记忆卡读取存档",
            "切换语言：日本語 / 简体中文",
            "Steam 完整版 (QR)",
            "返回标题界面"
        };
        const char **opts = (ui->locale == MNADV_LOCALE_ZH) ? opts_zh : opts_ja;
        for (int i = 0; i < 6; i++) {
            int bx = 168;
            int by = 104 + i * 44;
            int bw = 304;
            int bh = 34;
            int sel = (ui->pause_cursor == i);
            ui_draw_panel(bx, by, bw, bh, sel ? CI_BTN_SEL : CI_PAPER_SOL, sel ? CI_BLUE : CI_BORDER_DIM);
            int tw = measure_utf8(opts[i]);
            ui_draw_utf8(bx + (bw - tw) / 2, by + 7, opts[i], CI_INK);
        }
    } else if (ui->mode == SCREEN_STEAM_QR) {
        ui_fill_rect(0, 0, UI_W, UI_H, CI_DIM_SCRIM);
        ui_draw_panel(36, 24, 568, 400, CI_PAPER_SOL, CI_BLUE);

        if (ui->locale == MNADV_LOCALE_ZH) {
            ui_draw_utf8(58, 46, "Steam 完整版购买指引", CI_BLUE);
            ui_fill_rect(58, 76, 290, 2, CI_BLUE);
            ui_draw_utf8(58, 92, "免费体验版（第1–2章）至此结束。", CI_INK);
            ui_draw_utf8(58, 128, "第3章起的完整剧情、高清CG、", CI_INK);
            ui_draw_utf8(58, 154, "6国语言与 Steam 成就", CI_INK);
            ui_draw_utf8(58, 180, "可在 Steam 完整版体验。", CI_INK);
            ui_draw_utf8(58, 218, "请使用手机扫描右侧二维码", CI_INK);
            ui_draw_utf8(58, 244, "前往 Steam 商店主页。", CI_INK);
            ui_draw_panel(58, 314, 524, 34, CI_BTN_SEL, CI_BLUE);
            const char *url = "https://mc2.wawe.jp/";
            int uw = measure_utf8(url);
            ui_draw_utf8(320 - uw / 2, 321, url, CI_BLUE);
            ui_draw_utf8(58, 380, "× / ○ / START：返回   △：切换语言", CI_MUTED);
        } else {
            ui_draw_utf8(58, 46, "Steam 製品版のご案内", CI_BLUE);
            ui_fill_rect(58, 76, 290, 2, CI_BLUE);
            ui_draw_utf8(58, 92, "無料体験版（第1・2章）は", CI_INK);
            ui_draw_utf8(58, 118, "ここまでです。", CI_INK);
            ui_draw_utf8(58, 152, "第3章以降の物語・高画質CG・", CI_INK);
            ui_draw_utf8(58, 178, "全6言語・実績は Steam 製品版", CI_INK);
            ui_draw_utf8(58, 204, "でお楽しみいただけます。", CI_INK);
            ui_draw_utf8(58, 238, "右の QR コードをスマホで", CI_INK);
            ui_draw_utf8(58, 264, "読み取りストアページへ。", CI_INK);
            ui_draw_panel(58, 314, 524, 34, CI_BTN_SEL, CI_BLUE);
            const char *url = "https://mc2.wawe.jp/";
            int uw = measure_utf8(url);
            ui_draw_utf8(320 - uw / 2, 321, url, CI_BLUE);
            ui_draw_utf8(58, 380, "× / ○ / START：戻る   △：言語切替", CI_MUTED);
        }
    }

    if (ui->toast_timer > 0 && ui->toast_msg) {
        int tw = measure_utf8(ui->toast_msg);
        int bw = tw + 36;
        int bx = 320 - bw / 2;
        ui_draw_panel(bx, 16, bw, 34, CI_TOAST_BG, CI_GOLD);
        ui_draw_utf8(bx + 18, 23, ui->toast_msg, CI_WHITE);
    }

    SyncDCache(g_tex_ui.Mem, (u8 *)g_tex_ui.Mem + (UI_W * UI_H));
    gsKit_texture_upload(g_gs, &g_tex_ui);
}

void render_frame(const Ps2Story *story, const Ps2UiState *ui) {
    (void)story;
    const u64 full_rgba = GS_SETREG_RGBAQ(0x80, 0x80, 0x80, 0x80, 0x00);
    const u64 dim_rgba  = GS_SETREG_RGBAQ(0x61, 0x61, 0x61, 0x80, 0x00);

    gsKit_clear(g_gs, GS_SETREG_RGBAQ(0x0D, 0x0D, 0x10, 0x00, 0x00));

    /* 1. Background */
    gsKit_set_primalpha(g_gs, GS_SETREG_ALPHA(0, 1, 0, 1, 0), 0);
    gsKit_prim_sprite_texture(g_gs, &g_tex_bg,
                              0.0f, 0.0f, 0.0f, 0.0f,
                              (float)BG_W, (float)BG_H, (float)BG_W, (float)BG_H,
                              1, full_rgba);

    /* 2. Title Logo or Characters */
    if (ui->mode == SCREEN_TITLE || ui->mode == SCREEN_STEAM_QR) {
        gsKit_prim_sprite_texture(g_gs, &g_tex_logo,
                                  64.0f, 12.0f, 0.0f, 0.0f,
                                  64.0f + (float)LOGO_W, 12.0f + (float)LOGO_H,
                                  (float)LOGO_W, (float)LOGO_H,
                                  2, full_rgba);
    } else {
        /* Two passes so PS2_ACTOR_FLAG_FRONT always renders in front */
        for (int pass = 0; pass < 2; pass++) {
            for (int i = 0; i < g_active_actor_count; i++) {
                const Ps2Actor *a = &g_active_actors[i];
                if (a->char_id < 0) continue;
                int front = (a->flags & PS2_ACTOR_FLAG_FRONT) != 0;
                if ((pass == 0 && front) || (pass == 1 && !front)) continue;

                float scale = (a->scale_pct > 0) ? ((float)a->scale_pct / 100.0f) : 1.0f;
                float qw = (float)CH_W * scale;
                float qh = (float)CH_H * scale;
                float x0 = (float)a->center_x_px - qw * 0.5f;
                float x1 = x0 + qw;
                float y1 = ui->hide_ui ? (float)PS2_SCREEN_H : (float)a->bottom_y_px;
                float y0 = y1 - qh;

                int flip   = (a->flags & PS2_ACTOR_FLAG_FLIP) != 0;
                int dimmed = (a->flags & PS2_ACTOR_FLAG_DIMMED) != 0;
                float u0 = flip ? (float)CH_W : 0.0f;
                float u1 = flip ? 0.0f : (float)CH_W;
                u64 col = dimmed ? dim_rgba : full_rgba;

                gsKit_prim_sprite_texture(g_gs, &g_tex_actors[i],
                                          x0, y0, u0, 0.0f,
                                          x1, y1, u1, (float)CH_H,
                                          3, col);
            }
        }
    }

    /* 3. UI Overlay */
    gsKit_prim_sprite_texture(g_gs, &g_tex_ui,
                              0.0f, 0.0f, 0.0f, 0.0f,
                              (float)UI_W, (float)UI_H, (float)UI_W, (float)UI_H,
                              4, full_rgba);

    /* 4. Steam QR (200x200 integer nearest-neighbor) */
    if (ui->mode == SCREEN_STEAM_QR) {
        gsKit_prim_sprite_texture(g_gs, &g_tex_qr,
                                  376.0f, 82.0f, 0.0f, 0.0f,
                                  376.0f + 200.0f, 82.0f + 200.0f, 200.0f, 200.0f,
                                  5, full_rgba);
    }

    gsKit_queue_exec(g_gs);
    gsKit_sync_flip(g_gs);
}
