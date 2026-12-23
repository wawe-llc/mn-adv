#include "render.h"
#include <x68k/iocs.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define SCR_W 512
#define SCR_H 384
#define GRAM_BASE 0xC00000u

#define IO_SCRATCH_SZ  380000u
#define MAX_CHAR_SZ    120000u
#define QR_BUF_SZ      60000u

#define RGB_X68K(r, g, b) ((uint16_t)((((g) >> 3) << 11) | (((r) >> 3) << 6) | (((b) >> 3) << 1) | 1u))

#define C_PAPER      RGB_X68K(242, 235, 220)
#define C_PAPER_SOL  RGB_X68K(250, 246, 234)
#define C_BTN_SEL    RGB_X68K(252, 238, 168)
#define C_BLUE       RGB_X68K(40, 76, 125)
#define C_BORDER_DIM RGB_X68K(104, 124, 156)
#define C_INK        RGB_X68K(24, 44, 76)
#define C_MUTED      RGB_X68K(94, 109, 130)
#define C_TOAST_BG   RGB_X68K(24, 44, 76)
#define C_GOLD       RGB_X68K(220, 164, 52)
#define C_WHITE      RGB_X68K(255, 255, 255)
#define C_BLACK      RGB_X68K(12, 12, 16)

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t version;
    uint32_t glyph_count;
    uint32_t line_height;
} Mc2FontHeader;

typedef struct __attribute__((packed)) {
    uint8_t advance;
    int8_t bearing_x;
    int8_t bearing_y;
    uint8_t pad;
    uint8_t bitmap[64]; /* 16x16 @ 2bpp MSB-first */
} Mc2Glyph;

typedef struct __attribute__((packed)) {
    char magic[4];
    uint16_t w;
    uint16_t h;
    uint32_t flags;
    uint32_t payload_sz;
} Mc2BgHeader;

typedef struct __attribute__((packed)) {
    char magic[4];
    uint16_t w;
    uint16_t h;
    uint16_t y_off;
    uint16_t flags;
    uint32_t payload_sz;
} Mc2CharHeader;

typedef struct __attribute__((packed)) {
    char magic[4];
    uint16_t w;
    uint16_t h;
} Mc2QrHeader;

typedef struct {
    int loaded_id;
    uint16_t w;
    uint16_t h;
    uint8_t *raw;
    const uint8_t *row_ptrs[SCR_H];
} CachedSprite;

static int g_saved_ssp = 0;
static uint16_t *g_bg_buf = NULL;
static uint16_t *g_back_buf = NULL;
static uint8_t *g_io_scratch = NULL;
static uint16_t *g_qr_buf = NULL;
static uint16_t g_qr_w = 0, g_qr_h = 0;

static Mc2FontHeader g_font_hdr;
static uint32_t *g_font_cps = NULL;
static Mc2Glyph *g_font_glyphs = NULL;

static int g_loaded_bg_id = -99;
static CachedSprite g_sprites[MNADV_MAX_ACTORS];
static CachedSprite g_title_logo;
static int g_active_actor_count = 0;
static Mc2Actor g_active_actors[MNADV_MAX_ACTORS];

/* ---- Font & Text Helpers ---- */

static int load_font_bin(const char *path) {
    FILE *f = fopen(path, "rb");
    if (!f) return -1;
    if (fread(&g_font_hdr, sizeof(g_font_hdr), 1, f) != 1 ||
        memcmp(g_font_hdr.magic, "MC2F", 4) != 0) {
        fclose(f);
        return -1;
    }
    uint32_t n = g_font_hdr.glyph_count;
    g_font_cps = (uint32_t *)malloc((size_t)n * sizeof(uint32_t));
    g_font_glyphs = (Mc2Glyph *)malloc((size_t)n * sizeof(Mc2Glyph));
    if (!g_font_cps || !g_font_glyphs) {
        fclose(f);
        return -1;
    }
    if (fread(g_font_cps, sizeof(uint32_t), n, f) != n ||
        fread(g_font_glyphs, sizeof(Mc2Glyph), n, f) != n) {
        fclose(f);
        return -1;
    }
    fclose(f);
    return 0;
}

