#include "render.h"
#include "wii_fs.h"
#include <gccore.h>
#include <malloc.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define DEFAULT_FIFO_SIZE (256u * 1024u)

#define BG_TEX_W   640
#define BG_TEX_H   480
#define BG_TEX_SZ  (BG_TEX_W * BG_TEX_H * 2u)

#define LOGO_TEX_W  512
#define LOGO_TEX_H  256
#define LOGO_TEX_SZ (LOGO_TEX_W * LOGO_TEX_H * 4u)

#define CH_TEX_W   512
#define CH_TEX_H   480
#define CH_TEX_SZ  (CH_TEX_W * CH_TEX_H * 4u)

#define UI_TEX_W   640
#define UI_TEX_H   480
#define UI_TEX_SZ  (UI_TEX_W * UI_TEX_H * 4u)

#define QR_TEX_W   200
#define QR_TEX_H   200
#define QR_TEX_SZ  (QR_TEX_W * QR_TEX_H * 4u)

#define GLYPH_CELL 24
#define GLYPH_PACKED_BYTES 288

#define DIALOGUE_MAX_W     536
#define DIALOGUE_LINE_H    24
#define DIALOGUE_MAX_LINES 4

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t version;
    uint32_t glyph_count;
    uint32_t line_height;
} WiiFontHeader;

typedef struct __attribute__((packed)) {
    uint32_t codepoint;
    uint8_t advance;
    int8_t bearing_x;
    int8_t bearing_y;
    uint8_t pad;
    uint8_t bitmap[GLYPH_PACKED_BYTES];
} WiiGlyph;

static GXRModeObj *g_rmode = NULL;
static void *g_xfb[2] = { NULL, NULL };
static int g_fb_idx = 0;
static int g_first_frame = 1;
static void *g_gp_fifo = NULL;

static uint8_t *g_tex_bg = NULL;
static uint8_t *g_tex_logo = NULL;
static uint8_t *g_tex_actors[MNADV_MAX_ACTORS] = { NULL, NULL, NULL };
static uint8_t *g_tex_ui = NULL;
static uint8_t *g_tex_qr = NULL;
static uint32_t *g_ui_linear = NULL;

static GXTexObj g_gx_bg;
static GXTexObj g_gx_logo;
static GXTexObj g_gx_actors[MNADV_MAX_ACTORS];
static GXTexObj g_gx_ui;
static GXTexObj g_gx_qr;

static WiiFontHeader g_font_hdr;
static WiiGlyph *g_glyphs = NULL;

static int g_loaded_bg_id = -99;
static int g_loaded_char_ids[MNADV_MAX_ACTORS] = { -99, -99, -99 };
static int g_active_actor_count = 0;
static WiiActor g_active_actors[MNADV_MAX_ACTORS];

/* ARGB8888 (0xAARRGGBB) colors matching parchment + cobalt blue aesthetic */
#define C8_TRANSP       0x00000000u
#define C8_WHITE        0xFFFFFFFFu
#define C8_BLACK        0xFF000000u
#define C8_PAPER        0xE8FFFDF5u
#define C8_PAPER_SOL    0xFFFFFDF5u
#define C8_BTN_SEL      0xFFFFF2C8u
#define C8_BLUE         0xFF284C7Du
#define C8_INK          0xFF182C4Cu
#define C8_MUTED        0xFF5D6E84u
#define C8_BORDER_UNSEL 0xFF5A7CA0u
#define C8_DIM_SCRIM    0x99000000u
#define C8_TOAST_BG     0xEB182C4Cu
#define C8_GOLD         0xFFD4A040u

static int load_tex_from_dvd(const char *path, void *dst, uint32_t expected_bytes) {
    uint32_t got = 0;
    if (wii_fs_read_all(path, dst, expected_bytes, &got) != 0 || got != expected_bytes) {
        printf("render: failed load %s (%lu != %lu)\n", path, (unsigned long)got, (unsigned long)expected_bytes);
        return -1;
    }
    DCFlushRange(dst, expected_bytes);
    GX_InvalidateTexAll();
    return 0;
}

