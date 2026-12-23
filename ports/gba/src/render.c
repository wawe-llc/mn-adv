#include "render.h"
#include "gba_hw.h"
#include "pack.h"

#define CHAR_MAX_PX 22528

typedef struct __attribute__((packed)) {
    char magic[4];
    uint16_t version;
    uint16_t glyph_count;
    uint16_t cell_w;
    uint16_t cell_h;
} GbaFontHeader;

typedef struct __attribute__((packed)) {
    uint32_t codepoint;
    uint8_t advance;
    int8_t bearing_x;
    int8_t bearing_y;
    uint8_t pad;
} GbaGlyphMeta;

typedef struct __attribute__((packed)) {
    uint16_t w;
    uint16_t h;
    uint16_t top_pad;
    uint16_t full_h;
} GbaSpriteHeader;

typedef struct __attribute__((packed)) {
    uint16_t w;
    uint16_t h;
} GbaQrHeader;

static uint16_t g_backbuf[GBA_W * GBA_H] __attribute__((aligned(4))) EWRAM_BSS;
static uint8_t  g_bg_px[GBA_W * GBA_H]   __attribute__((aligned(4))) EWRAM_BSS;
static uint16_t g_bg_pal[256]            __attribute__((aligned(4))) EWRAM_BSS;

static uint8_t  g_char_px[MNADV_MAX_ACTORS][CHAR_MAX_PX] __attribute__((aligned(4))) EWRAM_BSS;
static uint16_t g_char_pal[MNADV_MAX_ACTORS][256]        __attribute__((aligned(4))) EWRAM_BSS;
static uint16_t g_char_w[MNADV_MAX_ACTORS];
static uint16_t g_char_h[MNADV_MAX_ACTORS];
static uint16_t g_char_top_pad[MNADV_MAX_ACTORS];
static uint16_t g_char_full_h[MNADV_MAX_ACTORS];
static int      g_loaded_char_ids[MNADV_MAX_ACTORS] = { -99, -99, -99 };

static int      g_loaded_bg_id = -99;
static int      g_active_actor_count = 0;
static GbaActor g_active_actors[MNADV_MAX_ACTORS];

static const GbaFontHeader *g_font11_hdr = 0;
static const uint8_t *g_font11_recs = 0;
static uint32_t g_font11_stride = 0;

static const GbaFontHeader *g_font8_hdr = 0;
static const uint8_t *g_font8_recs = 0;
static uint32_t g_font8_stride = 0;

static const uint8_t *g_qr_blob = 0;

/* GBA BGR555 palette matching MC2 parchment + cobalt blue */
#define C5_PAPER      RGB5(30, 29, 26)
#define C5_BTN_SEL    RGB5(31, 29, 20)
#define C5_BLUE       RGB5(5, 9, 16)
#define C5_INK        RGB5(3, 5, 10)
#define C5_MUTED      RGB5(12, 14, 16)
#define C5_BORDER_LT  RGB5(14, 17, 21)
#define C5_TOAST_BG   RGB5(4, 7, 13)
#define C5_GOLD       RGB5(28, 22, 6)
#define C5_WHITE      RGB5(31, 31, 31)
#define C5_BLACK      RGB5(0, 0, 0)

IWRAM_CODE static void lz77_decompress(const uint8_t *src, uint8_t *dst, uint32_t max_out) {
    uint32_t hdr = (uint32_t)src[0] | ((uint32_t)src[1] << 8) |
                   ((uint32_t)src[2] << 16) | ((uint32_t)src[3] << 24);
    uint32_t out_len = hdr >> 8;
    if (out_len > max_out) out_len = max_out;

    const uint8_t *p = src + 4;
    uint32_t out_pos = 0;

    while (out_pos < out_len) {
        uint8_t flags = *p++;
        for (int bit = 0; bit < 8 && out_pos < out_len; bit++) {
            if (flags & 0x80u) {
                uint8_t b0 = *p++;
                uint8_t b1 = *p++;
                uint32_t len = ((uint32_t)(b0 >> 4) & 0x0Fu) + 3u;
                uint32_t disp = (((uint32_t)(b0 & 0x0Fu) << 8) | (uint32_t)b1) + 1u;
                if (disp > out_pos) disp = out_pos;
                for (uint32_t k = 0; k < len && out_pos < out_len; k++) {
                    dst[out_pos] = dst[out_pos - disp];
                    out_pos++;
                }
            } else {
                dst[out_pos++] = *p++;
            }
            flags <<= 1;
        }
    }
}