static uint16_t find_glyph_idx(uint32_t cp) {
    uint32_t lo = 0, hi = g_font_hdr.glyph_count;
    while (lo < hi) {
        uint32_t mid = lo + ((hi - lo) >> 1);
        uint32_t v = g_font_cps[mid];
        if (v == cp) return (uint16_t)mid;
        if (v < cp) lo = mid + 1;
        else hi = mid;
    }
    return 0;
}

static const Mc2Glyph *get_glyph(uint16_t idx) {
    if (!g_font_glyphs || idx >= g_font_hdr.glyph_count) return NULL;
    return &g_font_glyphs[idx];
}

static inline uint16_t blend_pixel_4(uint16_t dst, uint16_t fg, uint32_t lvl) {
    /* lvl in 1..3: 1 = ~33% fg, 2 = ~67% fg, 3 = 100% fg */
    if (lvl == 3) return fg;
    uint32_t dg = (dst >> 11) & 0x1F;
    uint32_t dr = (dst >> 6)  & 0x1F;
    uint32_t db = (dst >> 1)  & 0x1F;
    uint32_t fg_g = (fg >> 11) & 0x1F;
    uint32_t fg_r = (fg >> 6)  & 0x1F;
    uint32_t fg_b = (fg >> 1)  & 0x1F;
    uint32_t og, or_, ob;
    if (lvl == 1) {
        og = (fg_g + dg * 3) >> 2;
        or_ = (fg_r + dr * 3) >> 2;
        ob = (fg_b + db * 3) >> 2;
    } else {
        og = (fg_g * 3 + dg) >> 2;
        or_ = (fg_r * 3 + dr) >> 2;
        ob = (fg_b * 3 + db) >> 2;
    }
    return (uint16_t)((og << 11) | (or_ << 6) | (ob << 1) | 1u);
}

