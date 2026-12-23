#include "render.h"
#include "cdio.h"
#include <eris/king.h>
#include <eris/tetsu.h>
#include <string.h>

#define SCREEN_W 256
#define SCREEN_H 240

#define CH_W     128
#define CH_H     216
#define CH_BYTES (CH_W * CH_H * 2u + (CH_W * CH_H) / 4u) /* 62,208 B */
#define CH_BUF_BYTES ((CH_BYTES + 2047u) & ~2047u)      /* 63,488 B */

#define LOGO_W     200
#define LOGO_H     100
#define LOGO_BYTES (LOGO_W * LOGO_H * 2u + (LOGO_W * LOGO_H) / 4u) /* 45,000 B */
#define LOGO_BUF_BYTES ((LOGO_BYTES + 2047u) & ~2047u)             /* 45,056 B */

#define QR_W       112
#define QR_H       112
#define QR_BYTES   (QR_W * QR_H * 2u) /* 25,088 B */
#define QR_BUF_BYTES ((QR_BYTES + 2047u) & ~2047u) /* 26,624 B */

/* PC-FX 16-bit Y8U4V4 UI colors */
#define YUV_PAPER_SOL 0xF279u
#define YUV_PAPER_TR  0xEE79u
#define YUV_BTN_SEL   0xEC59u
#define YUV_BLUE      0x47B6u
#define YUV_INK       0x24A7u
#define YUV_MUTED     0x5BA7u
#define YUV_WHITE     0xF888u
#define YUV_GOLD      0xA13Au
#define YUV_TOAST_BG  0x22A7u
#define YUV_SCRIM     0x0F98u

#define GLYPH_CELL    12
#define GLYPH_BYTES   36
#define MAX_GLYPHS    2800u

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t version;
    uint32_t glyph_count;
    uint32_t cell_size;
} PcfxFontHeader;

typedef struct __attribute__((packed)) {
    uint8_t advance;
    int8_t bearing_x;
    int8_t bearing_y;
    uint8_t pad;
    uint8_t bitmap[GLYPH_BYTES];
} PcfxGlyph;

static uint16_t g_fb[SCREEN_W * SCREEN_H] __attribute__((aligned(4)));
static uint16_t g_bg[SCREEN_W * SCREEN_H] __attribute__((aligned(4)));
static uint8_t  g_chars[MNADV_MAX_ACTORS][CH_BUF_BYTES] __attribute__((aligned(4)));
static uint8_t  g_logo[LOGO_BUF_BYTES] __attribute__((aligned(4)));
static uint16_t g_qr[QR_BUF_BYTES / 2u] __attribute__((aligned(4)));

static PcfxFontHeader g_font_hdr;
static uint32_t g_font_cps[MAX_GLYPHS];
static PcfxGlyph g_glyphs[MAX_GLYPHS];

static int g_loaded_bg_id = -99;
static int g_loaded_char_ids[MNADV_MAX_ACTORS] = { -99, -99, -99 };
static int g_active_actor_count = 0;
static PcfxActor g_active_actors[MNADV_MAX_ACTORS];
static int g_kram_page = 0;

static inline void out16(uint32_t port, uint16_t val) {
    asm volatile("out.h %0, 0[%1]" :: "r"(val), "r"(port));
}

static inline uint16_t yuv_blend_q2(uint16_t bg, uint16_t fg, int q) {
    /* q in {1, 2, 3}: 1 = 33%, 2 = 67%, 3 = 100% */
    if (q >= 3) return fg;
    int by = (bg >> 8) & 0xFF;
    int bu = (bg >> 4) & 0x0F;
    int bv = bg & 0x0F;
    int fy = (fg >> 8) & 0xFF;
    int fu = (fg >> 4) & 0x0F;
    int fv = fg & 0x0F;
    int y, u, v;
    if (q == 1) {
        y = (fy + (by << 1) + by) >> 2; /* ~25-33% */
        u = (fu + (bu << 1) + bu) >> 2;
        v = (fv + (bv << 1) + bv) >> 2;
    } else {
        y = ((fy << 1) + fy + by) >> 2; /* ~75% */
        u = ((fu << 1) + fu + bu) >> 2;
        v = ((fv << 1) + fv + bv) >> 2;
    }
    return (uint16_t)((y << 8) | (u << 4) | v);
}

static inline uint16_t yuv_dim72(uint16_t c) {
    int y = ((c >> 8) * 184) >> 8;
    int du = ((int)((c >> 4) & 0x0F) - 8) * 184;
    int dv = ((int)(c & 0x0F) - 8) * 184;
    int u = 8 + (du >= 0 ? (du >> 8) : -((-du) >> 8));
    int v = 8 + (dv >= 0 ? (dv >> 8) : -((-dv) >> 8));
    if (u < 0) u = 0; else if (u > 15) u = 15;
    if (v < 0) v = 0; else if (v > 15) v = 15;
    return (uint16_t)((y << 8) | (u << 4) | v);
}