static const GbaGlyphMeta *find_glyph(const GbaFontHeader *hdr, const uint8_t *recs,
                                      uint32_t stride, uint32_t cp, const uint8_t **out_bmp) {
    if (!hdr || !recs || hdr->glyph_count == 0) return 0;
    uint32_t lo = 0, hi = hdr->glyph_count;
    while (lo < hi) {
        uint32_t mid = lo + ((hi - lo) >> 1);
        const GbaGlyphMeta *m = (const GbaGlyphMeta *)(recs + mid * stride);
        uint32_t mcp = m->codepoint;
        if (mcp == cp) {
            if (out_bmp) *out_bmp = (const uint8_t *)(m + 1);
            return m;
        }
        if (mcp < cp) lo = mid + 1;
        else hi = mid;
    }
    return 0;
}

static uint32_t next_utf8(const char **p) {
    const uint8_t *s = (const uint8_t *)*p;
    if (*s == 0) return 0;
    uint32_t cp;
    if (s[0] < 0x80u) {
        cp = s[0]; *p += 1;
    } else if ((s[0] & 0xE0u) == 0xC0u && s[1]) {
        cp = ((s[0] & 0x1Fu) << 6) | (s[1] & 0x3Fu); *p += 2;
    } else if ((s[0] & 0xF0u) == 0xE0u && s[1] && s[2]) {
        cp = ((s[0] & 0x0Fu) << 12) | ((s[1] & 0x3Fu) << 6) | (s[2] & 0x3Fu); *p += 3;
    } else {
        cp = '?'; *p += 1;
    }
    return cp;
}

static inline uint16_t blend_bgr555_2bit(uint16_t dst, uint16_t fg, uint32_t a2) {
    if (a2 == 3u) return fg;
    uint32_t dr = dst & 31u;
    uint32_t dg = (dst >> 5) & 31u;
    uint32_t db = (dst >> 10) & 31u;
    uint32_t fr = fg & 31u;
    uint32_t fg_ = (fg >> 5) & 31u;
    uint32_t fb = (fg >> 10) & 31u;
    uint32_t r, g, b;
    if (a2 == 1u) {
        r = (dr * 5u + fr * 3u) >> 3;
        g = (dg * 5u + fg_ * 3u) >> 3;
        b = (db * 5u + fb * 3u) >> 3;
    } else { /* a2 == 2u */
        r = (dr * 3u + fr * 5u) >> 3;
        g = (dg * 3u + fg_ * 5u) >> 3;
        b = (db * 3u + fb * 5u) >> 3;
    }
    return (uint16_t)(r | (g << 5) | (b << 10));
}

static void fill_rect(int x, int y, int w, int h, uint16_t color) {
    if (x < 0) { w += x; x = 0; }
    if (y < 0) { h += y; y = 0; }
    if (x + w > GBA_W) w = GBA_W - x;
    if (y + h > GBA_H) h = GBA_H - y;
    if (w <= 0 || h <= 0) return;

    for (int py = y; py < y + h; py++) {
        uint16_t *row = g_backbuf + py * GBA_W + x;
        for (int px = 0; px < w; px++) {
            row[px] = color;
        }
    }
}

static void fill_rect_translucent(int x, int y, int w, int h, uint16_t paper_col) {
    if (x < 0) { w += x; x = 0; }
    if (y < 0) { h += y; y = 0; }
    if (x + w > GBA_W) w = GBA_W - x;
    if (y + h > GBA_H) h = GBA_H - y;
    if (w <= 0 || h <= 0) return;

    uint32_t pr = (paper_col & 31u) * 15u;
    uint32_t pg = ((paper_col >> 5) & 31u) * 15u;
    uint32_t pb = ((paper_col >> 10) & 31u) * 15u;

    for (int py = y; py < y + h; py++) {
        uint16_t *row = g_backbuf + py * GBA_W + x;
        for (int px = 0; px < w; px++) {
            uint16_t dst = row[px];
            uint32_t r = ((dst & 31u) + pr) >> 4;
            uint32_t g = (((dst >> 5) & 31u) + pg) >> 4;
            uint32_t b = (((dst >> 10) & 31u) + pb) >> 4;
            row[px] = (uint16_t)(r | (g << 5) | (b << 10));
        }
    }
}