static void draw_glyph(int pen_x, int top_y, const Mc2Glyph *g, uint16_t color) {
    if (!g) return;
    int gx0 = pen_x + g->bearing_x;
    for (int cy = 0; cy < 16; cy++) {
        int dy = top_y + cy;
        if (dy < 0 || dy >= SCR_H) continue;
        uint16_t *row = g_back_buf + dy * SCR_W;
        const uint8_t *src = g->bitmap + cy * 4;
        for (int b = 0; b < 4; b++) {
            uint8_t byte = src[b];
            if (!byte) continue;
            int bx = gx0 + (b << 2);
            for (int p = 0; p < 4; p++) {
                uint32_t lvl = (byte >> (6 - (p << 1))) & 3u;
                if (lvl) {
                    int dx = bx + p;
                    if (dx >= 0 && dx < SCR_W) {
                        row[dx] = blend_pixel_4(row[dx], color, lvl);
                    }
                }
            }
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
        const Mc2Glyph *g = get_glyph(find_glyph_idx(cp));
        w += g ? g->advance : 8;
    }
    return w;
}

static void draw_utf8(int x, int y, const char *str, uint16_t color) {
    int cx = x;
    const char *p = str;
    uint32_t cp;
    while ((cp = next_utf8(&p)) != 0) {
        const Mc2Glyph *g = get_glyph(find_glyph_idx(cp));
        draw_glyph(cx, y, g, color);
        cx += g ? g->advance : 8;
    }
}

static int measure_gstr(const uint16_t *gs, uint16_t len) {
    int w = 0;
    for (uint16_t i = 0; i < len; i++) {
        const Mc2Glyph *g = get_glyph(gs[i]);
        if (g && g->advance == 0) break;
        w += g ? g->advance : 8;
    }
    return w;
}

static void draw_gstr_wrapped(int x, int y, int max_w, int line_h,
                              const uint16_t *gs, uint16_t len, uint16_t color, int max_lines) {
    int cx = x;
    int cy = y;
    int line = 0;
    uint16_t nl_idx = find_glyph_idx('\n');
    uint16_t cr_idx = find_glyph_idx('\r');
    uint16_t sp_idx = find_glyph_idx(' ');

    for (uint16_t i = 0; i < len; i++) {
        uint16_t gid = gs[i];
        if (gid == cr_idx) continue;
        if (gid == nl_idx) {
            cx = x;
            cy += line_h;
            line++;
            if (line >= max_lines) break;
            continue;
        }
        const Mc2Glyph *g = get_glyph(gid);
        int adv = g ? g->advance : 8;
        if (cx > x && cx + adv > x + max_w) {
            cx = x;
            cy += line_h;
            line++;
            if (line >= max_lines) break;
            if (gid == sp_idx) continue;
        }
        draw_glyph(cx, cy, g, color);
        cx += adv;
    }
}

/* ---- 2D Panel & Drawing Primitives ---- */

static void fill_rect(int x, int y, int w, int h, uint16_t color) {
    if (x < 0) { w += x; x = 0; }
    if (y < 0) { h += y; y = 0; }
    if (x + w > SCR_W) w = SCR_W - x;
    if (y + h > SCR_H) h = SCR_H - y;
    if (w <= 0 || h <= 0) return;

    for (int py = y; py < y + h; py++) {
        uint16_t *row = g_back_buf + py * SCR_W + x;
        for (int px = 0; px < w; px++) {
            row[px] = color;
        }
    }
}

static void fill_rect_blend75(int x, int y, int w, int h, uint16_t fg) {
    if (x < 0) { w += x; x = 0; }
    if (y < 0) { h += y; y = 0; }
    if (x + w > SCR_W) w = SCR_W - x;
    if (y + h > SCR_H) h = SCR_H - y;
    if (w <= 0 || h <= 0) return;

    uint16_t fg75 = (uint16_t)((((fg >> 1) & 0x7BDE) + ((fg >> 2) & 0x39CE)) & 0xFFFE);
    for (int py = y; py < y + h; py++) {
        uint16_t *row = g_back_buf + py * SCR_W + x;
        for (int px = 0; px < w; px++) {
            uint16_t bg25 = (uint16_t)((row[px] >> 2) & 0x39CE);
            row[px] = (uint16_t)(fg75 + bg25) | 1u;
        }
    }
}

static void dim_screen_50(void) {
    uint32_t *p = (uint32_t *)g_back_buf;
    uint32_t n = (SCR_W * SCR_H) >> 1;
    for (uint32_t i = 0; i < n; i++) {
        p[i] = ((p[i] >> 1) & 0x7BDE7BDEu) | 0x00010001u;
    }
}

static void stroke_rect(int x, int y, int w, int h, int thick, uint16_t color) {
    fill_rect(x, y, w, thick, color);
    fill_rect(x, y + h - thick, w, thick, color);
    fill_rect(x, y, thick, h, color);
    fill_rect(x + w - thick, y, thick, h, color);
}

static void draw_panel(int x, int y, int w, int h, uint16_t fill, uint16_t border, int translucent) {
    if (translucent) fill_rect_blend75(x, y, w, h, fill);
    else fill_rect(x, y, w, h, fill);
    stroke_rect(x, y, w, h, 2, border);
    stroke_rect(x + 3, y + 3, w - 6, h - 6, 1, border);
}

/* ---- Asset Loaders ---- */

static int load_bg_bin(const char *path) {
    FILE *f = fopen(path, "rb");
    if (!f) return -1;
    Mc2BgHeader hdr;
    if (fread(&hdr, sizeof(hdr), 1, f) != 1 ||
        memcmp(hdr.magic, "MC2B", 4) != 0 ||
        hdr.w != SCR_W || hdr.h != SCR_H ||
        hdr.payload_sz > IO_SCRATCH_SZ) {
        fclose(f);
        return -1;
    }
    if (hdr.flags == 0) {
        size_t need = (size_t)SCR_W * SCR_H * 2u;
        size_t rd = fread(g_bg_buf, 1, need, f);
        fclose(f);
        return (rd == need) ? 0 : -1;
    }

    if (fread(g_io_scratch, 1, hdr.payload_sz, f) != hdr.payload_sz) {
        fclose(f);
        return -1;
    }
    fclose(f);

    /* Decode PackBits-16 stream */
    const uint8_t *src = g_io_scratch;
    const uint8_t *end = g_io_scratch + hdr.payload_sz;
    uint16_t *dst = g_bg_buf;
    uint16_t *dst_end = g_bg_buf + (SCR_W * SCR_H);

    while (src < end && dst < dst_end) {
        int8_t tag = (int8_t)(*src++);
        if (tag >= 0) {
            int cnt = (int)tag + 1;
            if (dst + cnt > dst_end) cnt = (int)(dst_end - dst);
            for (int i = 0; i < cnt; i++) {
                uint16_t w = (uint16_t)((src[0] << 8) | src[1]);
                src += 2;
                *dst++ = w;
            }
        } else if (tag != -128) {
            int cnt = 1 - (int)tag;
            uint16_t w = (uint16_t)((src[0] << 8) | src[1]);
            src += 2;
            if (dst + cnt > dst_end) cnt = (int)(dst_end - dst);
            for (int i = 0; i < cnt; i++) {
                *dst++ = w;
            }
        }
    }
    return 0;
}

static int load_sprite_bin(CachedSprite *sp, const char *path, int id) {
    if (sp->loaded_id == id) return 0;
    FILE *f = fopen(path, "rb");
    if (!f) return -1;
    Mc2CharHeader hdr;
    if (fread(&hdr, sizeof(hdr), 1, f) != 1 ||
        memcmp(hdr.magic, "MC2C", 4) != 0 ||
        hdr.h > SCR_H || hdr.payload_sz > MAX_CHAR_SZ) {
        fclose(f);
        return -1;
    }
    if (fread(sp->raw, 1, hdr.payload_sz, f) != hdr.payload_sz) {
        fclose(f);
        return -1;
    }
    fclose(f);

    sp->w = hdr.w;
    sp->h = hdr.h;
    const uint8_t *p = sp->raw;
    for (uint16_t y = 0; y < hdr.h; y++) {
        sp->row_ptrs[y] = p;
        uint8_t nruns = *p++;
        for (uint8_t r = 0; r < nruns; r++) {
            p += 2; /* x0 */
            uint16_t rlen = (uint16_t)((p[0] << 8) | p[1]);
            p += 2 + (size_t)rlen * 2u;
        }
    }
    sp->loaded_id = id;
    return 0;
}

static int load_qr_bin(const char *path) {
    FILE *f = fopen(path, "rb");
    if (!f) return -1;
    Mc2QrHeader hdr;
    if (fread(&hdr, sizeof(hdr), 1, f) != 1 ||
        memcmp(hdr.magic, "MC2Q", 4) != 0) {
        fclose(f);
        return -1;
    }
    size_t bytes = (size_t)hdr.w * hdr.h * 2u;
    if (bytes > QR_BUF_SZ || fread(g_qr_buf, 1, bytes, f) != bytes) {
        fclose(f);
        return -1;
    }
    fclose(f);
    g_qr_w = hdr.w;
    g_qr_h = hdr.h;
    return 0;
}

static void draw_sprite(const CachedSprite *sp, int cx, int bottom_y,
                        int flip, int dimmed, int scale_pct) {
    if (!sp || sp->loaded_id < 0 || sp->w == 0 || sp->h == 0) return;
    if (scale_pct <= 0 || scale_pct >= 100) scale_pct = 100;

    if (scale_pct == 100) {
        int x0 = cx - (int)(sp->w >> 1);
        int y0 = bottom_y - (int)sp->h;
        for (int sy = 0; sy < (int)sp->h; sy++) {
            int dy = y0 + sy;
            if (dy < 0 || dy >= SCR_H) continue;
            uint16_t *dst_row = g_back_buf + dy * SCR_W;
            const uint8_t *p = sp->row_ptrs[sy];
            uint8_t nruns = *p++;
            for (uint8_t r = 0; r < nruns; r++) {
                uint16_t rx = (uint16_t)((p[0] << 8) | p[1]);
                uint16_t rlen = (uint16_t)((p[2] << 8) | p[3]);
                p += 4;
                const uint8_t *spx = p;
                p += (size_t)rlen * 2u;

                if (!flip) {
                    int dx_base = x0 + (int)rx;
                    int s = 0, e = (int)rlen;
                    if (dx_base < 0) s = -dx_base;
                    if (dx_base + e > SCR_W) e = SCR_W - dx_base;
                    if (!dimmed) {
                        for (int k = s; k < e; k++) {
                            const uint8_t *spb = spx + (k << 1);
                            dst_row[dx_base + k] = (uint16_t)((spb[0] << 8) | spb[1]);
                        }
                    } else {
                        for (int k = s; k < e; k++) {
                            const uint8_t *spb = spx + (k << 1);
                            uint16_t c = (uint16_t)((spb[0] << 8) | spb[1]);
                            dst_row[dx_base + k] = (uint16_t)((((c >> 1) & 0x7BDE) + ((c >> 2) & 0x39CE)) | 1u);
                        }
                    }
                } else {
                    int dx_end = x0 + (int)sp->w - 1 - (int)rx;
                    for (int k = 0; k < (int)rlen; k++) {
                        int dx = dx_end - k;
                        if (dx >= 0 && dx < SCR_W) {
                            const uint8_t *spb = spx + (k << 1);
                            uint16_t c = (uint16_t)((spb[0] << 8) | spb[1]);
                            if (dimmed) c = (uint16_t)((((c >> 1) & 0x7BDE) + ((c >> 2) & 0x39CE)) | 1u);
                            dst_row[dx] = c;
                        }
                    }
                }
            }
        }
        return;
    }

    /* Scaled path (e.g. 84% for 3-actor scenes) */
    int dw = ((int)sp->w * scale_pct) / 100;
    int dh = ((int)sp->h * scale_pct) / 100;
    if (dw <= 0 || dh <= 0) return;
    int x0 = cx - (dw >> 1);
    int y0 = bottom_y - dh;

    uint32_t step_fp = (100u << 16) / (uint32_t)scale_pct;
    uint32_t sy_fp = 0;
    for (int dy_rel = 0; dy_rel < dh; dy_rel++, sy_fp += step_fp) {
        int dy = y0 + dy_rel;
        if (dy < 0 || dy >= SCR_H) continue;
        int sy = (int)(sy_fp >> 16);
        if (sy >= (int)sp->h) sy = (int)sp->h - 1;
        uint16_t *dst_row = g_back_buf + dy * SCR_W;
        const uint8_t *p = sp->row_ptrs[sy];
        uint8_t nruns = *p++;
        for (uint8_t r = 0; r < nruns; r++) {
            uint16_t rx = (uint16_t)((p[0] << 8) | p[1]);
            uint16_t rlen = (uint16_t)((p[2] << 8) | p[3]);
            p += 4;
            const uint8_t *spx = p;
            p += (size_t)rlen * 2u;

            int sx_end = (int)rx + (int)rlen;
            int dx0 = ((int)rx * scale_pct) / 100;
            int dx1 = (sx_end * scale_pct + 99) / 100;
            if (dx1 > dw) dx1 = dw;

            uint32_t sx_fp = (uint32_t)dx0 * step_fp;
            for (int dx_rel = dx0; dx_rel < dx1; dx_rel++, sx_fp += step_fp) {
                int sx = (int)(sx_fp >> 16) - (int)rx;
                if (sx < 0) sx = 0;
                if (sx >= (int)rlen) sx = (int)rlen - 1;
                int dx = flip ? (x0 + dw - 1 - dx_rel) : (x0 + dx_rel);
                if (dx >= 0 && dx < SCR_W) {
                    const uint8_t *spb = spx + (sx << 1);
                    uint16_t c = (uint16_t)((spb[0] << 8) | spb[1]);
                    if (dimmed) c = (uint16_t)((((c >> 1) & 0x7BDE) + ((c >> 2) & 0x39CE)) | 1u);
                    dst_row[dx] = c;
                }
            }
        }
    }
}

static void draw_qr_card(int x, int y) {
    if (!g_qr_buf || g_qr_w == 0) return;
    for (int py = 0; py < (int)g_qr_h; py++) {
        int dy = y + py;
        if (dy < 0 || dy >= SCR_H) continue;
        uint16_t *dst = g_back_buf + dy * SCR_W + x;
        const uint16_t *src = g_qr_buf + py * (int)g_qr_w;
        memcpy(dst, src, (size_t)g_qr_w * 2u);
    }
}

/* ---- Public API ---- */

int render_init(void) {
    g_saved_ssp = _iocs_b_super(0);
    _iocs_crtmod(12); /* 512x512 65536-color 31kHz */
    _iocs_g_clr_on();
    _iocs_b_curoff();

    /* Frame 384 active scanlines vertically centered in 31kHz timing */
    volatile uint16_t *crtc = (volatile uint16_t *)0xE80000;
    crtc[6] = 104;
    crtc[7] = 488;
    *(volatile uint16_t *)0xE82600 = 0x0041;

    g_bg_buf = (uint16_t *)malloc((size_t)SCR_W * SCR_H * 2u);
    g_back_buf = (uint16_t *)malloc((size_t)SCR_W * SCR_H * 2u);
    g_io_scratch = (uint8_t *)malloc(IO_SCRATCH_SZ);
    g_qr_buf = (uint16_t *)malloc(QR_BUF_SZ);
    g_title_logo.raw = (uint8_t *)malloc(MAX_CHAR_SZ);
    g_title_logo.loaded_id = -99;
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) {
        g_sprites[i].raw = (uint8_t *)malloc(MAX_CHAR_SZ);
        g_sprites[i].loaded_id = -99;
        if (!g_sprites[i].raw) return -1;
    }
    if (!g_bg_buf || !g_back_buf || !g_io_scratch || !g_qr_buf || !g_title_logo.raw) {
        return -1;
    }

    memset(g_bg_buf, 0, (size_t)SCR_W * SCR_H * 2u);
    memset(g_back_buf, 0, (size_t)SCR_W * SCR_H * 2u);

    if (load_font_bin("DATA\\FONT.BIN") != 0) return -1;
    load_sprite_bin(&g_title_logo, "DATA\\TITLELG.BIN", 1);
    load_qr_bin("DATA\\QR.BIN");
    return 0;
}