static int load_font_bin(const char *path) {
    WiiFile f;
    if (wii_fs_open(&f, path) != 0) return -1;

    if (wii_fs_read(&f, &g_font_hdr, sizeof(g_font_hdr)) != (int)sizeof(g_font_hdr) ||
        memcmp(g_font_hdr.magic, "MC2F", 4) != 0) {
        wii_fs_close(&f);
        return -1;
    }

    uint32_t bytes = g_font_hdr.glyph_count * (uint32_t)sizeof(WiiGlyph);
    g_glyphs = (WiiGlyph *)memalign(32, (bytes + 31u) & ~31u);
    if (!g_glyphs) {
        wii_fs_close(&f);
        return -1;
    }
    if (wii_fs_read(&f, g_glyphs, bytes) != (int)bytes) {
        free(g_glyphs);
        g_glyphs = NULL;
        wii_fs_close(&f);
        return -1;
    }
    wii_fs_close(&f);
    printf("render: loaded %lu glyphs\n", (unsigned long)g_font_hdr.glyph_count);
    return 0;
}

static const WiiGlyph *find_glyph(uint32_t cp) {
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

static inline uint32_t blend_4bit_argb8(uint32_t dst, uint32_t fg_rgb, uint32_t a4) {
    if (a4 == 0) return dst;
    uint32_t sa = (a4 * 255u) / 15u;
    if (sa == 255u) return 0xFF000000u | (fg_rgb & 0x00FFFFFFu);

    uint32_t da = (dst >> 24) & 0xFFu;
    uint32_t dr = (dst >> 16) & 0xFFu;
    uint32_t dg = (dst >> 8) & 0xFFu;
    uint32_t db = dst & 0xFFu;

    uint32_t fr = (fg_rgb >> 16) & 0xFFu;
    uint32_t fg = (fg_rgb >> 8) & 0xFFu;
    uint32_t fb = fg_rgb & 0xFFu;

    uint32_t inv = 255u - sa;
    uint32_t oa = sa + ((da * inv + 127u) / 255u);
    uint32_t or_ = (fr * sa + dr * inv + 127u) / 255u;
    uint32_t og = (fg * sa + dg * inv + 127u) / 255u;
    uint32_t ob = (fb * sa + db * inv + 127u) / 255u;
    if (oa > 255u) oa = 255u;
    if (or_ > 255u) or_ = 255u;
    if (og > 255u) og = 255u;
    if (ob > 255u) ob = 255u;
    return (oa << 24) | (or_ << 16) | (og << 8) | ob;
}

static void ui_fill_rect(int x, int y, int w, int h, uint32_t color) {
    if (x < 0) { w += x; x = 0; }
    if (y < 0) { h += y; y = 0; }
    if (x + w > UI_TEX_W) w = UI_TEX_W - x;
    if (y + h > UI_TEX_H) h = UI_TEX_H - y;
    if (w <= 0 || h <= 0) return;

    for (int py = y; py < y + h; py++) {
        uint32_t *row = g_ui_linear + py * UI_TEX_W + x;
        for (int px = 0; px < w; px++) {
            row[px] = color;
        }
    }
}

static void ui_stroke_rect(int x, int y, int w, int h, int thick, uint32_t color) {
    ui_fill_rect(x, y, w, thick, color);
    ui_fill_rect(x, y + h - thick, w, thick, color);
    ui_fill_rect(x, y, thick, h, color);
    ui_fill_rect(x + w - thick, y, thick, h, color);
}

static void ui_draw_panel(int x, int y, int w, int h, uint32_t fill, uint32_t border) {
    ui_fill_rect(x, y, w, h, fill);
    ui_stroke_rect(x, y, w, h, 2, border);
    ui_stroke_rect(x + 4, y + 4, w - 8, h - 8, 1, border);
}

static void ui_draw_glyph(int pen_x, int top_y, const WiiGlyph *g, uint32_t fg_rgb) {
    if (!g) return;
    int gx0 = pen_x + g->bearing_x;
    int gy0 = top_y;
    for (int cy = 0; cy < GLYPH_CELL; cy++) {
        int dy = gy0 + cy;
        if (dy < 0 || dy >= UI_TEX_H) continue;
        uint32_t *row = g_ui_linear + dy * UI_TEX_W;
        const uint8_t *src = g->bitmap + cy * (GLYPH_CELL / 2);
        for (int cx = 0; cx < GLYPH_CELL; cx += 2) {
            uint8_t byte = src[cx >> 1];
            if (!byte) continue;
            uint32_t a0 = (byte >> 4) & 0xFu;
            uint32_t a1 = byte & 0xFu;
            int dx0 = gx0 + cx;
            if (a0 && dx0 >= 0 && dx0 < UI_TEX_W) row[dx0] = blend_4bit_argb8(row[dx0], fg_rgb, a0);
            int dx1 = dx0 + 1;
            if (a1 && dx1 >= 0 && dx1 < UI_TEX_W) row[dx1] = blend_4bit_argb8(row[dx1], fg_rgb, a1);
        }
    }
}

static int measure_cp_str(const uint32_t *cps, uint32_t len) {
    int w = 0;
    for (uint32_t i = 0; i < len; i++) {
        if (cps[i] == '\n') break;
        const WiiGlyph *g = find_glyph(cps[i]);
        w += g ? g->advance : 10;
    }
    return w;
}

static uint32_t layout_cp_page(int x, int y, int max_w, int line_h,
                               const uint32_t *cps, uint32_t len, uint32_t fg_rgb,
                               int max_lines, uint32_t target_page, int draw) {
    uint32_t page = 0;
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
            if (line >= max_lines) {
                page++;
                line = 0;
                cy = y;
            }
            continue;
        }
        const WiiGlyph *g = find_glyph(cp);
        int adv = g ? g->advance : 10;
        if (cx > x && cx + adv > x + max_w) {
            cx = x;
            cy += line_h;
            line++;
            if (line >= max_lines) {
                page++;
                line = 0;
                cy = y;
            }
            if (cp == ' ') continue;
        }
        if (draw && page == target_page) {
            ui_draw_glyph(cx, cy, g, fg_rgb);
        }
        cx += adv;
    }
    return page + 1u;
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
        const WiiGlyph *g = find_glyph(cp);
        w += g ? g->advance : 10;
    }
    return w;
}