static void dim_screen_50(void) {
    for (int i = 0; i < GBA_W * GBA_H; i++) {
        uint16_t c = g_backbuf[i];
        g_backbuf[i] = (uint16_t)((c >> 1) & 0x3DEFu);
    }
}

static void stroke_rect(int x, int y, int w, int h, uint16_t color) {
    fill_rect(x, y, w, 1, color);
    fill_rect(x, y + h - 1, w, 1, color);
    fill_rect(x, y, 1, h, color);
    fill_rect(x + w - 1, y, 1, h, color);
}

static void draw_panel(int x, int y, int w, int h, uint16_t fill, uint16_t border, int translucent) {
    if (translucent) fill_rect_translucent(x, y, w, h, fill);
    else fill_rect(x, y, w, h, fill);
    stroke_rect(x, y, w, h, border);
}

static void draw_glyph(const GbaFontHeader *hdr, const uint8_t *recs, uint32_t stride,
                       int pen_x, int top_y, const GbaGlyphMeta *m, const uint8_t *bmp, uint16_t fg) {
    (void)recs;
    if (!m || !bmp) return;
    int cw = hdr->cell_w;
    int ch = hdr->cell_h;
    int row_bytes = (cw + 3) >> 2;
    int gx0 = pen_x + m->bearing_x;

    for (int cy = 0; cy < ch; cy++) {
        int dy = top_y + cy;
        if (dy < 0 || dy >= GBA_H) continue;
        uint16_t *row = g_backbuf + dy * GBA_W;
        const uint8_t *src = bmp + cy * row_bytes;
        for (int bx = 0; bx < row_bytes; bx++) {
            uint8_t byte = src[bx];
            if (!byte) continue;
            int base_x = gx0 + (bx << 2);
            for (int k = 0; k < 4; k++) {
                uint32_t a2 = (byte >> (k << 1)) & 3u;
                if (a2) {
                    int dx = base_x + k;
                    if (dx >= 0 && dx < GBA_W) {
                        row[dx] = blend_bgr555_2bit(row[dx], fg, a2);
                    }
                }
            }
        }
    }
    (void)stride;
}

static int measure_cp11(const uint16_t *cps, uint16_t len) {
    int w = 0;
    for (uint16_t i = 0; i < len; i++) {
        if (cps[i] == '\n') break;
        const uint8_t *bmp = 0;
        const GbaGlyphMeta *m = find_glyph(g_font11_hdr, g_font11_recs, g_font11_stride, cps[i], &bmp);
        w += m ? m->advance : 6;
    }
    return w;
}

static int measure_utf8(const GbaFontHeader *hdr, const uint8_t *recs, uint32_t stride, const char *str) {
    int w = 0;
    const char *p = str;
    uint32_t cp;
    while ((cp = next_utf8(&p)) != 0) {
        const uint8_t *bmp = 0;
        const GbaGlyphMeta *m = find_glyph(hdr, recs, stride, cp, &bmp);
        w += m ? m->advance : 5;
    }
    return w;
}

static void draw_utf8(const GbaFontHeader *hdr, const uint8_t *recs, uint32_t stride,
                      int x, int y, const char *str, uint16_t fg) {
    int cx = x;
    const char *p = str;
    uint32_t cp;
    while ((cp = next_utf8(&p)) != 0) {
        const uint8_t *bmp = 0;
        const GbaGlyphMeta *m = find_glyph(hdr, recs, stride, cp, &bmp);
        draw_glyph(hdr, recs, stride, cx, y, m, bmp, fg);
        cx += m ? m->advance : 5;
    }
}

static void draw_cp11_range(int x, int y, int max_w, int line_h,
                            const uint16_t *cps, uint16_t start, uint16_t end,
                            uint16_t fg, int max_lines) {
    int cx = x;
    int cy = y;
    int line = 0;
    for (uint16_t i = start; i < end; i++) {
        uint16_t cp = cps[i];
        if (cp == '\r') continue;
        if (cp == '\n') {
            cx = x;
            cy += line_h;
            line++;
            if (line >= max_lines) break;
            continue;
        }
        const uint8_t *bmp = 0;
        const GbaGlyphMeta *m = find_glyph(g_font11_hdr, g_font11_recs, g_font11_stride, cp, &bmp);
        int adv = m ? m->advance : 6;
        if (cx > x && cx + adv > x + max_w) {
            cx = x;
            cy += line_h;
            line++;
            if (line >= max_lines) break;
            if (cp == ' ') continue;
        }
        draw_glyph(g_font11_hdr, g_font11_recs, g_font11_stride, cx, cy, m, bmp, fg);
        cx += adv;
    }
}