void render_shutdown(void) {
    if (g_font_cps) { free(g_font_cps); g_font_cps = NULL; }
    if (g_font_glyphs) { free(g_font_glyphs); g_font_glyphs = NULL; }
    if (g_bg_buf) { free(g_bg_buf); g_bg_buf = NULL; }
    if (g_back_buf) { free(g_back_buf); g_back_buf = NULL; }
    if (g_io_scratch) { free(g_io_scratch); g_io_scratch = NULL; }
    if (g_qr_buf) { free(g_qr_buf); g_qr_buf = NULL; }
    if (g_title_logo.raw) { free(g_title_logo.raw); g_title_logo.raw = NULL; }
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) {
        if (g_sprites[i].raw) { free(g_sprites[i].raw); g_sprites[i].raw = NULL; }
    }
    if (g_saved_ssp > 0) {
        _iocs_b_super(g_saved_ssp);
        g_saved_ssp = 0;
    }
}

void render_load_title(void) {
    g_loaded_bg_id = -2;
    g_active_actor_count = 0;
    load_bg_bin("DATA\\TITLEBG.BIN");
}

void render_sync_scene(const MnadvStory *story, const MnadvUiState *ui) {
    const MnadvStoryNode *n = story_node(story, ui->node_id);
    if (!n) return;

    if (n->bg_id >= 0 && n->bg_id != g_loaded_bg_id) {
        char path[40];
        snprintf(path, sizeof(path), "DATA\\BG\\BG%03d.BIN", n->bg_id);
        if (load_bg_bin(path) == 0) {
            g_loaded_bg_id = n->bg_id;
        }
    }

    int count = n->actor_count;
    if (count > MNADV_MAX_ACTORS) count = MNADV_MAX_ACTORS;
    g_active_actor_count = count;
    for (int i = 0; i < count; i++) {
        g_active_actors[i] = n->actors[i];
        int cid = n->actors[i].char_id;
        if (cid >= 0 && cid != g_sprites[i].loaded_id) {
            char path[40];
            snprintf(path, sizeof(path), "DATA\\CH\\CH%03d.BIN", cid);
            load_sprite_bin(&g_sprites[i], path, cid);
        }
    }
}