static void ui_draw_utf8(int x, int y, const char *str, uint32_t fg_rgb) {
    int cx = x;
    const char *p = str;
    uint32_t cp;
    while ((cp = next_utf8(&p)) != 0) {
        const WiiGlyph *g = find_glyph(cp);
        ui_draw_glyph(cx, y, g, fg_rgb);
        cx += g ? g->advance : 10;
    }
}

static void swizzle_ui_to_gx_rgba8(void) {
    uint8_t *dst = g_tex_ui;
    for (int ty = 0; ty < UI_TEX_H / 4; ty++) {
        for (int tx = 0; tx < UI_TEX_W / 4; tx++) {
            uint16_t *ar = (uint16_t *)dst;
            uint16_t *gb = ar + 16;
            const uint32_t *base = g_ui_linear + (ty * 4) * UI_TEX_W + (tx * 4);
            for (int dy = 0; dy < 4; dy++) {
                const uint32_t *row = base + dy * UI_TEX_W;
                for (int dx = 0; dx < 4; dx++) {
                    uint32_t px = row[dx];
                    *ar++ = (uint16_t)(px >> 16);
                    *gb++ = (uint16_t)(px & 0xFFFFu);
                }
            }
            dst += 64;
        }
    }
    DCFlushRange(g_tex_ui, UI_TEX_SZ);
    GX_InvalidateTexAll();
}

