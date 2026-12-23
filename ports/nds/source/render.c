#include "render.h"
#include <nds.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define GLYPH_CELL         14
#define GLYPH_PACKED_BYTES 98

#define NDS_RGB(r, g, b) ((uint16_t)(0x8000u | \
    ((((uint16_t)(b) >> 3) & 31u) << 10) | \
    ((((uint16_t)(g) >> 3) & 31u) << 5)  | \
    (((uint16_t)(r) >> 3) & 31u)))

#define C_PAPER      NDS_RGB(250, 245, 228)
#define C_PAPER_BAR  NDS_RGB(238, 230, 206)
#define C_BTN_SEL    NDS_RGB(252, 232, 178)
#define C_BTN_NORM   NDS_RGB(253, 249, 236)
#define C_BTN_DIS    NDS_RGB(235, 229, 212)
#define C_BLUE       NDS_RGB(40, 76, 125)
#define C_BORDER_SUB NDS_RGB(120, 145, 178)
#define C_INK        NDS_RGB(24, 44, 76)
#define C_MUTED      NDS_RGB(110, 122, 142)
#define C_GOLD       NDS_RGB(205, 160, 68)
#define C_TOAST_BG   NDS_RGB(28, 48, 82)
#define C_WHITE      NDS_RGB(255, 255, 255)
#define C_DARK_PILL  NDS_RGB(20, 28, 42)

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t version;
    uint32_t glyph_count;
    uint32_t line_height;
} NdsFontHeader;

typedef struct __attribute__((packed)) {
    uint32_t codepoint;
    uint8_t advance;
    int8_t bearing_x;
    int8_t bearing_y;
    uint8_t pad;
    uint8_t bitmap[GLYPH_PACKED_BYTES];
} NdsGlyph;

typedef struct __attribute__((packed)) {
    char magic[4];
    uint16_t w;
    uint16_t h;
    uint16_t full_w;
    uint16_t full_h;
    uint16_t off_y;
    uint16_t is_prop;
    uint16_t pad;
} NdsCharHeader;

typedef struct __attribute__((packed)) {
    char magic[4];
    uint16_t w;
    uint16_t h;
    uint16_t pad0;
    uint16_t pad1;
} NdsImgHeader;

typedef struct {
    int16_t x, y, w, h;
    int action;
} TouchZone;

#define MAX_TOUCH_ZONES 16
static TouchZone g_zones[MAX_TOUCH_ZONES];
static int g_zone_count = 0;

static uint16_t *g_top_fb = NULL;
static uint16_t *g_sub_fb = NULL;
static uint16_t *g_scene_buf = NULL;
static uint16_t *g_bg_buf = NULL;
static uint16_t *g_title_bg = NULL;
static uint16_t *g_qr_buf = NULL;
static uint16_t *g_url_buf = NULL;

#define QR_CARD_SIZE 92

static uint16_t g_logo_w = 0, g_logo_h = 0;
static uint16_t *g_logo_rgb = NULL;
static uint8_t *g_logo_alpha = NULL;

static uint16_t *g_vram_top = NULL;
static uint16_t *g_vram_sub = NULL;

static NdsFontHeader g_font_hdr;
static NdsGlyph *g_glyphs = NULL;

static int g_loaded_bg_id = -99;
static int g_active_actor_count = 0;
static NdsActor g_active_actors[MNADV_MAX_ACTORS];
static int g_top_scene_dirty = 1;
static int g_top_dirty = 1;
static int g_sub_dirty = 1;

static void clear_zones(void) {
    g_zone_count = 0;
}

static void add_zone(int x, int y, int w, int h, int action) {
    if (g_zone_count < MAX_TOUCH_ZONES) {
        g_zones[g_zone_count].x = (int16_t)x;
        g_zones[g_zone_count].y = (int16_t)y;
        g_zones[g_zone_count].w = (int16_t)w;
        g_zones[g_zone_count].h = (int16_t)h;
        g_zones[g_zone_count].action = action;
        g_zone_count++;
    }
}

int render_hit_test(int tx, int ty) {
    for (int i = g_zone_count - 1; i >= 0; i--) {
        const TouchZone *z = &g_zones[i];
        if (tx >= z->x && tx < z->x + z->w && ty >= z->y && ty < z->y + z->h) {
            return z->action;
        }
    }
    return TOUCH_NONE;
}

static int load_exact(const char *path, void *dst, size_t bytes) {
    FILE *f = fopen(path, "rb");
    if (!f) return -1;
    size_t rd = fread(dst, 1, bytes, f);
    fclose(f);
    return (rd == bytes) ? 0 : -1;
}

static int load_font_bin(const char *path) {
    FILE *f = fopen(path, "rb");
    if (!f) return -1;
    if (fread(&g_font_hdr, sizeof(g_font_hdr), 1, f) != 1 ||
        memcmp(g_font_hdr.magic, "MC2F", 4) != 0) {
        fclose(f);
        return -1;
    }
    g_glyphs = (NdsGlyph *)malloc((size_t)g_font_hdr.glyph_count * sizeof(NdsGlyph));
    if (!g_glyphs) {
        fclose(f);
        return -1;
    }
    if (fread(g_glyphs, sizeof(NdsGlyph), g_font_hdr.glyph_count, f) != g_font_hdr.glyph_count) {
        free(g_glyphs);
        g_glyphs = NULL;
        fclose(f);
        return -1;
    }
    fclose(f);
    return 0;
}

static void load_title_logo(const char *path) {
    FILE *f = fopen(path, "rb");
    if (!f) return;
    NdsImgHeader hdr;
    if (fread(&hdr, sizeof(hdr), 1, f) == 1 && memcmp(hdr.magic, "MC2I", 4) == 0) {
        size_t px = (size_t)hdr.w * hdr.h;
        g_logo_rgb = (uint16_t *)malloc(px * 2);
        g_logo_alpha = (uint8_t *)malloc(px);
        if (g_logo_rgb && g_logo_alpha) {
            if (fread(g_logo_rgb, 2, px, f) == px && fread(g_logo_alpha, 1, px, f) == px) {
                g_logo_w = hdr.w;
                g_logo_h = hdr.h;
            } else {
                free(g_logo_rgb); g_logo_rgb = NULL;
                free(g_logo_alpha); g_logo_alpha = NULL;
            }
        }
    }
    fclose(f);
}