static void draw_ui_overlay(const MnadvStory *story, const MnadvUiState *ui) {
    if (ui->mode == SCREEN_TITLE) {
        draw_sprite(&g_title_logo, SCR_W / 2, 10 + (int)g_title_logo.h, 0, 0, 100);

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
            int bx = 146;
            int by = 210 + i * 35;
            int bw = 220;
            int bh = 28;
            int selected = (ui->title_cursor == i);
            int disabled = (i == 1 && !ui->has_save);
            uint16_t fill = selected ? C_BTN_SEL : C_PAPER_SOL;
            uint16_t border = selected ? C_BLUE : C_BORDER_DIM;
            uint16_t txt_c = disabled ? C_MUTED : C_INK;

            draw_panel(bx, by, bw, bh, fill, border, 0);
            int tw = measure_utf8(items[i]);
            draw_utf8(bx + (bw - tw) / 2, by + 7, items[i], txt_c);
        }

        const char *sub = "X68000 Free Edition (Ch.1-2)";
        int sw = measure_utf8(sub);
        fill_rect_blend75(SCR_W / 2 - sw / 2 - 10, 354, sw + 20, 22, C_BLACK);
        draw_utf8(SCR_W / 2 - sw / 2, 358, sub, C_WHITE);
    } else if (ui->mode == SCREEN_GAMEPLAY) {
        const MnadvStoryNode *n = story_node(story, ui->node_id);
        if (n && !ui->hide_ui) {
            if (n->choice_count > 0) {
                int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                int start_y = (cnt == 1) ? 148 : (148 - cnt * 18);
                for (int i = 0; i < cnt; i++) {
                    int bx = 86;
                    int by = start_y + i * 38;
                    int bw = 340;
                    int bh = 30;
                    int sel = (ui->choice_cursor == i);
                    draw_panel(bx, by, bw, bh, sel ? C_BTN_SEL : C_PAPER_SOL, sel ? C_BLUE : C_BORDER_DIM, 0);
                    const uint16_t *cs = story_str(story, n->choice_off[i]);
                    if (cs) {
                        int tw = measure_gstr(cs, n->choice_len[i]);
                        int tx = bx + (bw - tw) / 2;
                        if (tx < bx + 10) tx = bx + 10;
                        draw_gstr_wrapped(tx, by + 8, bw - 20, 17, cs, n->choice_len[i], C_INK, 1);
                    }
                }
            }

            if (n->speaker_len > 0) {
                const uint16_t *spk = story_str(story, n->speaker_off);
                if (spk) {
                    int sw = measure_gstr(spk, n->speaker_len);
                    int pw = sw + 28;
                    if (pw < 100) pw = 100;
                    if (pw > 240) pw = 240;
                    draw_panel(22, 236, pw, 26, C_PAPER_SOL, C_BLUE, 0);
                    draw_gstr_wrapped(34, 242, pw - 24, 17, spk, n->speaker_len, C_BLUE, 1);
                }
            }

            draw_panel(22, 264, 468, 112, C_PAPER, C_BLUE, 1);
            if (n->text_len > 0) {
                const uint16_t *txt = story_str(story, n->text_off);
                if (txt) {
                    draw_gstr_wrapped(36, 272, 440, 19, txt, n->text_len, C_INK, 4);
                }
            }

            const char *hint = (ui->locale == MNADV_LOCALE_ZH)
                ? "Z/A:确定  X/B:隐藏框  S:存档  L:语言  ESC:菜单"
                : "Z/A:決定  X/B:非表示  S:セーブ  L:言語  ESC:メニュー";
            draw_utf8(36, 355, hint, C_MUTED);
            if (n->choice_count == 0) {
                draw_utf8(464, 355, "▼", C_BLUE);
            }
        }
    } else if (ui->mode == SCREEN_PAUSE) {
        dim_screen_50();
        draw_panel(106, 54, 300, 276, C_PAPER_SOL, C_BLUE, 0);
        const char *hdr = "PAUSE MENU";
        int hw = measure_utf8(hdr);
        draw_utf8(SCR_W / 2 - hw / 2, 66, hdr, C_BLUE);

        const char *opts_ja[6] = {
            "ゲームに戻る",
            "HDD にセーブ (MNADVSAV.DAT)",
            "HDD からロード",
            "言語切替：日本語 / 简体中文",
            "Steam 製品版 (QR)",
            "タイトルへ戻る"
        };
        const char *opts_zh[6] = {
            "继续游戏（返回剧情）",
            "存档到硬盘 (MNADVSAV.DAT)",
            "从硬盘读取存档",
            "切换语言：日本語 / 简体中文",
            "Steam 完整版 (QR)",
            "返回标题界面"
        };
        const char **opts = (ui->locale == MNADV_LOCALE_ZH) ? opts_zh : opts_ja;
        for (int i = 0; i < 6; i++) {
            int bx = 128;
            int by = 98 + i * 36;
            int bw = 256;
            int bh = 28;
            int sel = (ui->pause_cursor == i);
            draw_panel(bx, by, bw, bh, sel ? C_BTN_SEL : C_PAPER_SOL, sel ? C_BLUE : C_BORDER_DIM, 0);
            int tw = measure_utf8(opts[i]);
            draw_utf8(bx + (bw - tw) / 2, by + 7, opts[i], C_INK);
        }
    } else if (ui->mode == SCREEN_STEAM_QR) {
        dim_screen_50();
        draw_panel(24, 28, 464, 328, C_PAPER_SOL, C_BLUE, 0);

        if (ui->locale == MNADV_LOCALE_ZH) {
            draw_utf8(42, 46, "Steam 完整版购买指引", C_BLUE);
            fill_rect(42, 66, 232, 2, C_BLUE);
            draw_utf8(42, 80,  "免费体验版（第1–2章）至此结束。", C_INK);
            draw_utf8(42, 110, "第3章起的完整剧情、高清CG、6国语言", C_INK);
            draw_utf8(42, 130, "与 Steam 成就可在 Steam 完整版体验。", C_INK);
            draw_utf8(42, 166, "请使用手机扫描右侧二维码", C_INK);
            draw_utf8(42, 186, "前往 Steam 商店主页。", C_INK);
            draw_utf8(42, 324, "Z / X / ESC：返回   L：切换语言", C_MUTED);
        } else {
            draw_utf8(42, 46, "Steam 製品版のご案内", C_BLUE);
            fill_rect(42, 66, 232, 2, C_BLUE);
            draw_utf8(42, 80,  "無料体験版（第1・2章）はここまでです。", C_INK);
            draw_utf8(42, 110, "第3章以降の物語・高画質CG・全6言語・", C_INK);
            draw_utf8(42, 130, "実績は Steam 製品版でお楽しみ頂けます。", C_INK);
            draw_utf8(42, 166, "右の QR コードをスマホで読み取り、", C_INK);
            draw_utf8(42, 186, "ストアページへお進みください。", C_INK);
            draw_utf8(42, 324, "Z / X / ESC：戻る   L：言語切替", C_MUTED);
        }

        draw_qr_card(302, 68);

        draw_panel(42, 266, 428, 28, C_BTN_SEL, C_BLUE, 0);
        const char *url = "https://mc2.wawe.jp/";
        int uw = measure_utf8(url);
        draw_utf8(SCR_W / 2 - uw / 2, 273, url, C_BLUE);
    }

    if (ui->toast_timer > 0 && ui->toast_msg) {
        int tw = measure_utf8(ui->toast_msg);
        int bw = tw + 28;
        int bx = SCR_W / 2 - bw / 2;
        draw_panel(bx, 14, bw, 28, C_TOAST_BG, C_GOLD, 0);
        draw_utf8(bx + 14, 21, ui->toast_msg, C_WHITE);
    }
}