int render_init(void) {
    g_rmode = VIDEO_GetPreferredMode(NULL);

    g_xfb[0] = MEM_K0_TO_K1(SYS_AllocateFramebuffer(g_rmode));
    g_xfb[1] = MEM_K0_TO_K1(SYS_AllocateFramebuffer(g_rmode));
    VIDEO_Configure(g_rmode);
    VIDEO_SetNextFramebuffer(g_xfb[g_fb_idx]);
    VIDEO_SetBlack(TRUE);
    VIDEO_Flush();
    VIDEO_WaitVSync();
    if (g_rmode->viTVMode & VI_NON_INTERLACE) VIDEO_WaitVSync();
    g_fb_idx ^= 1;

    g_gp_fifo = memalign(32, DEFAULT_FIFO_SIZE);
    if (!g_gp_fifo) return -1;
    memset(g_gp_fifo, 0, DEFAULT_FIFO_SIZE);
    GX_Init(g_gp_fifo, DEFAULT_FIFO_SIZE);

    GXColor bg_col = { 12, 12, 16, 255 };
    GX_SetCopyClear(bg_col, 0x00FFFFFFu);
    GX_SetViewport(0, 0, g_rmode->fbWidth, g_rmode->efbHeight, 0, 1);
    f32 yscale = GX_GetYScaleFactor(g_rmode->efbHeight, g_rmode->xfbHeight);
    u32 xfbHeight = GX_SetDispCopyYScale(yscale);
    GX_SetScissor(0, 0, g_rmode->fbWidth, g_rmode->efbHeight);
    GX_SetDispCopySrc(0, 0, g_rmode->fbWidth, g_rmode->efbHeight);
    GX_SetDispCopyDst(g_rmode->fbWidth, xfbHeight);
    GX_SetCopyFilter(GX_FALSE, g_rmode->sample_pattern, GX_FALSE, g_rmode->vfilter);
    GX_SetFieldMode(g_rmode->field_rendering,
                    ((g_rmode->viHeight == 2 * g_rmode->xfbHeight) ? GX_ENABLE : GX_DISABLE));
    GX_SetPixelFmt(GX_PF_RGB8_Z24, GX_ZC_LINEAR);
    GX_SetCullMode(GX_CULL_NONE);
    GX_SetDispCopyGamma(GX_GM_1_0);

    Mtx44 ortho;
    guOrtho(ortho, 0.0f, 480.0f, 0.0f, 640.0f, 0.0f, 300.0f);
    GX_LoadProjectionMtx(ortho, GX_ORTHOGRAPHIC);

    Mtx mv;
    guMtxIdentity(mv);
    guMtxTransApply(mv, mv, 0.0f, 0.0f, -10.0f);
    GX_LoadPosMtxImm(mv, GX_PNMTX0);

    GX_SetZMode(GX_FALSE, GX_LEQUAL, GX_FALSE);
    GX_SetBlendMode(GX_BM_BLEND, GX_BL_SRCALPHA, GX_BL_INVSRCALPHA, GX_LO_CLEAR);
    GX_SetAlphaUpdate(GX_TRUE);
    GX_SetColorUpdate(GX_TRUE);

    GX_ClearVtxDesc();
    GX_SetVtxDesc(GX_VA_POS, GX_DIRECT);
    GX_SetVtxDesc(GX_VA_CLR0, GX_DIRECT);
    GX_SetVtxDesc(GX_VA_TEX0, GX_DIRECT);
    GX_SetVtxAttrFmt(GX_VTXFMT0, GX_VA_POS, GX_POS_XY, GX_F32, 0);
    GX_SetVtxAttrFmt(GX_VTXFMT0, GX_VA_CLR0, GX_CLR_RGBA, GX_RGBA8, 0);
    GX_SetVtxAttrFmt(GX_VTXFMT0, GX_VA_TEX0, GX_TEX_ST, GX_F32, 0);

    GX_SetNumChans(1);
    GX_SetChanCtrl(GX_COLOR0A0, GX_DISABLE, GX_SRC_VTX, GX_SRC_VTX, 0, GX_DF_NONE, GX_AF_NONE);
    GX_SetNumTexGens(1);
    GX_SetTexCoordGen(GX_TEXCOORD0, GX_TG_MTX2x4, GX_TG_TEX0, GX_IDENTITY);
    GX_SetNumTevStages(1);
    GX_SetTevOp(GX_TEVSTAGE0, GX_MODULATE);
    GX_SetTevOrder(GX_TEVSTAGE0, GX_TEXCOORD0, GX_TEXMAP0, GX_COLOR0A0);

    g_tex_bg   = (uint8_t *)memalign(32, BG_TEX_SZ);
    g_tex_logo = (uint8_t *)memalign(32, LOGO_TEX_SZ);
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) {
        g_tex_actors[i] = (uint8_t *)memalign(32, CH_TEX_SZ);
    }
    g_tex_ui    = (uint8_t *)memalign(32, UI_TEX_SZ);
    g_tex_qr    = (uint8_t *)memalign(32, QR_TEX_SZ);
    g_ui_linear = (uint32_t *)memalign(32, UI_TEX_SZ);

    if (!g_tex_bg || !g_tex_logo || !g_tex_ui || !g_tex_qr || !g_ui_linear ||
        !g_tex_actors[0] || !g_tex_actors[1] || !g_tex_actors[2]) {
        printf("render_init: OOM\n");
        return -1;
    }

    memset(g_ui_linear, 0, UI_TEX_SZ);
    memset(g_tex_ui, 0, UI_TEX_SZ);

    GX_InitTexObj(&g_gx_bg, g_tex_bg, BG_TEX_W, BG_TEX_H, GX_TF_RGB565, GX_CLAMP, GX_CLAMP, GX_FALSE);
    GX_InitTexObjFilterMode(&g_gx_bg, GX_LINEAR, GX_LINEAR);

    GX_InitTexObj(&g_gx_logo, g_tex_logo, LOGO_TEX_W, LOGO_TEX_H, GX_TF_RGBA8, GX_CLAMP, GX_CLAMP, GX_FALSE);
    GX_InitTexObjFilterMode(&g_gx_logo, GX_LINEAR, GX_LINEAR);

    for (int i = 0; i < MNADV_MAX_ACTORS; i++) {
        GX_InitTexObj(&g_gx_actors[i], g_tex_actors[i], CH_TEX_W, CH_TEX_H, GX_TF_RGBA8, GX_CLAMP, GX_CLAMP, GX_FALSE);
        GX_InitTexObjFilterMode(&g_gx_actors[i], GX_LINEAR, GX_LINEAR);
    }

    GX_InitTexObj(&g_gx_ui, g_tex_ui, UI_TEX_W, UI_TEX_H, GX_TF_RGBA8, GX_CLAMP, GX_CLAMP, GX_FALSE);
    GX_InitTexObjFilterMode(&g_gx_ui, GX_NEAR, GX_NEAR);

    GX_InitTexObj(&g_gx_qr, g_tex_qr, QR_TEX_W, QR_TEX_H, GX_TF_RGBA8, GX_CLAMP, GX_CLAMP, GX_FALSE);
    GX_InitTexObjFilterMode(&g_gx_qr, GX_NEAR, GX_NEAR);

    if (load_font_bin("/DATA/FONT.BIN") != 0) return -1;
    load_tex_from_dvd("/DATA/TITLELG.RAW", g_tex_logo, LOGO_TEX_SZ);
    load_tex_from_dvd("/DATA/STEAMQR.RAW", g_tex_qr, QR_TEX_SZ);
    return 0;
}