static const NdsGlyph *find_glyph(uint32_t cp) {
    if (!g_glyphs || g_font_hdr.glyph_count == 0) return NULL;
    uint32_t lo = 0, hi = g_font_hdr.glyph_count;
    while (lo < hi) {
        uint32_t mid = lo + ((hi - lo) >> 1);
        uint32_t mcp = g_glyphs[mid].codepoint;
        if (mcp == cp) return &g_glyphs[mid];
        if (mcp < cp) lo = mid + 1;
        else hi = mid;
    }
    return NULL;
}

static inline uint16_t blend_rgb555_a4(uint16_t dst, uint16_t fg, uint32_t a4) {
    if (a4 == 0) return dst;
    if (a4 == 15) return fg;
    uint32_t dr = dst & 31u;
    uint32_t dg = (dst >> 5) & 31u;
    uint32_t db = (dst >> 10) & 31u;
    uint32_t fr = fg & 31u;
    uint32_t fg_g = (fg >> 5) & 31u;
    uint32_t fb = (fg >> 10) & 31u;
    uint32_t inv = 15u - a4;
    uint32_t r = (fr * a4 + dr * inv + 7u) / 15u;
    uint32_t g = (fg_g * a4 + dg * inv + 7u) / 15u;
    uint32_t b = (fb * a4 + db * inv + 7u) / 15u;
    return (uint16_t)(0x8000u | (b << 10) | (g << 5) | r);
}

static inline uint16_t blend_rgb555_a8(uint16_t dst, uint16_t fg, uint32_t a8, int dimmed) {
    if (a8 < 4) return dst;
    uint32_t fr = fg & 31u;
    uint32_t fg_g = (fg >> 5) & 31u;
    uint32_t fb = (fg >> 10) & 31u;
    if (dimmed) {
        fr = (fr * 184u) >> 8;
        fg_g = (fg_g * 184u) >> 8;
        fb = (fb * 184u) >> 8;
    }
    if (a8 >= 252) {
        return (uint16_t)(0x8000u | (fb << 10) | (fg_g << 5) | fr);
    }
    uint32_t dr = dst & 31u;
    uint32_t dg = (dst >> 5) & 31u;
    uint32_t db = (dst >> 10) & 31u;
    uint32_t inv = 255u - a8;
    uint32_t r = (fr * a8 + dr * inv) >> 8;
    uint32_t g = (fg_g * a8 + dg * inv) >> 8;
    uint32_t b = (fb * a8 + db * inv) >> 8;
    return (uint16_t)(0x8000u | (b << 10) | (g << 5) | r);
}

static void fb_fill_rect(uint16_t *fb, int x, int y, int w, int h, uint16_t color) {
    if (x < 0) { w += x; x = 0; }
    if (y < 0) { h += y; y = 0; }
    if (x + w > NDS_SCREEN_W) w = NDS_SCREEN_W - x;
    if (y + h > NDS_SCREEN_H) h = NDS_SCREEN_H - y;
    if (w <= 0 || h <= 0) return;

    for (int py = y; py < y + h; py++) {
        uint16_t *row = fb + py * NDS_SCREEN_W + x;
        for (int px = 0; px < w; px++) {
            row[px] = color;
        }
    }
}

static void fb_fill_rect_alpha(uint16_t *fb, int x, int y, int w, int h, uint16_t fg, uint32_t alpha8) {
    if (x < 0) { w += x; x = 0; }
    if (y < 0) { h += y; y = 0; }
    if (x + w > NDS_SCREEN_W) w = NDS_SCREEN_W - x;
    if (y + h > NDS_SCREEN_H) h = NDS_SCREEN_H - y;
    if (w <= 0 || h <= 0) return;

    uint32_t fr = fg & 31u;
    uint32_t fg_g = (fg >> 5) & 31u;
    uint32_t fb_c = (fg >> 10) & 31u;
    uint32_t inv = 255u - alpha8;
    for (int py = y; py < y + h; py++) {
        uint16_t *row = fb + py * NDS_SCREEN_W + x;
        for (int px = 0; px < w; px++) {
            uint16_t dst = row[px];
            uint32_t dr = dst & 31u;
            uint32_t dg = (dst >> 5) & 31u;
            uint32_t db = (dst >> 10) & 31u;
            uint32_t r = (fr * alpha8 + dr * inv) >> 8;
            uint32_t g = (fg_g * alpha8 + dg * inv) >> 8;
            uint32_t b = (fb_c * alpha8 + db * inv) >> 8;
            row[px] = (uint16_t)(0x8000u | (b << 10) | (g << 5) | r);
        }
    }
}

static void fb_stroke_rect(uint16_t *fb, int x, int y, int w, int h, int thick, uint16_t color) {
    fb_fill_rect(fb, x, y, w, thick, color);
    fb_fill_rect(fb, x, y + h - thick, w, thick, color);
    fb_fill_rect(fb, x, y, thick, h, color);
    fb_fill_rect(fb, x + w - thick, y, thick, h, color);
}

static void fb_draw_panel(uint16_t *fb, int x, int y, int w, int h, uint16_t fill, uint16_t border) {
    fb_fill_rect(fb, x, y, w, h, fill);
    fb_stroke_rect(fb, x, y, w, h, 1, border);
    if (w > 6 && h > 6) {
        fb_stroke_rect(fb, x + 2, y + 2, w - 4, h - 4, 1, border);
    }
}

static void fb_draw_btn(uint16_t *fb, int x, int y, int w, int h, uint16_t fill, uint16_t border) {
    fb_fill_rect(fb, x, y, w, h, fill);
    fb_stroke_rect(fb, x, y, w, h, 1, border);
}

static void fb_draw_glyph(uint16_t *fb, int pen_x, int top_y, const NdsGlyph *g, uint16_t fg) {
    if (!g) return;
    int gx0 = pen_x + g->bearing_x;
    for (int cy = 0; cy < GLYPH_CELL; cy++) {
        int dy = top_y + cy;
        if (dy < 0 || dy >= NDS_SCREEN_H) continue;
        uint16_t *row = fb + dy * NDS_SCREEN_W;
        const uint8_t *src = g->bitmap + cy * (GLYPH_CELL / 2);
        for (int cx = 0; cx < GLYPH_CELL; cx += 2) {
            uint8_t b = src[cx >> 1];
            if (!b) continue;
            uint32_t a0 = (b >> 4) & 0xF;
            uint32_t a1 = b & 0xF;
            int dx0 = gx0 + cx;
            if (a0 && dx0 >= 0 && dx0 < NDS_SCREEN_W) row[dx0] = blend_rgb555_a4(row[dx0], fg, a0);
            int dx1 = dx0 + 1;
            if (a1 && dx1 >= 0 && dx1 < NDS_SCREEN_W) row[dx1] = blend_rgb555_a4(row[dx1], fg, a1);
        }
    }
}