void render_draw_frame(const MnadvStory *story, const MnadvUiState *ui) {
    /* 1. Copy 512x384 background */
    memcpy(g_back_buf, g_bg_buf, (size_t)SCR_W * SCR_H * 2u);

    /* 2. Draw stage characters (sorted back-to-front: non-FRONT then FRONT) */
    if (ui->mode == SCREEN_GAMEPLAY || ui->mode == SCREEN_PAUSE) {
        for (int pass = 0; pass < 2; pass++) {
            for (int i = 0; i < g_active_actor_count; i++) {
                const Mc2Actor *a = &g_active_actors[i];
                if (a->char_id < 0) continue;
                int is_front = (a->flags & X68_ACTOR_FLAG_FRONT) != 0;
                if (is_front != pass) continue;
                int flip = (a->flags & X68_ACTOR_FLAG_FLIP) != 0;
                int dim = (a->flags & X68_ACTOR_FLAG_DIMMED) != 0;
                int by = ui->hide_ui ? SCR_H : (int)a->bottom_y_px;
                draw_sprite(&g_sprites[i], (int)a->center_x_px, by, flip, dim, (int)a->scale_pct);
            }
        }
    }

    /* 3. Draw UI overlay */
    draw_ui_overlay(story, ui);

    /* 4. Wait for VBlank & fast 32-bit blit to G-RAM (0xC00000) */
    volatile uint8_t *gpip = (volatile uint8_t *)0xE88001;
    uint32_t spin = 0;
    while ((*gpip & 0x10u) != 0 && ++spin < 60000u) {}

    const uint32_t *src = (const uint32_t *)g_back_buf;
    volatile uint32_t *dst = (volatile uint32_t *)GRAM_BASE;
    uint32_t words32 = (SCR_W * SCR_H) >> 1;
    for (uint32_t i = 0; i < words32; i++) {
        dst[i] = src[i];
    }
}