static inline uint16_t yuv_blend_alpha256(uint16_t bg, uint16_t fg, int alpha256) {
    int inv = 256 - alpha256;
    int by = (bg >> 8) & 0xFF, bu = (bg >> 4) & 0x0F, bv = bg & 0x0F;
    int fy = (fg >> 8) & 0xFF, fu = (fg >> 4) & 0x0F, fv = fg & 0x0F;
    int y = (fy * alpha256 + by * inv) >> 8;
    int u = (fu * alpha256 + bu * inv) >> 8;
    int v = (fv * alpha256 + bv * inv) >> 8;
    return (uint16_t)((y << 8) | (u << 4) | v);
}

static void fb_fill_rect(int x, int y, int w, int h, uint16_t col, int alpha256) {
    if (x < 0) { w += x; x = 0; }
    if (y < 0) { h += y; y = 0; }
    if (x + w > SCREEN_W) w = SCREEN_W - x;
    if (y + h > SCREEN_H) h = SCREEN_H - y;
    if (w <= 0 || h <= 0) return;

    if (alpha256 >= 256) {
        for (int py = y; py < y + h; py++) {
            uint16_t *row = g_fb + py * SCREEN_W + x;
            for (int px = 0; px < w; px++) row[px] = col;
        }
    } else if (alpha256 == 128) {
        /* Fast 50% dim/scrim with zero multiplies */
        int fy_h = ((col >> 8) & 0xFF) >> 1;
        int fu_h = ((col >> 4) & 0x0F) >> 1;
        int fv_h = (col & 0x0F) >> 1;
        for (int py = y; py < y + h; py++) {
            uint16_t *row = g_fb + py * SCREEN_W + x;
            for (int px = 0; px < w; px++) {
                uint16_t bg = row[px];
                int yv = (((bg >> 8) & 0xFF) >> 1) + fy_h;
                int uv = (((bg >> 4) & 0x0F) >> 1) + fu_h;
                int vv = ((bg & 0x0F) >> 1) + fv_h;
                row[px] = (uint16_t)((yv << 8) | (uv << 4) | vv);
            }
        }
    } else {
        int inv = 256 - alpha256;
        int fy = ((col >> 8) & 0xFF) * alpha256;
        int fu = ((col >> 4) & 0x0F) * alpha256;
        int fv = (col & 0x0F) * alpha256;
        for (int py = y; py < y + h; py++) {
            uint16_t *row = g_fb + py * SCREEN_W + x;
            for (int px = 0; px < w; px++) {
                uint16_t bg = row[px];
                int yv = (fy + ((bg >> 8) & 0xFF) * inv) >> 8;
                int uv = (fu + ((bg >> 4) & 0x0F) * inv) >> 8;
                int vv = (fv + (bg & 0x0F) * inv) >> 8;
                row[px] = (uint16_t)((yv << 8) | (uv << 4) | vv);
            }
        }
    }
}

static void fb_stroke_rect(int x, int y, int w, int h, int thick, uint16_t col) {
    fb_fill_rect(x, y, w, thick, col, 256);
    fb_fill_rect(x, y + h - thick, w, thick, col, 256);
    fb_fill_rect(x, y, thick, h, col, 256);
    fb_fill_rect(x + w - thick, y, thick, h, col, 256);
}

static void fb_draw_panel(int x, int y, int w, int h, uint16_t fill, int fill_alpha, uint16_t border) {
    fb_fill_rect(x, y, w, h, fill, fill_alpha);
    fb_stroke_rect(x, y, w, h, 1, border);
    if (w > 4 && h > 4) {
        fb_stroke_rect(x + 2, y + 2, w - 4, h - 4, 1, border);
    }
}

static int find_glyph_idx(uint32_t cp) {
    uint32_t lo = 0, hi = g_font_hdr.glyph_count;
    while (lo < hi) {
        uint32_t mid = lo + ((hi - lo) >> 1);
        uint32_t m_cp = g_font_cps[mid];
        if (m_cp == cp) return (int)mid;
        if (m_cp < cp) lo = mid + 1;
        else hi = mid;
    }
    return -1;
}

static void fb_draw_glyph_idx(int pen_x, int top_y, int gidx, uint16_t fg_col) {
    if (gidx < 0 || (uint32_t)gidx >= g_font_hdr.glyph_count) return;
    const PcfxGlyph *g = &g_glyphs[gidx];
    int gx0 = pen_x + g->bearing_x;
    int gy0 = top_y + g->bearing_y;

    for (int cy = 0; cy < GLYPH_CELL; cy++) {
        int dy = gy0 + cy;
        if ((unsigned)dy >= SCREEN_H) continue;
        const uint8_t *row = g->bitmap + cy * 3;
        uint16_t *dst_row = g_fb + dy * SCREEN_W;
        for (int cx = 0; cx < GLYPH_CELL; cx++) {
            int dx = gx0 + cx;
            if ((unsigned)dx >= SCREEN_W) continue;
            uint8_t b = row[cx >> 2];
            int lvl = (int)((b >> ((cx & 3) * 2)) & 3u);
            if (!lvl) continue;
            dst_row[dx] = yuv_blend_q2(dst_row[dx], fg_col, lvl);
        }
    }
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
        int gi = find_glyph_idx(cp);
        w += (gi >= 0) ? g_glyphs[gi].advance : 6;
    }
    return w;
}