static int measure_cp_str(const uint32_t *cps, uint32_t len) {
    int w = 0;
    for (uint32_t i = 0; i < len; i++) {
        if (cps[i] == '\n') break;
        const NdsGlyph *g = find_glyph(cps[i]);
        w += g ? g->advance : 6;
    }
    return w;
}

static uint32_t next_utf8(const char **p) {
    const uint8_t *s = (const uint8_t *)*p;
    if (*s == 0) return 0;
    uint32_t cp;
    if (s[0] < 0x80) {
        cp = s[0]; *p += 1;
    } else if ((s[0] & 0xE0) == 0xC0 && s[1]) {
        cp = ((s[0] & 0x1Fu) << 6) | (s[1] & 0x3Fu); *p += 2;
    } else if ((s[0] & 0xF0) == 0xE0 && s[1] && s[2]) {
        cp = ((s[0] & 0x0Fu) << 12) | ((s[1] & 0x3Fu) << 6) | (s[2] & 0x3Fu); *p += 3;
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
        const NdsGlyph *g = find_glyph(cp);
        w += g ? g->advance : 6;
    }
    return w;
}

static void fb_draw_utf8(uint16_t *fb, int x, int y, const char *str, uint16_t fg) {
    int cx = x;
    const char *p = str;
    uint32_t cp;
    while ((cp = next_utf8(&p)) != 0) {
        const NdsGlyph *g = find_glyph(cp);
        fb_draw_glyph(fb, cx, y, g, fg);
        cx += g ? g->advance : 6;
    }
}

static void fb_draw_cp_line(uint16_t *fb, int x, int y, int max_w, const uint32_t *cps, uint32_t len, uint16_t fg) {
    int cx = x;
    for (uint32_t i = 0; i < len; i++) {
        uint32_t cp = cps[i];
        if (cp == '\r' || cp == '\n') break;
        const NdsGlyph *g = find_glyph(cp);
        int adv = g ? g->advance : 6;
        if (cx + adv > x + max_w) break;
        fb_draw_glyph(fb, cx, y, g, fg);
        cx += adv;
    }
}

static int is_kinsoku_end_punct(uint32_t cp) {
    return cp == 0x3002 /* 。 */ || cp == 0x3001 /* 、 */ ||
           cp == 0xFF0C /* ， */ || cp == 0xFF0E /* ． */ ||
           cp == 0xFF01 /* ！ */ || cp == 0xFF1F /* ？ */ ||
           cp == 0x300D /* 」 */ || cp == 0x300F /* 』 */ ||
           cp == 0xFF09 /* ） */ || cp == 0x3011 /* 】 */ ||
           cp == 0x300B /* 》 */ || cp == 0x3009 /* 〉 */ ||
           cp == '.' || cp == ',' || cp == '!' || cp == '?';
}

static uint32_t compute_pages(const uint32_t *cps, uint32_t len, int max_w, int max_lines,
                              uint32_t *out_starts, uint32_t max_pages) {
    if (!cps || len == 0) {
        out_starts[0] = 0;
        return 1;
    }
    uint32_t pages = 0;
    uint32_t i = 0;
    while (i < len && pages < max_pages) {
        out_starts[pages++] = i;
        int cx = 0;
        int line = 0;
        while (i < len) {
            uint32_t cp = cps[i];
            if (cp == '\r') { i++; continue; }
            if (cp == '\n') {
                i++;
                cx = 0;
                line++;
                if (line >= max_lines) break;
                continue;
            }
            const NdsGlyph *g = find_glyph(cp);
            int adv = g ? g->advance : 6;
            int limit = is_kinsoku_end_punct(cp) ? (max_w + 8) : max_w;
            if (cx > 0 && cx + adv > limit) {
                cx = 0;
                line++;
                if (line >= max_lines) break;
                if (cp == ' ') { i++; continue; }
            }
            cx += adv;
            i++;
        }
    }
    if (pages == 0) {
        out_starts[0] = 0;
        pages = 1;
    }
    return pages;
}

static void fb_draw_cp_page(uint16_t *fb, int x, int y, int max_w, int line_h,
                            const uint32_t *cps, uint32_t len, uint32_t start_idx,
                            uint16_t fg, int max_lines) {
    int cx = x;
    int cy = y;
    int line = 0;
    for (uint32_t i = start_idx; i < len; i++) {
        uint32_t cp = cps[i];
        if (cp == '\r') continue;
        if (cp == '\n') {
            cx = x;
            cy += line_h;
            line++;
            if (line >= max_lines) break;
            continue;
        }
        const NdsGlyph *g = find_glyph(cp);
        int adv = g ? g->advance : 6;
        int limit = is_kinsoku_end_punct(cp) ? (max_w + 8) : max_w;
        if (cx > x && cx + adv > x + limit) {
            cx = x;
            cy += line_h;
            line++;
            if (line >= max_lines) break;
            if (cp == ' ') continue;
        }
        fb_draw_glyph(fb, cx, cy, g, fg);
        cx += adv;
    }
}