void render_shutdown(void) {
    if (g_glyphs) { free(g_glyphs); g_glyphs = NULL; }
    if (g_ui_linear) { free(g_ui_linear); g_ui_linear = NULL; }
    if (g_tex_ui) { free(g_tex_ui); g_tex_ui = NULL; }
    if (g_tex_qr) { free(g_tex_qr); g_tex_qr = NULL; }
    if (g_tex_logo) { free(g_tex_logo); g_tex_logo = NULL; }
    if (g_tex_bg) { free(g_tex_bg); g_tex_bg = NULL; }
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) {
        if (g_tex_actors[i]) { free(g_tex_actors[i]); g_tex_actors[i] = NULL; }
    }
    if (g_gp_fifo) { free(g_gp_fifo); g_gp_fifo = NULL; }
}

void render_load_title(void) {
    g_loaded_bg_id = -2;
    g_active_actor_count = 0;
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) g_loaded_char_ids[i] = -99;
    load_tex_from_dvd("/DATA/TITLEBG.RAW", g_tex_bg, BG_TEX_SZ);
}

void render_sync_scene(const WiiStory *story, const WiiUiState *ui) {
    const WiiStoryNode *n = story_node(story, ui->node_id);
    if (!n) return;

    if (n->bg_id >= 0 && n->bg_id != g_loaded_bg_id) {
        char path[64];
        snprintf(path, sizeof(path), "/DATA/BG/BG%03d.RAW", n->bg_id);
        if (load_tex_from_dvd(path, g_tex_bg, BG_TEX_SZ) == 0) {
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
            char path[64];
            snprintf(path, sizeof(path), "/DATA/CH/CH%03d.RAW", cid);
            if (load_tex_from_dvd(path, g_tex_actors[i], CH_TEX_SZ) == 0) {
                g_loaded_char_ids[i] = cid;
            }
        }
    }
}

uint32_t render_count_text_pages(const WiiStory *story, uint32_t node_id) {
    const WiiStoryNode *n = story_node(story, node_id);
    if (!n || n->text_len == 0) return 1u;
    const uint32_t *txt = story_str(story, n->text_off);
    if (!txt) return 1u;
    uint32_t pages = layout_cp_page(52, 345, DIALOGUE_MAX_W, DIALOGUE_LINE_H,
                                    txt, n->text_len, C8_INK, DIALOGUE_MAX_LINES, 0, 0);
    return pages > 0 ? pages : 1u;
}