static void fb_draw_utf8(int x, int y, const char *str, uint16_t col) {
    int cx = x;
    const char *p = str;
    uint32_t cp;
    while ((cp = next_utf8(&p)) != 0) {
        int gi = find_glyph_idx(cp);
        fb_draw_glyph_idx(cx, y, gi, col);
        cx += (gi >= 0) ? g_glyphs[gi].advance : 6;
    }
}

/* Compact 4x7 (5px pitch) ASCII bitmap for long URLs in 256px width */
static const uint8_t *mini_glyph_4x7(char ch) {
    static const uint8_t tbl[][7] = {
        {0x0,0x0,0x0,0x0,0x0,0x0,0x0}, /* 0: space */
        {0x6,0x9,0xB,0xB,0xB,0x9,0x6}, /* 1: 0 */
        {0x2,0x6,0x2,0x2,0x2,0x2,0x7}, /* 2: 1 */
        {0x6,0x9,0x1,0x6,0x8,0x8,0xF}, /* 3: 2 */
        {0xE,0x1,0x1,0x6,0x1,0x1,0xE}, /* 4: 3 */
        {0x9,0x9,0x9,0xF,0x1,0x1,0x1}, /* 5: 4 */
        {0xF,0x8,0xE,0x1,0x1,0x9,0x6}, /* 6: 5 */
        {0x6,0x8,0xE,0x9,0x9,0x9,0x6}, /* 7: 6 */
        {0xF,0x1,0x2,0x2,0x4,0x4,0x4}, /* 8: 7 */
        {0x6,0x9,0x9,0x6,0x9,0x9,0x6}, /* 9: 8 */
        {0x6,0x9,0x9,0x7,0x1,0x1,0x6}, /* 10: 9 */
        {0x0,0x4,0x4,0x0,0x4,0x4,0x0}, /* 11: : */
        {0x1,0x1,0x2,0x4,0x4,0x8,0x8}, /* 12: / */
        {0x0,0x0,0x0,0x0,0x0,0x0,0x4}, /* 13: . */
        {0x0,0x0,0x6,0x1,0x7,0x9,0x7}, /* 14: a */
        {0x0,0x0,0x7,0x8,0x8,0x8,0x7}, /* 15: c */
        {0x1,0x1,0x7,0x9,0x9,0x9,0x7}, /* 16: d */
        {0x0,0x0,0x6,0x9,0xF,0x8,0x7}, /* 17: e */
        {0x0,0x0,0xF,0x9,0xF,0x1,0x6}, /* 18: g */
        {0x8,0x8,0xE,0x9,0x9,0x9,0x9}, /* 19: h */
        {0x4,0x0,0x4,0x4,0x4,0x4,0x4}, /* 20: i */
        {0x0,0x0,0x9,0xF,0xF,0x9,0x9}, /* 21: m */
        {0x0,0x0,0xE,0x9,0x9,0x9,0x9}, /* 22: n */
        {0x0,0x0,0x6,0x9,0x9,0x9,0x6}, /* 23: o */
        {0x0,0x0,0xE,0x9,0xE,0x8,0x8}, /* 24: p */
        {0x0,0x0,0x7,0x8,0x8,0x8,0x8}, /* 25: r */
        {0x0,0x0,0x7,0x8,0x6,0x1,0xE}, /* 26: s */
        {0x4,0x4,0xE,0x4,0x4,0x4,0x3}, /* 27: t */
        {0x0,0x0,0x9,0x9,0x9,0x9,0x7}, /* 28: u */
        {0x0,0x0,0x9,0x9,0x9,0xF,0x6}, /* 29: w */
    };
    if (ch >= '0' && ch <= '9') return tbl[1 + (ch - '0')];
    switch (ch) {
        case ':': return tbl[11]; case '/': return tbl[12]; case '.': return tbl[13];
        case 'a': return tbl[14]; case 'c': return tbl[15]; case 'd': return tbl[16];
        case 'e': return tbl[17]; case 'g': return tbl[18]; case 'h': return tbl[19];
        case 'i': return tbl[20]; case 'm': return tbl[21]; case 'n': return tbl[22];
        case 'o': return tbl[23]; case 'p': return tbl[24]; case 'r': return tbl[25];
        case 's': return tbl[26]; case 't': return tbl[27]; case 'u': return tbl[28];
        case 'w': return tbl[29]; default:  return tbl[0];
    }
}

static void fb_draw_mini_ascii(int x, int y, const char *s, uint16_t col) {
    int cx = x;
    for (; *s; s++, cx += 5) {
        const uint8_t *g = mini_glyph_4x7(*s);
        for (int r = 0; r < 7; r++) {
            uint8_t bits = g[r];
            int dy = y + r;
            if ((unsigned)dy >= SCREEN_H) continue;
            for (int c = 0; c < 4; c++) {
                if (bits & (8 >> c)) {
                    int dx = cx + c;
                    if ((unsigned)dx < SCREEN_W) g_fb[dy * SCREEN_W + dx] = col;
                }
            }
        }
    }
}