static void draw_char_on_top(const NdsActor *a) {
    char path[48];
    snprintf(path, sizeof(path), "nitro:/CH/CH%03d.BIN", a->char_id);
    FILE *f = fopen(path, "rb");
    if (!f) return;

    NdsCharHeader hdr;
    if (fread(&hdr, sizeof(hdr), 1, f) != 1 || memcmp(hdr.magic, "MC2C", 4) != 0) {
        fclose(f);
        return;
    }

    size_t px = (size_t)hdr.w * hdr.h;
    uint16_t *rgb = (uint16_t *)malloc(px * 2);
    uint8_t *alpha = (uint8_t *)malloc(px);
    if (!rgb || !alpha) {
        free(rgb);
        free(alpha);
        fclose(f);
        return;
    }
    if (fread(rgb, 2, px, f) != px || fread(alpha, 1, px, f) != px) {
        free(rgb);
        free(alpha);
        fclose(f);
        return;
    }
    fclose(f);

    int scale_pct = (a->scale_pct > 0) ? a->scale_pct : 100;
    int dst_w = (hdr.w * scale_pct + 50) / 100;
    int dst_h = (hdr.h * scale_pct + 50) / 100;
    if (dst_w < 1) dst_w = 1;
    if (dst_h < 1) dst_h = 1;

    int x0 = a->center_x_px - dst_w / 2;
    int y0 = a->bottom_y_px - dst_h;
    int flip = (a->flags & NDS_ACTOR_FLAG_FLIP) != 0;
    int dimmed = (a->flags & NDS_ACTOR_FLAG_DIMMED) != 0;

    uint32_t step_x = ((uint32_t)hdr.w << 16) / (uint32_t)dst_w;
    uint32_t step_y = ((uint32_t)hdr.h << 16) / (uint32_t)dst_h;

    int dx_start = (x0 < 0) ? -x0 : 0;
    int dx_end = (x0 + dst_w > NDS_SCREEN_W) ? (NDS_SCREEN_W - x0) : dst_w;

    for (int dy = 0; dy < dst_h; dy++) {
        int py = y0 + dy;
        if (py < 0 || py >= NDS_SCREEN_H) continue;
        int sy = (dst_h == hdr.h) ? dy : (int)((dy * step_y) >> 16);
        if (sy >= hdr.h) sy = hdr.h - 1;
        uint16_t *dst_row = g_scene_buf + py * NDS_SCREEN_W + x0;
        const uint16_t *src_rgb_row = rgb + sy * hdr.w;
        const uint8_t *src_a_row = alpha + sy * hdr.w;

        if (dst_w == hdr.w) {
            for (int dx = dx_start; dx < dx_end; dx++) {
                int sx = flip ? (hdr.w - 1 - dx) : dx;
                uint8_t a8 = src_a_row[sx];
                if (a8 >= 8) {
                    dst_row[dx] = blend_rgb555_a8(dst_row[dx], src_rgb_row[sx], a8, dimmed);
                }
            }
        } else {
            uint32_t acc_x = (uint32_t)dx_start * step_x;
            for (int dx = dx_start; dx < dx_end; dx++) {
                int sx = (int)(acc_x >> 16);
                acc_x += step_x;
                if (sx >= hdr.w) sx = hdr.w - 1;
                if (flip) sx = hdr.w - 1 - sx;
                uint8_t a8 = src_a_row[sx];
                if (a8 >= 8) {
                    dst_row[dx] = blend_rgb555_a8(dst_row[dx], src_rgb_row[sx], a8, dimmed);
                }
            }
        }
    }

    free(rgb);
    free(alpha);
}

int render_init(void) {
    lcdMainOnTop();

    videoSetMode(MODE_5_2D);
    videoSetModeSub(MODE_5_2D);

    vramSetBankA(VRAM_A_MAIN_BG);
    vramSetBankC(VRAM_C_SUB_BG);

    int bg_top = bgInit(2, BgType_Bmp16, BgSize_B16_256x256, 0, 0);
    int bg_sub = bgInitSub(2, BgType_Bmp16, BgSize_B16_256x256, 0, 0);
    g_vram_top = bgGetGfxPtr(bg_top);
    g_vram_sub = bgGetGfxPtr(bg_sub);

    size_t fb_sz = NDS_SCREEN_W * NDS_SCREEN_H * 2;
    g_top_fb = (uint16_t *)malloc(fb_sz);
    g_sub_fb = (uint16_t *)malloc(fb_sz);
    g_scene_buf = (uint16_t *)malloc(fb_sz);
    g_bg_buf = (uint16_t *)malloc(fb_sz);
    g_title_bg = (uint16_t *)malloc(fb_sz);
    g_qr_buf = (uint16_t *)malloc(QR_CARD_SIZE * QR_CARD_SIZE * 2);
    g_url_buf = (uint16_t *)malloc(232 * 22 * 2);

    if (!g_top_fb || !g_sub_fb || !g_scene_buf || !g_bg_buf || !g_title_bg || !g_qr_buf || !g_url_buf) {
        return -1;
    }

    if (load_font_bin("nitro:/FONT.BIN") != 0) return -1;
    load_exact("nitro:/TITLEBG.BIN", g_title_bg, fb_sz);
    load_exact("nitro:/STEAMQR.BIN", g_qr_buf, QR_CARD_SIZE * QR_CARD_SIZE * 2);
    load_exact("nitro:/STEAMURL.BIN", g_url_buf, 232 * 22 * 2);
    load_title_logo("nitro:/TITLELG.BIN");

    memcpy(g_bg_buf, g_title_bg, fb_sz);
    memcpy(g_scene_buf, g_title_bg, fb_sz);
    memcpy(g_top_fb, g_title_bg, fb_sz);
    fb_fill_rect(g_sub_fb, 0, 0, NDS_SCREEN_W, NDS_SCREEN_H, C_PAPER);
    g_top_dirty = 1;
    g_sub_dirty = 1;
    return 0;
}

void render_shutdown(void) {
    free(g_glyphs); g_glyphs = NULL;
    free(g_logo_rgb); g_logo_rgb = NULL;
    free(g_logo_alpha); g_logo_alpha = NULL;
    free(g_top_fb); g_top_fb = NULL;
    free(g_sub_fb); g_sub_fb = NULL;
    free(g_scene_buf); g_scene_buf = NULL;
    free(g_bg_buf); g_bg_buf = NULL;
    free(g_title_bg); g_title_bg = NULL;
    free(g_qr_buf); g_qr_buf = NULL;
    free(g_url_buf); g_url_buf = NULL;
}

void render_load_title(void) {
    g_loaded_bg_id = -2;
    g_active_actor_count = 0;
    g_top_scene_dirty = 1;
    memcpy(g_bg_buf, g_title_bg, NDS_SCREEN_W * NDS_SCREEN_H * 2);
    g_top_dirty = 1;
}

void render_sync_scene(const NdsStory *story, NdsUiState *ui) {
    const NdsStoryNode *n = story_node(story, ui->node_id);
    if (!n) return;

    int changed = 0;
    if (n->bg_id >= 0 && n->bg_id != g_loaded_bg_id) {
        char path[48];
        snprintf(path, sizeof(path), "nitro:/BG/BG%03d.BIN", n->bg_id);
        if (load_exact(path, g_bg_buf, NDS_SCREEN_W * NDS_SCREEN_H * 2) == 0) {
            g_loaded_bg_id = n->bg_id;
            changed = 1;
        }
    }

    int count = n->actor_count;
    if (count > MNADV_MAX_ACTORS) count = MNADV_MAX_ACTORS;
    if (count != g_active_actor_count) {
        changed = 1;
    } else {
        for (int i = 0; i < count; i++) {
            if (memcmp(&g_active_actors[i], &n->actors[i], sizeof(NdsActor)) != 0) {
                changed = 1;
                break;
            }
        }
    }

    g_active_actor_count = count;
    for (int i = 0; i < count; i++) {
        g_active_actors[i] = n->actors[i];
    }

    /* Precompute text pagination for single-screen landscape dialogue box */
    if (n->text_len > 0) {
        const uint32_t *txt = story_str(story, n->text_off);
        ui->text_page_count = compute_pages(txt, n->text_len, 236, 3,
                                            ui->page_starts, MNADV_MAX_TEXT_PAGES);
    } else {
        ui->page_starts[0] = 0;
        ui->text_page_count = 1;
    }
    if (ui->text_page >= ui->text_page_count) {
        ui->text_page = 0;
    }

    if (changed) {
        g_top_scene_dirty = 1;
    }
}