void render_rebuild_ui(const WiiStory *story, WiiUiState *ui) {
    memset(g_ui_linear, 0, UI_TEX_SZ);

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
            int by = 262 + i * 42;
            int bw = 260;
            int bh = 34;
            int selected = (ui->title_cursor == i);
            int disabled = (i == 1 && !ui->has_save);
            uint32_t fill = selected ? C8_BTN_SEL : C8_PAPER;
            uint32_t border = selected ? C8_BLUE : C8_BORDER_UNSEL;
            uint32_t txt_rgb = disabled ? C8_MUTED : C8_INK;

            ui_draw_panel(bx, by, bw, bh, fill, border);
            int tw = measure_utf8(items[i]);
            ui_draw_utf8(bx + (bw - tw) / 2, by + 7, items[i], txt_rgb);
        }

        const char *sub = "Wii Demo (Ch.1-2)";
        int sw = measure_utf8(sub);
        ui_fill_rect(320 - sw / 2 - 12, 444, sw + 24, 24, 0xAA000000u);
        ui_draw_utf8(320 - sw / 2, 446, sub, C8_WHITE);
    } else if (ui->mode == SCREEN_GAMEPLAY) {
        const WiiStoryNode *n = story_node(story, ui->node_id);
        if (n && !ui->hide_ui) {
            if (n->choice_count > 0) {
                int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                int start_y = (cnt == 1) ? 200 : (200 - cnt * 24);
                for (int i = 0; i < cnt; i++) {
                    int bx = 130;
                    int by = start_y + i * 52;
                    int bw = 380;
                    int bh = 40;
                    int sel = (ui->choice_cursor == i);
                    ui_draw_panel(bx, by, bw, bh, sel ? C8_BTN_SEL : C8_PAPER_SOL, C8_BLUE);
                    const uint32_t *cs = story_str(story, n->choice_off[i]);
                    if (cs) {
                        int tw = measure_cp_str(cs, n->choice_len[i]);
                        int tx = bx + (bw - tw) / 2;
                        if (tx < bx + 12) tx = bx + 12;
                        layout_cp_page(tx, by + 10, bw - 24, 22, cs, n->choice_len[i], C8_INK, 1, 0, 1);
                    }
                }
            }

            if (n->speaker_len > 0) {
                const uint32_t *spk = story_str(story, n->speaker_off);
                if (spk) {
                    int sw = measure_cp_str(spk, n->speaker_len);
                    int pw = sw + 34;
                    if (pw < 120) pw = 120;
                    if (pw > 280) pw = 280;
                    ui_draw_panel(32, 302, pw, 32, C8_PAPER_SOL, C8_BLUE);
                    layout_cp_page(48, 308, pw - 28, 22, spk, n->speaker_len, C8_BLUE, 1, 0, 1);
                }
            }

            ui_draw_panel(32, 336, 576, 136, C8_PAPER, C8_BLUE);
            if (n->text_len > 0) {
                const uint32_t *txt = story_str(story, n->text_off);
                if (txt) {
                    uint32_t total_pages = layout_cp_page(52, 345, DIALOGUE_MAX_W, DIALOGUE_LINE_H,
                                                          txt, n->text_len, C8_INK,
                                                          DIALOGUE_MAX_LINES, ui->text_page, 1);
                    ui->text_pages_total = total_pages > 0 ? total_pages : 1u;
                }
            } else {
                ui->text_pages_total = 1u;
            }

            const char *hint = (ui->locale == MNADV_LOCALE_ZH)
                ? "A/2:确定  B/1:隐藏框  -/X:存档  +/Y:语言  HOME:菜单"
                : "A/2:決定  B/1:非表示  -/X:セーブ  +/Y:言語  HOME:メニュー";
            ui_draw_utf8(52, 446, hint, C8_MUTED);
            if (n->choice_count == 0 || (ui->text_page + 1u < ui->text_pages_total)) {
                ui_draw_utf8(580, 445, "▼", C8_BLUE);
            }
        }
    } else if (ui->mode == SCREEN_PAUSE) {
        ui_fill_rect(0, 0, 640, 480, C8_DIM_SCRIM);
        ui_draw_panel(150, 76, 340, 328, C8_PAPER_SOL, C8_BLUE);
        const char *hdr = "PAUSE MENU";
        int hw = measure_utf8(hdr);
        ui_draw_utf8(320 - hw / 2, 92, hdr, C8_BLUE);

        const char *opts_ja[6] = {
            "ゲームに戻る",
            "SD カードにセーブ",
            "SD カードからロード",
            "言語切替：日本語 / 简体中文",
            "Steam 製品版 (QR)",
            "タイトルへ戻る"
        };
        const char *opts_zh[6] = {
            "继续游戏（返回剧情）",
            "存档到 SD 卡",
            "从 SD 卡读取存档",
            "切换语言：日本語 / 简体中文",
            "Steam 完整版 (QR)",
            "返回标题界面"
        };
        const char **opts = (ui->locale == MNADV_LOCALE_ZH) ? opts_zh : opts_ja;
        for (int i = 0; i < 6; i++) {
            int bx = 176;
            int by = 128 + i * 40;
            int bw = 288;
            int bh = 32;
            int sel = (ui->pause_cursor == i);
            ui_draw_panel(bx, by, bw, bh, sel ? C8_BTN_SEL : C8_PAPER_SOL, sel ? C8_BLUE : 0xFF7788AAu);
            int tw = measure_utf8(opts[i]);
            ui_draw_utf8(bx + (bw - tw) / 2, by + 6, opts[i], C8_INK);
        }
    } else if (ui->mode == SCREEN_STEAM_QR) {
        ui_fill_rect(0, 0, 640, 480, C8_DIM_SCRIM);
        ui_draw_panel(36, 38, 568, 404, C8_PAPER_SOL, C8_BLUE);

        if (ui->locale == MNADV_LOCALE_ZH) {
            ui_draw_utf8(58, 60, "Steam 完整版购买指引", C8_BLUE);
            ui_fill_rect(58, 90, 290, 2, C8_BLUE);
            ui_draw_utf8(58, 106, "免费体验版（第1–2章）至此结束。", C8_INK);
            ui_draw_utf8(58, 142, "第3章起的完整剧情、高清CG、", C8_INK);
            ui_draw_utf8(58, 168, "6国语言与 Steam 成就", C8_INK);
            ui_draw_utf8(58, 194, "可在 Steam 完整版体验。", C8_INK);
            ui_draw_utf8(58, 232, "请使用手机扫描右侧二维码", C8_INK);
            ui_draw_utf8(58, 258, "前往 Steam 商店主页。", C8_INK);
            ui_draw_panel(58, 328, 524, 34, C8_BTN_SEL, C8_BLUE);
            const char *url = "https://mc2.wawe.jp/";
            int uw = measure_utf8(url);
            ui_draw_utf8(320 - uw / 2, 335, url, C8_BLUE);
            ui_draw_utf8(58, 396, "A / B / HOME：返回   +/Y：切换语言", C8_MUTED);
        } else {
            ui_draw_utf8(58, 60, "Steam 製品版のご案内", C8_BLUE);
            ui_fill_rect(58, 90, 290, 2, C8_BLUE);
            ui_draw_utf8(58, 106, "無料体験版（第1・2章）は", C8_INK);
            ui_draw_utf8(58, 132, "ここまでです。", C8_INK);
            ui_draw_utf8(58, 166, "第3章以降の物語・高画質CG・", C8_INK);
            ui_draw_utf8(58, 192, "全6言語・実績は Steam 製品版", C8_INK);
            ui_draw_utf8(58, 218, "でお楽しみいただけます。", C8_INK);
            ui_draw_utf8(58, 252, "右の QR コードをスマホで", C8_INK);
            ui_draw_utf8(58, 278, "読み取りストアページへ。", C8_INK);
            ui_draw_panel(58, 328, 524, 34, C8_BTN_SEL, C8_BLUE);
            const char *url = "https://mc2.wawe.jp/";
            int uw = measure_utf8(url);
            ui_draw_utf8(320 - uw / 2, 335, url, C8_BLUE);
            ui_draw_utf8(58, 396, "A / B / HOME：戻る   +/Y：言語切替", C8_MUTED);
        }
    }

    if (ui->toast_timer > 0 && ui->toast_msg) {
        int tw = measure_utf8(ui->toast_msg);
        int bw = tw + 36;
        int bx = 320 - bw / 2;
        ui_draw_panel(bx, 18, bw, 34, C8_TOAST_BG, C8_GOLD);
        ui_draw_utf8(bx + 18, 25, ui->toast_msg, C8_WHITE);
    }

    swizzle_ui_to_gx_rgba8();
}