IWRAM_CODE static void blit_bg_to_backbuf(void) {
    uint16_t *dst = g_backbuf;
    const uint8_t *src = g_bg_px;
    const uint16_t *pal = g_bg_pal;
    for (int i = 0; i < GBA_W * GBA_H; i++) {
        dst[i] = pal[src[i]];
    }
}

IWRAM_CODE static void blit_sprite_slot(int slot, int cx, int by, uint8_t scale_pct,
                                        int flip, int dimmed, int hide_ui, int is_prop) {
    uint16_t sw = g_char_w[slot];
    uint16_t sh = g_char_h[slot];
    if (sw == 0 || sh == 0) return;

    int pct = (scale_pct > 0) ? (int)scale_pct : 100;
    int eff_by = (hide_ui && !is_prop) ? GBA_H : by;

    int dw = (sw * pct + 50) / 100;
    int dh = (sh * pct + 50) / 100;
    int dfull_h = (g_char_full_h[slot] * pct + 50) / 100;
    int dtop_pad = (g_char_top_pad[slot] * pct + 50) / 100;
    if (dw <= 0 || dh <= 0) return;

    int x0 = cx - (dw >> 1);
    int y0 = eff_by - dfull_h + dtop_pad;

    uint16_t pal_eff[256];
    const uint16_t *src_pal = g_char_pal[slot];
    if (dimmed) {
        pal_eff[0] = 0;
        for (int i = 1; i < 256; i++) {
            uint16_t c = src_pal[i];
            uint32_t r = ((c & 31u) * 11u) >> 4;
            uint32_t g = (((c >> 5) & 31u) * 11u) >> 4;
            uint32_t b = (((c >> 10) & 31u) * 11u) >> 4;
            pal_eff[i] = (uint16_t)(r | (g << 5) | (b << 10));
        }
    } else {
        for (int i = 0; i < 256; i++) pal_eff[i] = src_pal[i];
    }

    const uint8_t *px_buf = g_char_px[slot];
    uint32_t inv_x = ((uint32_t)sw << 16) / (uint32_t)dw;
    uint32_t inv_y = ((uint32_t)sh << 16) / (uint32_t)dh;

    int sy_start = (y0 < 0) ? -y0 : 0;
    int sy_end = (y0 + dh > GBA_H) ? (GBA_H - y0) : dh;
    int sx_start = (x0 < 0) ? -x0 : 0;
    int sx_end = (x0 + dw > GBA_W) ? (GBA_W - x0) : dw;

    for (int dy = sy_start; dy < sy_end; dy++) {
        uint32_t src_y = (uint32_t)dy * inv_y >> 16;
        if (src_y >= sh) src_y = sh - 1;
        const uint8_t *srow = px_buf + src_y * sw;
        uint16_t *drow = g_backbuf + (y0 + dy) * GBA_W + x0;

        for (int dx = sx_start; dx < sx_end; dx++) {
            uint32_t src_x = (uint32_t)dx * inv_x >> 16;
            if (src_x >= sw) src_x = sw - 1;
            if (flip) src_x = (sw - 1u) - src_x;
            uint8_t idx = srow[src_x];
            if (idx) {
                drow[dx] = pal_eff[idx];
            }
        }
    }
}

static void load_bg_pack(uint32_t pack_id) {
    uint32_t sz = 0;
    const uint8_t *blob = (const uint8_t *)pack_find(pack_id, &sz);
    if (!blob || sz < 516) return;
    const uint16_t *pal = (const uint16_t *)blob;
    for (int i = 0; i < 256; i++) g_bg_pal[i] = pal[i];
    lz77_decompress(blob + 512, g_bg_px, GBA_W * GBA_H);
}