void render_rebuild_top(const NdsStory *story, const NdsUiState *ui) {
    if (ui->mode == SCREEN_TITLE) {
        g_top_scene_dirty = 1;
        memcpy(g_top_fb, g_title_bg, NDS_SCREEN_W * NDS_SCREEN_H * 2);
        if (g_logo_rgb && g_logo_alpha) {
            int lx = (NDS_SCREEN_W - g_logo_w) / 2;
            int ly = 4;
            for (int y = 0; y < g_logo_h; y++) {
                int py = ly + y;
                if (py < 0 || py >= NDS_SCREEN_H) continue;
                uint16_t *drow = g_top_fb + py * NDS_SCREEN_W;
                const uint16_t *srgb = g_logo_rgb + y * g_logo_w;
                const uint8_t *sa = g_logo_alpha + y * g_logo_w;
                for (int x = 0; x < g_logo_w; x++) {
                    int px = lx + x;
                    if (px < 0 || px >= NDS_SCREEN_W) continue;
                    if (sa[x] >= 8) {
                        drow[px] = blend_rgb555_a8(drow[px], srgb[x], sa[x], 0);
                    }
                }
            }
        }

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
            int bx = 56;
            int by = 80 + i * 23;
            int bw = 144;
            int bh = 20;
            int sel = (ui->title_cursor == i);
            int dis = (i == 1 && !ui->has_save);
            uint16_t fill = sel ? C_BTN_SEL : (dis ? C_BTN_DIS : C_BTN_NORM);
            uint16_t border = sel ? C_BLUE : C_BORDER_SUB;
            uint16_t txt_fg = dis ? C_MUTED : C_INK;

            fb_draw_btn(g_top_fb, bx, by, bw, bh, fill, border);
            if (sel) {
                fb_stroke_rect(g_top_fb, bx + 1, by + 1, bw - 2, bh - 2, 1, C_GOLD);
            }
            int tw = measure_utf8(items[i]);
            fb_draw_utf8(g_top_fb, bx + (bw - tw) / 2, by + 3, items[i], txt_fg);
        }

        const char *badge = "Nintendo DS Free Edition (Ch.1-2)";
        int bw = measure_utf8(badge);
        int bx = (NDS_SCREEN_W - bw) / 2 - 8;
        fb_fill_rect(g_top_fb, bx, 174, bw + 16, 16, C_DARK_PILL);
        fb_stroke_rect(g_top_fb, bx, 174, bw + 16, 16, 1, C_GOLD);
        fb_draw_utf8(g_top_fb, (NDS_SCREEN_W - bw) / 2, 175, badge, C_WHITE);
    } else if (ui->mode == SCREEN_STEAM_QR) {
        g_top_scene_dirty = 1;
        /* Dimmed title background */
        for (int i = 0; i < NDS_SCREEN_W * NDS_SCREEN_H; i++) {
            uint16_t c = g_title_bg[i];
            uint32_t r = ((c & 31u) * 100u) >> 8;
            uint32_t g = (((c >> 5) & 31u) * 100u) >> 8;
            uint32_t b = (((c >> 10) & 31u) * 100u) >> 8;
            g_top_fb[i] = (uint16_t)(0x8000u | (b << 10) | (g << 5) | r);
        }
        fb_draw_panel(g_top_fb, 6, 6, 244, 180, C_PAPER, C_BLUE);

        if (ui->locale == MNADV_LOCALE_ZH) {
            fb_draw_utf8(g_top_fb, 12, 11, "Steam 完整版购买指引", C_BLUE);
            fb_fill_rect(g_top_fb, 12, 27, 134, 1, C_BLUE);
            fb_draw_utf8(g_top_fb, 12, 34, "免费体验版(第1–2章)", C_INK);
            fb_draw_utf8(g_top_fb, 12, 50, "至此结束。", C_INK);
            fb_draw_utf8(g_top_fb, 12, 68, "第3章起完整剧情、", C_INK);
            fb_draw_utf8(g_top_fb, 12, 84, "高清CG、6国语言", C_INK);
            fb_draw_utf8(g_top_fb, 12, 100, "与成就请扫右侧二维码", C_BLUE);
            fb_draw_utf8(g_top_fb, 12, 164, "A/B：返回   Y：切换语言", C_MUTED);
        } else {
            fb_draw_utf8(g_top_fb, 12, 11, "Steam 製品版のご案内", C_BLUE);
            fb_fill_rect(g_top_fb, 12, 27, 134, 1, C_BLUE);
            fb_draw_utf8(g_top_fb, 12, 34, "無料体験版(第1・2章)", C_INK);
            fb_draw_utf8(g_top_fb, 12, 50, "はここまでです。", C_INK);
            fb_draw_utf8(g_top_fb, 12, 68, "第3章以降の物語と", C_INK);
            fb_draw_utf8(g_top_fb, 12, 84, "高画質CG・全6言語・", C_INK);
            fb_draw_utf8(g_top_fb, 12, 100, "実績は右のQRから！", C_BLUE);
            fb_draw_utf8(g_top_fb, 12, 164, "A/B：戻る   Y：言語切替", C_MUTED);
        }

        /* Blit 92x92 1:1 pixel-exact QR card (75x75 3px/module QR + white quiet zone) */
        const int qx = 154, qy = 33;
        for (int y = 0; y < QR_CARD_SIZE; y++) {
            memcpy(g_top_fb + (qy + y) * NDS_SCREEN_W + qx,
                   g_qr_buf + y * QR_CARD_SIZE, QR_CARD_SIZE * 2);
        }

        /* Crisp 232x22 URL badge displaying https://mc2.wawe.jp/ */
        for (int y = 0; y < 22; y++) {
            memcpy(g_top_fb + (135 + y) * NDS_SCREEN_W + 12, g_url_buf + y * 232, 232 * 2);
        }
    } else {
        /* Rebuild cached background + stage actors only when scene changed */
        if (g_top_scene_dirty) {
            g_top_scene_dirty = 0;
            memcpy(g_scene_buf, g_bg_buf, NDS_SCREEN_W * NDS_SCREEN_H * 2);
            for (int i = 0; i < g_active_actor_count; i++) {
                const NdsActor *a = &g_active_actors[i];
                if (a->char_id >= 0 && !(a->flags & NDS_ACTOR_FLAG_FRONT)) {
                    draw_char_on_top(a);
                }
            }
            for (int i = 0; i < g_active_actor_count; i++) {
                const NdsActor *a = &g_active_actors[i];
                if (a->char_id >= 0 && (a->flags & NDS_ACTOR_FLAG_FRONT)) {
                    draw_char_on_top(a);
                }
            }
        }

        memcpy(g_top_fb, g_scene_buf, NDS_SCREEN_W * NDS_SCREEN_H * 2);

        if (ui->mode == SCREEN_GAMEPLAY && !ui->hide_ui) {
            const NdsStoryNode *n = story_node(story, ui->node_id);
            if (n) {
                /* Floating choice buttons above dialogue box */
                if (n->choice_count > 0) {
                    int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                    int bh = 20;
                    int gap = 3;
                    int start_y = 104 - (cnt * bh + (cnt - 1) * gap);
                    if (start_y < 14) start_y = 14;
                    for (int i = 0; i < cnt; i++) {
                        int bx = 22;
                        int by = start_y + i * (bh + gap);
                        int bw = 212;
                        int sel = (ui->choice_cursor == i);
                        fb_draw_btn(g_top_fb, bx, by, bw, bh,
                                    sel ? C_BTN_SEL : C_BTN_NORM,
                                    sel ? C_BLUE : C_BORDER_SUB);
                        const uint32_t *cs = story_str(story, n->choice_off[i]);
                        if (cs) {
                            int tw = measure_cp_str(cs, n->choice_len[i]);
                            int tx = bx + (bw - tw) / 2;
                            if (tx < bx + 6) tx = bx + 6;
                            fb_draw_cp_line(g_top_fb, tx, by + 3, bw - 12, cs, n->choice_len[i], C_INK);
                        }
                    }
                }

                /* Speaker nameplate tab */
                if (n->speaker_len > 0) {
                    const uint32_t *spk = story_str(story, n->speaker_off);
                    if (spk) {
                        int sw = measure_cp_str(spk, n->speaker_len);
                        int pw = sw + 16;
                        if (pw < 60) pw = 60;
                        if (pw > 156) pw = 156;
                        fb_draw_btn(g_top_fb, 6, 108, pw, 17, C_PAPER, C_BLUE);
                        fb_draw_cp_line(g_top_fb, 14, 109, pw - 16, spk, n->speaker_len, C_BLUE);
                    }
                }

                /* Multi-page indicator */
                if (ui->text_page_count > 1) {
                    char pbuf[16];
                    snprintf(pbuf, sizeof(pbuf), "%lu/%lu",
                             (unsigned long)(ui->text_page + 1),
                             (unsigned long)ui->text_page_count);
                    int pw = measure_utf8(pbuf);
                    fb_draw_btn(g_top_fb, 250 - pw - 10, 109, pw + 10, 16, C_PAPER, C_BORDER_SUB);
                    fb_draw_utf8(g_top_fb, 250 - pw - 5, 110, pbuf, C_MUTED);
                }

                /* Translucent parchment dialogue panel at bottom of landscape screen */
                fb_fill_rect_alpha(g_top_fb, 4, 125, 248, 63, C_PAPER, 214);
                fb_stroke_rect(g_top_fb, 4, 125, 248, 63, 1, C_BLUE);
                fb_stroke_rect(g_top_fb, 6, 127, 244, 59, 1, C_BORDER_SUB);

                if (n->text_len > 0) {
                    const uint32_t *txt = story_str(story, n->text_off);
                    if (txt) {
                        uint32_t start = (ui->text_page < ui->text_page_count)
                            ? ui->page_starts[ui->text_page] : 0;
                        fb_draw_cp_page(g_top_fb, 10, 129, 236, 14, txt, n->text_len,
                                        start, C_INK, 3);
                    }
                }

                const char *hint = (ui->locale == MNADV_LOCALE_ZH)
                    ? "A:确定 B:隐藏 X:存档 Y:语言 START:菜单"
                    : "A:次へ B:非表示 X:保存 Y:言語 START";
                fb_draw_utf8(g_top_fb, 10, 172, hint, C_MUTED);
                if (n->choice_count == 0) {
                    fb_draw_utf8(g_top_fb, 236, 172, "▼", C_BLUE);
                }
            }
        } else if (ui->mode == SCREEN_PAUSE) {
            for (int i = 0; i < NDS_SCREEN_W * NDS_SCREEN_H; i++) {
                uint16_t c = g_top_fb[i];
                uint32_t r = ((c & 31u) * 115u) >> 8;
                uint32_t g = (((c >> 5) & 31u) * 115u) >> 8;
                uint32_t b = (((c >> 10) & 31u) * 115u) >> 8;
                g_top_fb[i] = (uint16_t)(0x8000u | (b << 10) | (g << 5) | r);
            }
            fb_draw_panel(g_top_fb, 28, 7, 200, 178, C_PAPER, C_BLUE);
            const char *hdr = "PAUSE MENU";
            int hw = measure_utf8(hdr);
            fb_draw_utf8(g_top_fb, (NDS_SCREEN_W - hw) / 2, 11, hdr, C_BLUE);

            const char *opts_ja[6] = {
                "ゲームに戻る",
                "セーブ (mnadv_demo.sav)",
                "ロード",
                "言語切替：日本語 / 简体中文",
                "Steam 製品版 (QR)",
                "タイトルへ戻る"
            };
            const char *opts_zh[6] = {
                "继续游戏（返回剧情）",
                "保存进度 (mnadv_demo.sav)",
                "读取存档",
                "切换语言：日本語 / 简体中文",
                "Steam 完整版 (QR)",
                "返回标题界面"
            };
            const char **opts = (ui->locale == MNADV_LOCALE_ZH) ? opts_zh : opts_ja;

            for (int i = 0; i < 6; i++) {
                int bx = 38;
                int by = 28 + i * 25;
                int bw = 180;
                int bh = 21;
                int sel = (ui->pause_cursor == i);
                fb_draw_btn(g_top_fb, bx, by, bw, bh,
                            sel ? C_BTN_SEL : C_BTN_NORM,
                            sel ? C_BLUE : C_BORDER_SUB);
                int tw = measure_utf8(opts[i]);
                fb_draw_utf8(g_top_fb, bx + (bw - tw) / 2, by + 3, opts[i], C_INK);
            }
        }
    }

    if (ui->toast_timer > 0 && ui->toast_msg) {
        int tw = measure_utf8(ui->toast_msg);
        int bw = tw + 18;
        int bx = (NDS_SCREEN_W - bw) / 2;
        fb_draw_btn(g_top_fb, bx, 6, bw, 19, C_TOAST_BG, C_GOLD);
        fb_draw_utf8(g_top_fb, bx + 9, 9, ui->toast_msg, C_WHITE);
    }

    g_top_dirty = 1;
}