static int measure_glyph_str(const uint16_t *gids, uint32_t len) {
    int w = 0;
    int nl_gi = find_glyph_idx('\n');
    for (uint32_t i = 0; i < len; i++) {
        uint16_t gi = gids[i];
        if ((int)gi == nl_gi) break;
        w += (gi < g_font_hdr.glyph_count) ? g_glyphs[gi].advance : 6;
    }
    return w;
}

static void fb_draw_glyph_range(int x, int y, int max_w, int line_h,
                                const uint16_t *gids, uint16_t start, uint16_t end,
                                uint16_t col, int max_lines) {
    int gi_nl = find_glyph_idx('\n');
    int gi_cr = find_glyph_idx('\r');
    int gi_sp = find_glyph_idx(' ');

    int cx = x;
    int cy = y;
    int line = 0;
    for (uint16_t i = start; i < end; i++) {
        uint16_t gi = gids[i];
        if ((int)gi == gi_cr) continue;
        if ((int)gi == gi_nl) {
            cx = x;
            cy += line_h;
            line++;
            if (line >= max_lines) break;
            continue;
        }
        int adv = (gi < g_font_hdr.glyph_count) ? g_glyphs[gi].advance : 6;
        if (cx > x && cx + adv > x + max_w) {
            cx = x;
            cy += line_h;
            line++;
            if (line >= max_lines) break;
            if ((int)gi == gi_sp) continue;
        }
        fb_draw_glyph_idx(cx, cy, (int)gi, col);
        cx += adv;
    }
}

void render_compute_pages(const PcfxStory *story, PcfxUiState *ui) {
    ui->page_idx = 0;
    ui->page_count = 1;
    ui->page_starts[0] = 0;

    const PcfxStoryNode *n = story_node(story, ui->node_id);
    if (!n || n->text_len == 0) {
        ui->page_starts[1] = 0;
        return;
    }

    const uint16_t *gids = story_str(story, n->text_off);
    if (!gids) {
        ui->page_starts[1] = 0;
        return;
    }

    int gi_nl = find_glyph_idx('\n');
    int gi_cr = find_glyph_idx('\r');
    int gi_sp = find_glyph_idx(' ');

    const int max_w = 228;
    const int max_lines = 4;
    int cx = 0;
    int line = 0;
    int pages = 0;
    ui->page_starts[pages++] = 0;

    for (uint16_t i = 0; i < n->text_len; i++) {
        uint16_t gi = gids[i];
        if ((int)gi == gi_cr) continue;
        if ((int)gi == gi_nl) {
            cx = 0;
            line++;
            if (line >= max_lines) {
                if (pages < MNADV_MAX_PAGES && (i + 1) < n->text_len) {
                    ui->page_starts[pages++] = (uint16_t)(i + 1);
                } else {
                    break;
                }
                line = 0;
            }
            continue;
        }
        int adv = (gi < g_font_hdr.glyph_count) ? g_glyphs[gi].advance : 6;
        if (cx > 0 && cx + adv > max_w) {
            cx = 0;
            line++;
            if (line >= max_lines) {
                uint16_t next_start = ((int)gi == gi_sp) ? (uint16_t)(i + 1) : i;
                if (pages < MNADV_MAX_PAGES && next_start < n->text_len) {
                    ui->page_starts[pages++] = next_start;
                } else {
                    break;
                }
                line = 0;
                if ((int)gi == gi_sp) continue;
            } else if ((int)gi == gi_sp) {
                continue;
            }
        }
        cx += adv;
    }
    ui->page_starts[pages] = n->text_len;
    ui->page_count = pages;
}

static void blit_rgba_yuv_scaled(const uint8_t *blob, int src_w, int src_h,
                                 int dx, int dy, int dst_w, int dst_h,
                                 int flip, int dimmed) {
    const uint16_t *pix = (const uint16_t *)blob;
    const uint8_t *alpha = blob + (uint32_t)src_w * (uint32_t)src_h * 2u;

    for (int y = 0; y < dst_h; y++) {
        int out_y = dy + y;
        if ((unsigned)out_y >= SCREEN_H) continue;
        int sy = (dst_h == src_h) ? y : ((y * src_h) / dst_h);
        const uint16_t *src_row = pix + sy * src_w;
        const uint8_t *a_row = alpha + sy * (src_w >> 2);
        uint16_t *dst_row = g_fb + out_y * SCREEN_W;

        for (int x = 0; x < dst_w; x++) {
            int out_x = dx + x;
            if ((unsigned)out_x >= SCREEN_W) continue;
            int sx = (dst_w == src_w) ? x : ((x * src_w) / dst_w);
            if (flip) sx = (src_w - 1) - sx;

            int a = (a_row[sx >> 2] >> ((sx & 3) * 2)) & 3;
            if (!a) continue;

            uint16_t c = src_row[sx];
            if (dimmed) c = yuv_dim72(c);
            dst_row[out_x] = yuv_blend_q2(dst_row[out_x], c, a);
        }
    }
}