static void load_sprite_slot(int slot, uint32_t pack_id) {
    uint32_t sz = 0;
    const uint8_t *blob = (const uint8_t *)pack_find(pack_id, &sz);
    if (!blob || sz < sizeof(GbaSpriteHeader) + 516) {
        g_char_w[slot] = 0;
        g_char_h[slot] = 0;
        return;
    }
    const GbaSpriteHeader *hdr = (const GbaSpriteHeader *)blob;
    uint32_t px_count = (uint32_t)hdr->w * (uint32_t)hdr->h;
    if (px_count == 0 || px_count > CHAR_MAX_PX) {
        g_char_w[slot] = 0;
        g_char_h[slot] = 0;
        return;
    }
    g_char_w[slot] = hdr->w;
    g_char_h[slot] = hdr->h;
    g_char_top_pad[slot] = hdr->top_pad;
    g_char_full_h[slot] = hdr->full_h;
    const uint16_t *pal = (const uint16_t *)(blob + sizeof(GbaSpriteHeader));
    for (int i = 0; i < 256; i++) g_char_pal[slot][i] = pal[i];
    lz77_decompress(blob + sizeof(GbaSpriteHeader) + 512, g_char_px[slot], px_count);
}

static int init_font_ptr(uint32_t id, const GbaFontHeader **out_hdr,
                         const uint8_t **out_recs, uint32_t *out_stride) {
    uint32_t sz = 0;
    const uint8_t *blob = (const uint8_t *)pack_find(id, &sz);
    if (!blob || sz < sizeof(GbaFontHeader)) return -1;
    const GbaFontHeader *h = (const GbaFontHeader *)blob;
    if (h->magic[0] != 'M' || h->magic[1] != 'C' ||
        h->magic[2] != '2' || h->magic[3] != 'F') return -1;
    uint32_t row_bytes = ((uint32_t)h->cell_w + 3u) >> 2;
    *out_hdr = h;
    *out_recs = blob + sizeof(GbaFontHeader);
    *out_stride = sizeof(GbaGlyphMeta) + row_bytes * (uint32_t)h->cell_h;
    return 0;
}

int render_init(void) {
    if (init_font_ptr(PACK_ID_FONT_11, &g_font11_hdr, &g_font11_recs, &g_font11_stride) != 0) {
        return -1;
    }
    if (init_font_ptr(PACK_ID_FONT_8, &g_font8_hdr, &g_font8_recs, &g_font8_stride) != 0) {
        return -1;
    }
    uint32_t qr_sz = 0;
    g_qr_blob = (const uint8_t *)pack_find(PACK_ID_STEAMQR, &qr_sz);
    return 0;
}

void render_load_title(void) {
    g_loaded_bg_id = -2;
    g_active_actor_count = 0;
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) g_loaded_char_ids[i] = -99;
    load_bg_pack(PACK_ID_TITLEBG);
    /* Reuse actor slot 0 buffer to hold title logo while on title screen */
    load_sprite_slot(0, PACK_ID_TITLELG);
    g_loaded_char_ids[0] = -99;
}

void render_sync_scene(const GbaStory *story, GbaUiState *ui) {
    const GbaStoryNode *n = story_node(story, ui->node_id);
    if (!n) return;

    if (n->bg_id >= 0 && n->bg_id != g_loaded_bg_id) {
        load_bg_pack(PACK_ID_BG_BASE + (uint32_t)n->bg_id);
        g_loaded_bg_id = n->bg_id;
    }

    int count = n->actor_count;
    if (count > MNADV_MAX_ACTORS) count = MNADV_MAX_ACTORS;
    g_active_actor_count = count;
    for (int i = 0; i < count; i++) {
        g_active_actors[i] = n->actors[i];
        int cid = n->actors[i].char_id;
        if (cid >= 0 && cid != g_loaded_char_ids[i]) {
            load_sprite_slot(i, PACK_ID_CH_BASE + (uint32_t)cid);
            g_loaded_char_ids[i] = cid;
        }
    }
    render_calc_pages(story, ui);
}