void render_rebuild_sub(const NdsStory *story, NdsUiState *ui) {
    clear_zones();
    fb_fill_rect(g_sub_fb, 0, 0, NDS_SCREEN_W, NDS_SCREEN_H, C_PAPER_BAR);

    if (ui->mode == SCREEN_TITLE) {
        fb_draw_panel(g_sub_fb, 6, 6, 244, 180, C_PAPER, C_BLUE);

        const char *sub = (ui->locale == MNADV_LOCALE_ZH)
            ? "蒙古志Ⅱ：崇正学堂篇"
            : "モンゴルの風 ― 崇正学堂編 ―";
        int sw = measure_utf8(sub);
        fb_draw_utf8(g_sub_fb, (NDS_SCREEN_W - sw) / 2, 16, sub, C_BLUE);
        fb_fill_rect(g_sub_fb, 24, 34, 208, 1, C_BORDER_SUB);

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
            int bx = 28;
            int by = 44 + i * 33;
            int bw = 200;
            int bh = 27;
            int sel = (ui->title_cursor == i);
            int dis = (i == 1 && !ui->has_save);
            uint16_t fill = sel ? C_BTN_SEL : (dis ? C_BTN_DIS : C_BTN_NORM);
            uint16_t border = sel ? C_BLUE : C_BORDER_SUB;
            uint16_t txt_fg = dis ? C_MUTED : C_INK;

            fb_draw_btn(g_sub_fb, bx, by, bw, bh, fill, border);
            if (sel) {
                fb_stroke_rect(g_sub_fb, bx + 1, by + 1, bw - 2, bh - 2, 1, C_GOLD);
            }
            int tw = measure_utf8(items[i]);
            fb_draw_utf8(g_sub_fb, bx + (bw - tw) / 2, by + 6, items[i], txt_fg);
            add_zone(bx, by, bw, bh, TOUCH_TITLE_0 + i);
        }
    } else if (ui->mode == SCREEN_GAMEPLAY) {
        const NdsStoryNode *n = story_node(story, ui->node_id);
        if (ui->hide_ui) {
            fb_draw_panel(g_sub_fb, 10, 56, 236, 80, C_PAPER, C_BLUE);
            const char *msg = (ui->locale == MNADV_LOCALE_ZH)
                ? "[界面已隐藏] 点击屏幕 / 按B恢复"
                : "[UI非表示中] タップ / B で戻る";
            int mw = measure_utf8(msg);
            fb_draw_utf8(g_sub_fb, (NDS_SCREEN_W - mw) / 2, 89, msg, C_INK);
            add_zone(0, 0, NDS_SCREEN_W, NDS_SCREEN_H, TOUCH_UNHIDE);
        } else if (n) {
            /* Speaker nameplate tab */
            if (n->speaker_len > 0) {
                const uint32_t *spk = story_str(story, n->speaker_off);
                if (spk) {
                    int sw = measure_cp_str(spk, n->speaker_len);
                    int pw = sw + 20;
                    if (pw < 72) pw = 72;
                    if (pw > 180) pw = 180;
                    fb_draw_btn(g_sub_fb, 6, 3, pw, 19, C_PAPER, C_BLUE);
                    fb_draw_cp_line(g_sub_fb, 16, 6, pw - 20, spk, n->speaker_len, C_BLUE);
                }
            }

            /* Page badge if multi-page */
            if (ui->text_page_count > 1) {
                char pbuf[16];
                snprintf(pbuf, sizeof(pbuf), "%lu/%lu",
                         (unsigned long)(ui->text_page + 1),
                         (unsigned long)ui->text_page_count);
                int pw = measure_utf8(pbuf);
                fb_draw_btn(g_sub_fb, 250 - pw - 12, 3, pw + 12, 18, C_PAPER, C_BORDER_SUB);
                fb_draw_utf8(g_sub_fb, 250 - pw - 6, 5, pbuf, C_MUTED);
            }

            /* Main parchment dialogue panel */
            fb_draw_panel(g_sub_fb, 5, 22, 246, 141, C_PAPER, C_BLUE);

            if (n->text_len > 0) {
                const uint32_t *txt = story_str(story, n->text_off);
                if (txt) {
                    int max_lines = (n->choice_count > 0) ? 3 : 8;
                    uint32_t start = (ui->text_page < ui->text_page_count)
                        ? ui->page_starts[ui->text_page] : 0;
                    fb_draw_cp_page(g_sub_fb, 12, 27, 232, 15, txt, n->text_len,
                                    start, C_INK, max_lines);
                }
            }

            if (n->choice_count > 0) {
                int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                int bh = 25;
                int gap = 4;
                int start_y = (n->text_len > 0)
                    ? 76
                    : (25 + (135 - (cnt * bh + (cnt - 1) * gap)) / 2);
                for (int i = 0; i < cnt; i++) {
                    int bx = 14;
                    int by = start_y + i * (bh + gap);
                    int bw = 228;
                    int sel = (ui->choice_cursor == i);
                    fb_draw_btn(g_sub_fb, bx, by, bw, bh,
                                sel ? C_BTN_SEL : C_BTN_NORM,
                                sel ? C_BLUE : C_BORDER_SUB);
                    const uint32_t *cs = story_str(story, n->choice_off[i]);
                    if (cs) {
                        int tw = measure_cp_str(cs, n->choice_len[i]);
                        int tx = bx + (bw - tw) / 2;
                        if (tx < bx + 8) tx = bx + 8;
                        fb_draw_cp_line(g_sub_fb, tx, by + 5, bw - 16, cs, n->choice_len[i], C_INK);
                    }
                    add_zone(bx, by, bw, bh, TOUCH_CHOICE_0 + i);
                }
            } else {
                fb_draw_utf8(g_sub_fb, 234, 146, "▼", C_BLUE);
                add_zone(5, 22, 246, 141, TOUCH_ACT_NEXT);
            }

            /* Touch quick-action bar */
            const char *bar_ja[5] = { "次へ", "非表示", "保存", "言語", "MENU" };
            const char *bar_zh[5] = { "继续", "隐藏", "存档", "语言", "菜单" };
            const char **bar = (ui->locale == MNADV_LOCALE_ZH) ? bar_zh : bar_ja;
            for (int i = 0; i < 5; i++) {
                int bx = 6 + i * 49;
                int by = 166;
                int bw = 47;
                int bh = 22;
                uint16_t fill = (i == 0) ? C_BTN_SEL : C_BTN_NORM;
                fb_draw_btn(g_sub_fb, bx, by, bw, bh, fill, C_BLUE);
                int tw = measure_utf8(bar[i]);
                fb_draw_utf8(g_sub_fb, bx + (bw - tw) / 2, by + 4, bar[i], C_INK);
                add_zone(bx, by, bw, bh, TOUCH_ACT_NEXT + i);
            }
        }
    } else if (ui->mode == SCREEN_PAUSE) {
        fb_draw_panel(g_sub_fb, 10, 6, 236, 180, C_PAPER, C_BLUE);
        const char *hdr = "PAUSE MENU";
        int hw = measure_utf8(hdr);
        fb_draw_utf8(g_sub_fb, (NDS_SCREEN_W - hw) / 2, 12, hdr, C_BLUE);

        const char *opts_ja[6] = {
            "ゲームに戻る",
            "セーブ (mnadv_demo.sav)",
            "ロード",
            "言語切替：日本語 / 简体中文",
            "Steam 製品版 (QR)",
            "タイトルへ戻る"
        };
        const char *opts_zh[6] = {
            "继续游戏（返回剧情）",
            "保存进度 (mnadv_demo.sav)",
            "读取存档",
            "切换语言：日本語 / 简体中文",
            "Steam 完整版 (QR)",
            "返回标题界面"
        };
        const char **opts = (ui->locale == MNADV_LOCALE_ZH) ? opts_zh : opts_ja;

        for (int i = 0; i < 6; i++) {
            int bx = 20;
            int by = 30 + i * 25;
            int bw = 216;
            int bh = 22;
            int sel = (ui->pause_cursor == i);
            fb_draw_btn(g_sub_fb, bx, by, bw, bh,
                        sel ? C_BTN_SEL : C_BTN_NORM,
                        sel ? C_BLUE : C_BORDER_SUB);
            int tw = measure_utf8(opts[i]);
            fb_draw_utf8(g_sub_fb, bx + (bw - tw) / 2, by + 4, opts[i], C_INK);
            add_zone(bx, by, bw, bh, TOUCH_PAUSE_0 + i);
        }
    } else if (ui->mode == SCREEN_STEAM_QR) {
        fb_draw_panel(g_sub_fb, 6, 6, 244, 180, C_PAPER, C_BLUE);

        if (ui->locale == MNADV_LOCALE_ZH) {
            fb_draw_utf8(g_sub_fb, 16, 14, "免费体验版（第1–2章）至此结束。", C_INK);
            fb_draw_utf8(g_sub_fb, 16, 33, "第3章起的完整剧情、高清CG、", C_INK);
            fb_draw_utf8(g_sub_fb, 16, 51, "6国语言与 Steam 成就", C_INK);
            fb_draw_utf8(g_sub_fb, 16, 69, "可在 Steam 完整版体验。", C_INK);
            fb_draw_utf8(g_sub_fb, 16, 89, "请扫描上方二维码前往商店。", C_BLUE);
        } else {
            fb_draw_utf8(g_sub_fb, 16, 14, "無料体験版（第1・2章）は", C_INK);
            fb_draw_utf8(g_sub_fb, 16, 32, "ここまでです。", C_INK);
            fb_draw_utf8(g_sub_fb, 16, 51, "第3章以降の物語・高画質CG・", C_INK);
            fb_draw_utf8(g_sub_fb, 16, 69, "全6言語・実績は Steam 製品版", C_INK);
            fb_draw_utf8(g_sub_fb, 16, 87, "でお楽しみいただけます。", C_INK);
        }

        /* Crisp 232x22 URL badge displaying https://mc2.wawe.jp/ */
        for (int y = 0; y < 22; y++) {
            memcpy(g_sub_fb + (114 + y) * NDS_SCREEN_W + 12, g_url_buf + y * 232, 232 * 2);
        }

        const char *back_lbl = (ui->locale == MNADV_LOCALE_ZH) ? "返回 (A/B)" : "戻る (A/B)";
        const char *lang_lbl = (ui->locale == MNADV_LOCALE_ZH) ? "切换语言 (Y)" : "言語切替 (Y)";
        fb_draw_btn(g_sub_fb, 16, 148, 106, 26, C_BTN_SEL, C_BLUE);
        fb_draw_utf8(g_sub_fb, 16 + (106 - measure_utf8(back_lbl)) / 2, 154, back_lbl, C_INK);
        add_zone(16, 148, 106, 26, TOUCH_QR_BACK);

        fb_draw_btn(g_sub_fb, 134, 148, 106, 26, C_BTN_NORM, C_BLUE);
        fb_draw_utf8(g_sub_fb, 134 + (106 - measure_utf8(lang_lbl)) / 2, 154, lang_lbl, C_INK);
        add_zone(134, 148, 106, 26, TOUCH_QR_LANG);
    }

    if (ui->toast_timer > 0 && ui->toast_msg) {
        int tw = measure_utf8(ui->toast_msg);
        int bw = tw + 18;
        int bx = (ui->mode == SCREEN_GAMEPLAY) ? (NDS_SCREEN_W - bw - 6) : ((NDS_SCREEN_W - bw) / 2);
        int by = (ui->mode == SCREEN_TITLE) ? 156 : 3;
        fb_draw_btn(g_sub_fb, bx, by, bw, 19, C_TOAST_BG, C_GOLD);
        fb_draw_utf8(g_sub_fb, bx + 9, by + 3, ui->toast_msg, C_WHITE);
    }

    g_sub_dirty = 1;
}

void render_present(void) {
    if (g_top_dirty && g_vram_top) {
        DC_FlushRange(g_top_fb, NDS_SCREEN_W * NDS_SCREEN_H * 2);
        dmaCopy(g_top_fb, g_vram_top, NDS_SCREEN_W * NDS_SCREEN_H * 2);
        g_top_dirty = 0;
    }
    if (g_sub_dirty && g_vram_sub) {
        DC_FlushRange(g_sub_fb, NDS_SCREEN_W * NDS_SCREEN_H * 2);
        dmaCopy(g_sub_fb, g_vram_sub, NDS_SCREEN_W * NDS_SCREEN_H * 2);
        g_sub_dirty = 0;
    }
}