static void blit_actor_slot(int slot_idx, const PcfxActor *a) {
    int sp = (a->scale_pct > 0 && a->scale_pct < 100) ? (int)a->scale_pct : 100;
    int dw = (CH_W * sp + 50) / 100;
    int dh = (CH_H * sp + 50) / 100;
    int x0 = (int)a->center_x_px - dw / 2;
    int y0 = (int)a->bottom_y_px - dh;
    int flip = (a->flags & PCFX_ACTOR_FLAG_FLIP) ? 1 : 0;
    int dimmed = (a->flags & PCFX_ACTOR_FLAG_DIMMED) ? 1 : 0;
    blit_rgba_yuv_scaled(g_chars[slot_idx], CH_W, CH_H, x0, y0, dw, dh, flip, dimmed);
}

static void format_page_badge(char *buf, int page_idx, int page_count, int on_last, int has_choices) {
    int pos = 0;
    int cur = page_idx + 1;
    if (cur >= 10) buf[pos++] = (char)('0' + cur / 10);
    buf[pos++] = (char)('0' + cur % 10);
    buf[pos++] = '/';
    if (page_count >= 10) buf[pos++] = (char)('0' + page_count / 10);
    buf[pos++] = (char)('0' + page_count % 10);
    buf[pos++] = ' ';
    if (!on_last) {
        /* UTF-8 ▶ */
        buf[pos++] = (char)0xE2; buf[pos++] = (char)0x96; buf[pos++] = (char)0xB6;
    } else if (!has_choices) {
        /* UTF-8 ▼ */
        buf[pos++] = (char)0xE2; buf[pos++] = (char)0x96; buf[pos++] = (char)0xBC;
    }
    buf[pos] = 0;
}

void render_init_video(void) {
    u16 microprog[16];
    for (int i = 0; i < 16; i++) microprog[i] = KING_CODE_NOP;
    microprog[0] = KING_CODE_BG0_CG_0;
    microprog[1] = KING_CODE_BG0_CG_1;
    microprog[2] = KING_CODE_BG0_CG_2;
    microprog[3] = KING_CODE_BG0_CG_3;
    microprog[4] = KING_CODE_BG0_CG_4;
    microprog[5] = KING_CODE_BG0_CG_5;
    microprog[6] = KING_CODE_BG0_CG_6;
    microprog[7] = KING_CODE_BG0_CG_7;

    eris_king_init();
    eris_tetsu_init();

    eris_tetsu_set_priorities(0, 0, 1, 0, 0, 0, 0);
    eris_tetsu_set_7up_palette(0, 0);
    eris_tetsu_set_king_palette(0, 0, 0, 0);
    eris_tetsu_set_rainbow_palette(0);

    eris_king_set_bg_prio(KING_BGPRIO_3, KING_BGPRIO_HIDE, KING_BGPRIO_HIDE, KING_BGPRIO_HIDE, 0);
    eris_king_set_bg_mode(KING_BGMODE_64K, 0, 0, 0);
    eris_king_set_kram_pages(0, 0, 0, 0);

    eris_king_disable_microprogram();
    eris_king_write_microprogram(microprog, 0, 16);
    eris_king_enable_microprogram();

    eris_tetsu_set_video_mode(TETSU_LINES_262, 0, TETSU_DOTCLOCK_5MHz,
                              TETSU_COLORS_16, TETSU_COLORS_16,
                              0, 0, 1, 0, 0, 0, 0);
    eris_king_set_bat_cg_addr(KING_BG0, 0, 0);
    eris_king_set_bat_cg_addr(KING_BG0SUB, 0, 0);
    eris_king_set_scroll(KING_BG0, 0, 0);
    eris_king_set_bg_size(KING_BG0, KING_BGSIZE_256, KING_BGSIZE_256, KING_BGSIZE_256, KING_BGSIZE_256);

    /* Clear both double buffers in KRAM page 0 */
    eris_king_set_kram_write(0, 1);
    out16(0x600, 0x0E);
    for (uint32_t i = 0; i < 0x1F000u; i++) {
        out16(0x604, 0x0088);
    }
    g_kram_page = 0;
}