void render_calc_pages(const GbaStory *story, GbaUiState *ui) {
    ui->page_idx = 0;
    ui->page_count = 1;
    ui->page_starts[0] = 0;

    const GbaStoryNode *n = story_node(story, ui->node_id);
    if (!n || n->text_len == 0) return;

    const uint16_t *cps = story_str(story, n->text_off);
    if (!cps) return;

    const int max_w = 216;
    const int max_lines = 3;
    int cx = 0;
    int line = 0;

    for (uint16_t i = 0; i < n->text_len; i++) {
        uint16_t cp = cps[i];
        if (cp == '\r') continue;
        if (cp == '\n') {
            cx = 0;
            line++;
            if (line >= max_lines && ui->page_count < MNADV_MAX_PAGES) {
                if (i + 1 < n->text_len) {
                    ui->page_starts[ui->page_count++] = i + 1;
                    line = 0;
                }
            }
            continue;
        }
        const uint8_t *bmp = 0;
        const GbaGlyphMeta *m = find_glyph(g_font11_hdr, g_font11_recs, g_font11_stride, cp, &bmp);
        int adv = m ? m->advance : 6;
        if (cx > 0 && cx + adv > max_w) {
            cx = 0;
            line++;
            if (line >= max_lines && ui->page_count < MNADV_MAX_PAGES) {
                uint16_t next_start = (cp == ' ' && i + 1 < n->text_len) ? (i + 1) : i;
                ui->page_starts[ui->page_count++] = next_start;
                line = 0;
                if (cp == ' ') continue;
            } else if (cp == ' ') {
                continue;
            }
        }
        cx += adv;
    }
}

static void draw_actors_layered(int hide_ui) {
    for (int pass = 0; pass < 2; pass++) {
        for (int i = 0; i < g_active_actor_count; i++) {
            const GbaActor *a = &g_active_actors[i];
            if (a->char_id < 0) continue;
            int front = (a->flags & GBA_ACTOR_FLAG_FRONT) != 0;
            if ((pass == 0 && front) || (pass == 1 && !front)) continue;
            int flip = (a->flags & GBA_ACTOR_FLAG_FLIP) != 0;
            int dimmed = (a->flags & GBA_ACTOR_FLAG_DIMMED) != 0;
            int is_prop = (a->flags & GBA_ACTOR_FLAG_PROP) != 0;
            blit_sprite_slot(i, a->center_x_px, a->bottom_y_px, a->scale_pct,
                             flip, dimmed, hide_ui, is_prop);
        }
    }
}