static void draw_quad(GXTexObj *tex, f32 x0, f32 y0, f32 x1, f32 y1,
                      f32 u0, f32 v0, f32 u1, f32 v1, u32 rgba) {
    GX_LoadTexObj(tex, GX_TEXMAP0);
    GX_Begin(GX_QUADS, GX_VTXFMT0, 4);
    GX_Position2f32(x0, y0);
    GX_Color1u32(rgba);
    GX_TexCoord2f32(u0, v0);

    GX_Position2f32(x1, y0);
    GX_Color1u32(rgba);
    GX_TexCoord2f32(u1, v0);

    GX_Position2f32(x1, y1);
    GX_Color1u32(rgba);
    GX_TexCoord2f32(u1, v1);

    GX_Position2f32(x0, y1);
    GX_Color1u32(rgba);
    GX_TexCoord2f32(u0, v1);
    GX_End();
}

void render_frame(const WiiStory *story, const WiiUiState *ui) {
    (void)story;

    GX_SetViewport(0, 0, g_rmode->fbWidth, g_rmode->efbHeight, 0, 1);
    GX_InvVtxCache();

    /* 1. Background (640x480 RGB565) */
    draw_quad(&g_gx_bg, 0.0f, 0.0f, 640.0f, 480.0f, 0.0f, 0.0f, 1.0f, 1.0f, 0xFFFFFFFFu);

    /* 2. Title Logo or Characters */
    if (ui->mode == SCREEN_TITLE || ui->mode == SCREEN_STEAM_QR) {
        draw_quad(&g_gx_logo, 64.0f, 20.0f, 64.0f + 512.0f, 20.0f + 256.0f,
                  0.0f, 0.0f, 1.0f, 1.0f, 0xFFFFFFFFu);
    } else {
        for (int pass = 0; pass < 2; pass++) {
            for (int i = 0; i < g_active_actor_count; i++) {
                const WiiActor *a = &g_active_actors[i];
                if (a->char_id < 0) continue;
                int front = (a->flags & WII_ACTOR_FLAG_FRONT) != 0;
                if ((pass == 0 && front) || (pass == 1 && !front)) continue;

                f32 scale = (a->scale_pct > 0) ? ((f32)a->scale_pct / 100.0f) : 1.0f;
                f32 qw = 512.0f * scale;
                f32 qh = 480.0f * scale;
                f32 x0 = (f32)a->center_x_px - qw * 0.5f;
                f32 x1 = x0 + qw;
                f32 y1 = ui->hide_ui ? 480.0f : (f32)a->bottom_y_px;
                f32 y0 = y1 - qh;

                int flip   = (a->flags & WII_ACTOR_FLAG_FLIP) != 0;
                int dimmed = (a->flags & WII_ACTOR_FLAG_DIMMED) != 0;
                f32 u0 = flip ? 1.0f : 0.0f;
                f32 u1 = flip ? 0.0f : 1.0f;
                u32 rgba = dimmed ? 0xC2C2C2FFu : 0xFFFFFFFFu;
                draw_quad(&g_gx_actors[i], x0, y0, x1, y1, u0, 0.0f, u1, 1.0f, rgba);
            }
        }
    }

    /* 3. UI Overlay (640x480 RGBA8) */
    draw_quad(&g_gx_ui, 0.0f, 0.0f, 640.0f, 480.0f, 0.0f, 0.0f, 1.0f, 1.0f, 0xFFFFFFFFu);

    /* 4. Pixel-exact 200x200 Steam QR Code */
    if (ui->mode == SCREEN_STEAM_QR) {
        draw_quad(&g_gx_qr, 378.0f, 98.0f, 378.0f + 200.0f, 98.0f + 200.0f,
                  0.0f, 0.0f, 1.0f, 1.0f, 0xFFFFFFFFu);
    }

    GX_DrawDone();
    GX_CopyDisp(g_xfb[g_fb_idx], GX_TRUE);
    VIDEO_SetNextFramebuffer(g_xfb[g_fb_idx]);
    if (g_first_frame) {
        VIDEO_SetBlack(FALSE);
        g_first_frame = 0;
    }
    VIDEO_Flush();
    VIDEO_WaitVSync();
    g_fb_idx ^= 1;
}