int render_init_assets(void) {
    uint32_t bytes = 0;
    uint8_t *scratch = cdio_scratch();
    uint32_t f_lba = 0, f_sz = 0;
    if (cdio_entry_loc(PCFX_ENTRY_FONT, &f_lba, &f_sz) != 0 || f_sz < sizeof(g_font_hdr)) {
        return -1;
    }
    if (cdio_read_sectors(f_lba, scratch, 1) != 0) return -1;
    memcpy(&g_font_hdr, scratch, sizeof(g_font_hdr));
    if (memcmp(g_font_hdr.magic, "MC2F", 4) != 0 || g_font_hdr.version != 1) return -1;
    if (g_font_hdr.glyph_count > MAX_GLYPHS) return -1;

    uint32_t cp_sz = g_font_hdr.glyph_count * (uint32_t)sizeof(uint32_t);
    uint32_t gl_sz = g_font_hdr.glyph_count * (uint32_t)sizeof(PcfxGlyph);
    uint32_t total_sz = (uint32_t)sizeof(g_font_hdr) + cp_sz + gl_sz;
    if (total_sz > f_sz) return -1;

    uint32_t total_secs = (total_sz + 2047u) / 2048u;
    uint32_t secs_done = 0, byte_cursor = 0;
    uint8_t *dst_cp = (uint8_t *)g_font_cps;
    uint8_t *dst_gl = (uint8_t *)g_glyphs;
    while (secs_done < total_secs) {
        uint32_t chunk = total_secs - secs_done;
        if (chunk > 64u) chunk = 64u;
        if (cdio_read_sectors(f_lba + secs_done, scratch, chunk) != 0) return -1;
        uint32_t chunk_bytes = chunk * 2048u;
        for (uint32_t i = 0; i < chunk_bytes; i++) {
            uint32_t gp = byte_cursor + i;
            if (gp >= sizeof(g_font_hdr) && gp < sizeof(g_font_hdr) + cp_sz) {
                dst_cp[gp - sizeof(g_font_hdr)] = scratch[i];
            } else if (gp >= sizeof(g_font_hdr) + cp_sz && gp < total_sz) {
                dst_gl[gp - sizeof(g_font_hdr) - cp_sz] = scratch[i];
            }
        }
        byte_cursor += chunk_bytes;
        secs_done += chunk;
    }

    if (cdio_read_entry(PCFX_ENTRY_TITLE_LG, g_logo, sizeof(g_logo), &bytes) != 0) return -1;
    if (cdio_read_entry(PCFX_ENTRY_STEAM_QR, (uint8_t *)g_qr, sizeof(g_qr), &bytes) != 0) return -1;
    return 0;
}

void render_load_title(void) {
    uint32_t bytes = 0;
    g_loaded_bg_id = -2;
    g_active_actor_count = 0;
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) g_loaded_char_ids[i] = -99;
    cdio_read_entry(PCFX_ENTRY_TITLE_BG, (uint8_t *)g_bg, sizeof(g_bg), &bytes);
}

void render_sync_scene(const PcfxStory *story, const PcfxUiState *ui) {
    const PcfxStoryNode *n = story_node(story, ui->node_id);
    if (!n) return;

    uint32_t bytes = 0;
    if (n->bg_id >= 0 && n->bg_id != g_loaded_bg_id) {
        if (cdio_read_entry(PCFX_ENTRY_BG_BASE + (uint32_t)n->bg_id, (uint8_t *)g_bg, sizeof(g_bg), &bytes) == 0) {
            g_loaded_bg_id = n->bg_id;
        }
    }

    int cnt = n->actor_count;
    if (cnt > MNADV_MAX_ACTORS) cnt = MNADV_MAX_ACTORS;
    g_active_actor_count = cnt;

    uint32_t ch_base = PCFX_ENTRY_BG_BASE + cdio_bg_count();
    for (int i = 0; i < cnt; i++) {
        g_active_actors[i] = n->actors[i];
        int cid = n->actors[i].char_id;
        if (cid >= 0 && cid != g_loaded_char_ids[i]) {
            if (cdio_read_entry(ch_base + (uint32_t)cid, g_chars[i], sizeof(g_chars[i]), &bytes) == 0) {
                g_loaded_char_ids[i] = cid;
            }
        }
    }
}