void render_compose(const GbaStory *story, const GbaUiState *ui) {
    blit_bg_to_backbuf();

    if (ui->mode == SCREEN_TITLE) {
        /* Draw logo centered at top */
        blit_sprite_slot(0, 120, 76, 100, 0, 0, 0, 1);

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
            int by = 78 + i * 18;
            int bw = 132;
            int bh = 16;
            int sel = (ui->title_cursor == i);
            int disabled = (i == 1 && !ui->has_save);
            uint16_t fill = sel ? C5_BTN_SEL : C5_PAPER;
            uint16_t border = sel ? C5_BLUE : C5_BORDER_LT;
            uint16_t txt_col = disabled ? C5_MUTED : C5_INK;
            draw_panel(bx, by, bw, bh, fill, border, sel ? 0 : 1);
            int tw = measure_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, items[i]);
            draw_utf8(g_font11_hdr, g_font11_recs, g_font11_stride,
                      bx + (bw - tw) / 2, by + 2, items[i], txt_col);
        }

        const char *sub = "GBA Free Edition (Ch.1-2)";
        int sw = measure_utf8(g_font8_hdr, g_font8_recs, g_font8_stride, sub);
        fill_rect(120 - sw / 2 - 4, 150, sw + 8, 10, C5_INK);
        draw_utf8(g_font8_hdr, g_font8_recs, g_font8_stride, 120 - sw / 2, 150, sub, C5_WHITE);
    } else if (ui->mode == SCREEN_GAMEPLAY || ui->mode == SCREEN_PAUSE) {
        draw_actors_layered(ui->hide_ui);

        const GbaStoryNode *n = story_node(story, ui->node_id);
        if (n && !ui->hide_ui) {
            int on_last_page = (ui->page_idx + 1 >= ui->page_count);
            if (n->choice_count > 0 && on_last_page) {
                int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                int start_y = 88 - cnt * 19;
                if (start_y < 6) start_y = 6;
                for (int i = 0; i < cnt; i++) {
                    int bx = 26;
                    int by = start_y + i * 19;
                    int bw = 188;
                    int bh = 16;
                    int sel = (ui->choice_cursor == i);
                    draw_panel(bx, by, bw, bh, sel ? C5_BTN_SEL : C5_PAPER, C5_BLUE, 0);
                    const uint16_t *cs = story_str(story, n->choice_off[i]);
                    if (cs) {
                        int tw = measure_cp11(cs, n->choice_len[i]);
                        int tx = bx + (bw - tw) / 2;
                        if (tx < bx + 4) tx = bx + 4;
                        draw_cp11_range(tx, by + 2, bw - 8, 12, cs, 0, n->choice_len[i], C5_INK, 1);
                    }
                }
            }

            if (n->speaker_len > 0) {
                const uint16_t *spk = story_str(story, n->speaker_off);
                if (spk) {
                    int sw = measure_cp11(spk, n->speaker_len);
                    int pw = sw + 14;
                    if (pw < 52) pw = 52;
                    if (pw > 152) pw = 152;
                    draw_panel(6, 90, pw, 14, C5_PAPER, C5_BLUE, 0);
                    draw_cp11_range(13, 91, pw - 10, 12, spk, 0, n->speaker_len, C5_BLUE, 1);
                }
            }

            draw_panel(6, 105, 228, 52, C5_PAPER, C5_BLUE, 1);
            if (n->text_len > 0) {
                const uint16_t *txt = story_str(story, n->text_off);
                if (txt) {
                    uint16_t p_start = ui->page_starts[ui->page_idx];
                    uint16_t p_end = (ui->page_idx + 1 < ui->page_count)
                        ? ui->page_starts[ui->page_idx + 1]
                        : n->text_len;
                    draw_cp11_range(12, 108, 216, 13, txt, p_start, p_end, C5_INK, 3);
                }
            }

            const char *hint = (ui->locale == MNADV_LOCALE_ZH)
                ? "A:进 B:隐 L:页 R:存 SEL:语 ST:菜单"
                : "A:次 B:隠 L:頁 X/R:保存 Y/SEL:言 ST:MENU";
            if (ui->locale != MNADV_LOCALE_ZH) {
                hint = "A:次 B:隠 L:頁 R:保存 SEL:言 ST:MENU";
            }
            draw_utf8(g_font8_hdr, g_font8_recs, g_font8_stride, 11, 147, hint, C5_MUTED);

            if (ui->page_count > 1) {
                char pbuf[8];
                int p = ui->page_idx + 1;
                int t = ui->page_count;
                int k = 0;
                pbuf[k++] = '[';
                if (p >= 10) pbuf[k++] = (char)('0' + p / 10);
                pbuf[k++] = (char)('0' + p % 10);
                pbuf[k++] = '/';
                if (t >= 10) pbuf[k++] = (char)('0' + t / 10);
                pbuf[k++] = (char)('0' + t % 10);
                pbuf[k++] = ']';
                pbuf[k] = 0;
                int pw = measure_utf8(g_font8_hdr, g_font8_recs, g_font8_stride, pbuf);
                draw_utf8(g_font8_hdr, g_font8_recs, g_font8_stride, 217 - pw, 147, pbuf, C5_BLUE);
            }
            if (n->choice_count == 0 || !on_last_page) {
                if (on_last_page) {
                    /* Crisp 7x4 downward triangle */
                    for (int r = 0; r < 4; r++) {
                        fill_rect(222 + r, 149 + r, 7 - r * 2, 1, C5_BLUE);
                    }
                } else {
                    /* Crisp 4x7 right-pointing next-page triangle */
                    for (int c = 0; c < 4; c++) {
                        fill_rect(223 + c, 148 + c, 1, 7 - c * 2, C5_BLUE);
                    }
                }
            }
        }

        if (ui->mode == SCREEN_PAUSE) {
            dim_screen_50();
            draw_panel(34, 10, 172, 140, C5_PAPER, C5_BLUE, 0);
            const char *hdr = "PAUSE MENU";
            int hw = measure_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, hdr);
            draw_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, 120 - hw / 2, 14, hdr, C5_BLUE);

            const char *opts_ja[6] = {
                "ゲームに戻る",
                "SRAM にセーブ",
                "SRAM からロード",
                "言語切替：日/中",
                "Steam 製品版 (QR)",
                "タイトルへ戻る"
            };
            const char *opts_zh[6] = {
                "继续游戏",
                "保存至 SRAM",
                "读取 SRAM 存档",
                "切换语言：日/中",
                "Steam 完整版 (QR)",
                "返回标题界面"
            };
            const char **opts = (ui->locale == MNADV_LOCALE_ZH) ? opts_zh : opts_ja;
            for (int i = 0; i < 6; i++) {
                int bx = 44;
                int by = 30 + i * 19;
                int bw = 152;
                int bh = 17;
                int sel = (ui->pause_cursor == i);
                draw_panel(bx, by, bw, bh, sel ? C5_BTN_SEL : C5_PAPER, sel ? C5_BLUE : C5_BORDER_LT, 0);
                int tw = measure_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, opts[i]);
                draw_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, bx + (bw - tw) / 2, by + 2, opts[i], C5_INK);
            }
        }
    } else if (ui->mode == SCREEN_STEAM_QR) {
        dim_screen_50();
        draw_panel(5, 5, 230, 150, C5_PAPER, C5_BLUE, 0);

        if (ui->locale == MNADV_LOCALE_ZH) {
            draw_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, 11, 10, "Steam 完整版指引", C5_BLUE);
            fill_rect(11, 24, 114, 1, C5_BLUE);
            draw_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, 11, 29, "免费体验版(1-2章)", C5_INK);
            draw_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, 11, 42, "至此结束。", C5_INK);
            draw_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, 11, 57, "第3章起完整剧情与", C5_INK);
            draw_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, 11, 70, "高清CG・6国语言・", C5_INK);
            draw_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, 11, 83, "成就尽在完整版!", C5_INK);
            draw_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, 11, 98, "扫码前往商店主页。", C5_INK);
            draw_utf8(g_font8_hdr, g_font8_recs, g_font8_stride, 11, 141, "A/B/START:返回  SELECT:语言", C5_MUTED);
        } else {
            draw_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, 11, 10, "Steam 製品版案内", C5_BLUE);
            fill_rect(11, 24, 114, 1, C5_BLUE);
            draw_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, 11, 29, "無料体験版(1-2章)は", C5_INK);
            draw_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, 11, 42, "ここまでです。", C5_INK);
            draw_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, 11, 57, "第3章以降の物語や", C5_INK);
            draw_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, 11, 70, "高画質CG・全6言語・", C5_INK);
            draw_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, 11, 83, "実績は製品版にて!", C5_INK);
            draw_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, 11, 98, "QR読取でストアへ。", C5_INK);
            draw_utf8(g_font8_hdr, g_font8_recs, g_font8_stride, 11, 141, "A/B/START:戻る  SELECT:言語", C5_MUTED);
        }

        /* Draw crisp 93x93 QR box (75x75 QR + 9px white quiet zone) on right */
        if (g_qr_blob) {
            const GbaQrHeader *qh = (const GbaQrHeader *)g_qr_blob;
            const uint8_t *qpx = g_qr_blob + sizeof(GbaQrHeader);
            int qx = 136;
            int qy = 14;
            stroke_rect(qx - 1, qy - 1, qh->w + 2, qh->h + 2, C5_BLUE);
            for (int r = 0; r < qh->h; r++) {
                uint16_t *row = g_backbuf + (qy + r) * GBA_W + qx;
                const uint8_t *srow = qpx + r * qh->w;
                for (int c = 0; c < qh->w; c++) {
                    row[c] = srow[c] ? C5_BLACK : C5_WHITE;
                }
            }
        }

        /* Displayed Steam URL banner underneath QR */
        draw_panel(10, 119, 220, 17, C5_BTN_SEL, C5_BLUE, 0);
        const char *url = "https://mc2.wawe.jp/";
        int uw = measure_utf8(g_font8_hdr, g_font8_recs, g_font8_stride, url);
        draw_utf8(g_font8_hdr, g_font8_recs, g_font8_stride, 120 - uw / 2, 122, url, C5_BLUE);
    }

    if (ui->toast_timer > 0 && ui->toast_msg) {
        int tw = measure_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, ui->toast_msg);
        int bw = tw + 16;
        int bx = 120 - bw / 2;
        draw_panel(bx, 6, bw, 16, C5_TOAST_BG, C5_GOLD, 0);
        draw_utf8(g_font11_hdr, g_font11_recs, g_font11_stride, bx + 8, 8, ui->toast_msg, C5_WHITE);
    }
}

IWRAM_CODE void render_present_vblank(void) {
    REG_DMA3CNT = 0;
    REG_DMA3SAD = (uint32_t)g_backbuf;
    REG_DMA3DAD = (uint32_t)GBA_VRAM;
    REG_DMA3CNT = DMA_ENABLE | DMA_32BIT | ((GBA_W * GBA_H) / 2u);
}