void render_present(const PcfxStory *story, const PcfxUiState *ui) {
    /* 1. Copy 256x240 BG to framebuffer */
    memcpy(g_fb, g_bg, sizeof(g_fb));

    /* 2. Draw Title Logo or Actors */
    if (ui->mode == SCREEN_TITLE) {
        blit_rgba_yuv_scaled(g_logo, LOGO_W, LOGO_H, 28, 4, LOGO_W, LOGO_H, 0, 0);
    } else if (ui->mode == SCREEN_GAMEPLAY || ui->mode == SCREEN_PAUSE || (ui->mode == SCREEN_STEAM_QR && g_loaded_bg_id >= 0)) {
        /* Background (non-front) actors first, then active/front speaker on top */
        for (int i = 0; i < g_active_actor_count; i++) {
            const PcfxActor *a = &g_active_actors[i];
            if (a->char_id < 0 || (a->flags & PCFX_ACTOR_FLAG_FRONT)) continue;
            blit_actor_slot(i, a);
        }
        for (int i = 0; i < g_active_actor_count; i++) {
            const PcfxActor *a = &g_active_actors[i];
            if (a->char_id < 0 || !(a->flags & PCFX_ACTOR_FLAG_FRONT)) continue;
            blit_actor_slot(i, a);
        }
    }

    /* 3. Draw UI overlay */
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
            int bx = 54;
            int by = 114 + i * 22;
            int bw = 148;
            int bh = 18;
            int selected = (ui->title_cursor == i);
            int disabled = (i == 1 && !ui->has_save);
            uint16_t fill = selected ? YUV_BTN_SEL : YUV_PAPER_SOL;
            uint16_t border = selected ? YUV_BLUE : YUV_MUTED;
            uint16_t txt_col = disabled ? YUV_MUTED : YUV_INK;

            fb_draw_panel(bx, by, bw, bh, fill, 236, border);
            int tw = measure_utf8(items[i]);
            fb_draw_utf8(bx + (bw - tw) / 2, by + 3, items[i], txt_col);
        }

        const char *sub = "PC-FX Free Edition (Ch.1-2)";
        int sw = measure_utf8(sub);
        fb_fill_rect(128 - sw / 2 - 8, 210, sw + 16, 16, YUV_TOAST_BG, 230);
        fb_draw_utf8(128 - sw / 2, 212, sub, YUV_WHITE);
    } else if (ui->mode == SCREEN_GAMEPLAY) {
        const PcfxStoryNode *n = story_node(story, ui->node_id);
        if (n && !ui->hide_ui) {
            int on_last_page = (ui->page_idx + 1 >= ui->page_count);
            if (n->choice_count > 0 && on_last_page) {
                int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                int start_y = (cnt == 1) ? 94 : (94 - cnt * 11);
                for (int i = 0; i < cnt; i++) {
                    int bx = 24;
                    int by = start_y + i * 22;
                    int bw = 208;
                    int bh = 19;
                    int sel = (ui->choice_cursor == i);
                    fb_draw_panel(bx, by, bw, bh, sel ? YUV_BTN_SEL : YUV_PAPER_SOL, 244, YUV_BLUE);
                    const uint16_t *cs = story_str(story, n->choice_off[i]);
                    if (cs) {
                        int tw = measure_glyph_str(cs, n->choice_len[i]);
                        int tx = bx + (bw - tw) / 2;
                        if (tx < bx + 6) tx = bx + 6;
                        fb_draw_glyph_range(tx, by + 4, bw - 12, 12, cs, 0, n->choice_len[i], YUV_INK, 1);
                    }
                }
            }

            if (n->speaker_len > 0) {
                const uint16_t *spk = story_str(story, n->speaker_off);
                if (spk) {
                    int sw = measure_glyph_str(spk, n->speaker_len);
                    int pw = sw + 16;
                    if (pw < 60) pw = 60;
                    if (pw > 156) pw = 156;
                    fb_draw_panel(8, 144, pw, 17, YUV_PAPER_SOL, 240, YUV_BLUE);
                    fb_draw_glyph_range(16, 147, pw - 12, 12, spk, 0, n->speaker_len, YUV_BLUE, 1);
                }
            }

            fb_draw_panel(8, 162, 240, 72, YUV_PAPER_TR, 224, YUV_BLUE);
            if (n->text_len > 0) {
                const uint16_t *txt = story_str(story, n->text_off);
                if (txt) {
                    int p = ui->page_idx;
                    if (p < 0) p = 0;
                    if (p >= ui->page_count) p = ui->page_count - 1;
                    uint16_t s0 = ui->page_starts[p];
                    uint16_t s1 = ui->page_starts[p + 1];
                    fb_draw_glyph_range(14, 167, 228, 13, txt, s0, s1, YUV_INK, 4);
                }
            }

            const char *hint = (ui->locale == MNADV_LOCALE_ZH)
                ? "I:确定 II:隐藏 III:存档 IV:语言 RUN"
                : "I:決定 II:非表示 III:保存 IV:言語 RUN";
            fb_draw_utf8(14, 219, hint, YUV_MUTED);

            if (ui->page_count > 1) {
                char pbuf[16];
                format_page_badge(pbuf, ui->page_idx, ui->page_count, on_last_page, n->choice_count > 0);
                int pw = measure_utf8(pbuf);
                fb_draw_utf8(242 - pw, 219, pbuf, YUV_BLUE);
            } else if (n->choice_count == 0) {
                fb_draw_utf8(233, 219, "▼", YUV_BLUE);
            }
        }
    } else if (ui->mode == SCREEN_PAUSE) {
        fb_fill_rect(0, 0, SCREEN_W, SCREEN_H, YUV_SCRIM, 128);
        fb_draw_panel(20, 22, 216, 196, YUV_PAPER_SOL, 256, YUV_BLUE);
        const char *hdr = "PAUSE MENU";
        int hw = measure_utf8(hdr);
        fb_draw_utf8(128 - hw / 2, 30, hdr, YUV_BLUE);

        const char *opts_ja[6] = {
            "ゲームに戻る",
            "バックアップメモリにセーブ",
            "バックアップメモリからロード",
            "言語切替：日本語 / 简体中文",
            "Steam 製品版 (QR)",
            "タイトルへ戻る"
        };
        const char *opts_zh[6] = {
            "继续游戏（返回剧情）",
            "存档到备份记忆体 (BRAM)",
            "从备份记忆体读取存档",
            "切换语言：日本語 / 简体中文",
            "Steam 完整版 (QR)",
            "返回标题界面"
        };
        const char **opts = (ui->locale == MNADV_LOCALE_ZH) ? opts_zh : opts_ja;
        for (int i = 0; i < 6; i++) {
            int bx = 30;
            int by = 48 + i * 26;
            int bw = 196;
            int bh = 21;
            int sel = (ui->pause_cursor == i);
            fb_draw_panel(bx, by, bw, bh, sel ? YUV_BTN_SEL : YUV_PAPER_SOL, 256, sel ? YUV_BLUE : YUV_MUTED);
            int tw = measure_utf8(opts[i]);
            fb_draw_utf8(bx + (bw - tw) / 2, by + 5, opts[i], YUV_INK);
        }
    } else if (ui->mode == SCREEN_STEAM_QR) {
        fb_fill_rect(0, 0, SCREEN_W, SCREEN_H, YUV_SCRIM, 128);
        fb_draw_panel(6, 10, 244, 220, YUV_PAPER_SOL, 256, YUV_BLUE);

        if (ui->locale == MNADV_LOCALE_ZH) {
            fb_draw_utf8(14, 18, "Steam 完整版购买指引", YUV_BLUE);
            fb_fill_rect(14, 32, 110, 2, YUV_BLUE, 256);
            fb_draw_utf8(14, 42, "免费体验版", YUV_INK);
            fb_draw_utf8(14, 56, "（第1–2章）至此结束", YUV_INK);
            fb_draw_utf8(14, 74, "第3章起的完整剧情、", YUV_INK);
            fb_draw_utf8(14, 88, "高清CG、6国语言与", YUV_INK);
            fb_draw_utf8(14, 102, "Steam 成就可在完整版", YUV_INK);
            fb_draw_utf8(14, 116, "体验。", YUV_INK);
            fb_draw_utf8(14, 134, "请扫描右侧二维码", YUV_INK);
            fb_draw_utf8(14, 148, "前往 Steam 商店主页。", YUV_INK);
            fb_draw_utf8(14, 202, "I / II / RUN：返回  IV：切换语言", YUV_MUTED);
        } else {
            fb_draw_utf8(14, 18, "Steam 製品版のご案内", YUV_BLUE);
            fb_fill_rect(14, 32, 110, 2, YUV_BLUE, 256);
            fb_draw_utf8(14, 42, "無料体験版", YUV_INK);
            fb_draw_utf8(14, 56, "（第1・2章）はここまで", YUV_INK);
            fb_draw_utf8(14, 74, "第3章以降の物語・", YUV_INK);
            fb_draw_utf8(14, 88, "高画質CG・全6言語・", YUV_INK);
            fb_draw_utf8(14, 102, "実績は Steam 製品版で", YUV_INK);
            fb_draw_utf8(14, 116, "お楽しみ頂けます。", YUV_INK);
            fb_draw_utf8(14, 134, "右の QR コードをスマホで", YUV_INK);
            fb_draw_utf8(14, 148, "読み取りストアページへ。", YUV_INK);
            fb_draw_utf8(14, 202, "I / II / RUN：戻る  IV：言語切替", YUV_MUTED);
        }

        /* High-contrast 112x112 Steam QR card on right */
        for (int qy = 0; qy < QR_H; qy++) {
            uint16_t *dst = g_fb + (42 + qy) * SCREEN_W + 130;
            const uint16_t *src = g_qr + qy * QR_W;
            for (int qx = 0; qx < QR_W; qx++) {
                dst[qx] = src[qx];
            }
        }

        /* Exact Steam Store URL pill (5px/char * 43 = 215px -> centered cleanly inside 232px) */
        fb_draw_panel(12, 168, 232, 20, YUV_BTN_SEL, 256, YUV_BLUE);
        const char *url = "https://mc2.wawe.jp/";
        int uw = 43 * 5 - 1;
        fb_draw_mini_ascii(128 - uw / 2, 174, url, YUV_BLUE);
    }

    if (ui->toast_timer > 0 && ui->toast_msg) {
        int tw = measure_utf8(ui->toast_msg);
        int bw = tw + 20;
        int bx = 128 - bw / 2;
        fb_draw_panel(bx, 8, bw, 18, YUV_TOAST_BG, 240, YUV_GOLD);
        fb_draw_utf8(bx + 10, 11, ui->toast_msg, YUV_WHITE);
    }

    /* 4. Upload framebuffer to KRAM 0x00000 during VBlank */
    for (uint32_t w = 0; w < 0x20000u; w++) {
        if (eris_tetsu_get_raster() >= 240) break;
    }
    eris_king_set_kram_write(0, 1);
    out16(0x600, 0x0E);
    const uint16_t *p = g_fb;
    for (uint32_t i = 0; i < SCREEN_W * SCREEN_H; i += 8) {
        out16(0x604, p[0]); out16(0x604, p[1]);
        out16(0x604, p[2]); out16(0x604, p[3]);
        out16(0x604, p[4]); out16(0x604, p[5]);
        out16(0x604, p[6]); out16(0x604, p[7]);
        p += 8;
    }
    (void)g_kram_page;
}
