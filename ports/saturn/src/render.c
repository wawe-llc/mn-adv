#include "render.h"
#include "cdio.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <yaul.h>

#define SCREEN_W 320
#define SCREEN_H 240
#define VRAM_STRIDE 512

#define CH_W 160
#define CH_H 216
#define CH_BUF_BYTES (512u + (uint32_t)(CH_W * CH_H)) /* 35072 bytes */

#define LOGO_W 240
#define LOGO_H 96
#define LOGO_BYTES ((uint32_t)(LOGO_W * LOGO_H * 2))

#define QR_W 112
#define QR_H 112
#define QR_BYTES ((uint32_t)(QR_W * QR_H * 2))

#define GLYPH_CELL 12
#define GLYPH_BYTES 36

#define SAT_COL(r, g, b) ((uint16_t)(0x8000u | ((((b) >> 3) & 31) << 10) | ((((g) >> 3) & 31) << 5) | (((r) >> 3) & 31)))

#define C_PAPER      SAT_COL(246, 238, 220)
#define C_BTN_SEL    SAT_COL(252, 234, 166)
#define C_BLUE       SAT_COL(40,  76,  125)
#define C_INK        SAT_COL(20,  38,  68)
#define C_MUTED      SAT_COL(76,  94,  118)
#define C_WHITE      SAT_COL(248, 248, 248)
#define C_GOLD       SAT_COL(204, 158, 60)
#define C_TOAST_BG   SAT_COL(18,  36,  68)
#define C_BORDER_OFF SAT_COL(120, 136, 168)

/* Fixed Low Work RAM layout (0x00200000..0x002FFFFF, 1 MiB total):
 * 0x00200000..0x00290FFF (580 KiB): story.c
 * 0x00291000..0x002B67FF (150 KiB): 320x240 RGB1555 backbuffer
 * 0x002B7000..0x002DC7FF (150 KiB): 320x240 RGB1555 bg buffer
 * 0x002DD000..0x002F8FFF (~108 KiB): 3x 35 KiB 8-bit CLUT actor buffers */
#define FB_ADDR      ((uint16_t *)0x00291000u)
#define BG_ADDR      ((uint16_t *)0x002B7000u)
#define CH0_ADDR     ((uint8_t  *)0x002DD000u)
#define CH1_ADDR     ((uint8_t  *)0x002E6000u)
#define CH2_ADDR     ((uint8_t  *)0x002EF000u)

#define VDP2_FB_BASE ((uint16_t *)VDP2_VRAM_ADDR(0, 0x00000))

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t version;
    uint32_t glyph_count;
    uint32_t cell_size;
} SatFontHeader;

typedef struct __attribute__((packed)) {
    uint8_t advance;
    int8_t bearing_x;
    int8_t bearing_y;
    uint8_t pad;
    uint8_t bitmap[GLYPH_BYTES];
} SatGlyph;

static uint8_t *const g_ch_bufs[MNADV_MAX_ACTORS] = { CH0_ADDR, CH1_ADDR, CH2_ADDR };
static uint16_t g_logo_buf[LOGO_W * LOGO_H];
static uint16_t g_qr_buf[QR_W * QR_H];
static int g_has_logo = 0;
static int g_has_qr = 0;

static SatFontHeader g_font_hdr;
static uint32_t *g_font_cps = NULL;
static SatGlyph *g_glyphs = NULL;
static uint8_t g_font_blob[140u * 1024u];

static int g_loaded_bg_id = -99;
static int g_loaded_char_ids[MNADV_MAX_ACTORS] = { -99, -99, -99 };
static int g_active_actor_count = 0;
static SatActor g_active_actors[MNADV_MAX_ACTORS];

static int load_font_bin(const char *name) {
    uint32_t sz = 0;
    if (sat_cd_read_all(name, g_font_blob, sizeof(g_font_blob), &sz) != 0 || sz < sizeof(SatFontHeader)) {
        return -1;
    }
    memcpy(&g_font_hdr, g_font_blob, sizeof(g_font_hdr));
    if (memcmp(g_font_hdr.magic, "MC2F", 4) != 0 || g_font_hdr.version != 1) {
        return -1;
    }
    uint32_t cp_bytes = g_font_hdr.glyph_count * (uint32_t)sizeof(uint32_t);
    uint32_t gl_bytes = g_font_hdr.glyph_count * (uint32_t)sizeof(SatGlyph);
    if (sizeof(SatFontHeader) + cp_bytes + gl_bytes > sz) {
        return -1;
    }
    g_font_cps = (uint32_t *)(g_font_blob + sizeof(SatFontHeader));
    g_glyphs = (SatGlyph *)(g_font_blob + sizeof(SatFontHeader) + cp_bytes);
    return 0;
}

static int find_glyph_idx(uint32_t cp) {
    if (!g_font_cps || g_font_hdr.glyph_count == 0) return -1;
    int lo = 0;
    int hi = (int)g_font_hdr.glyph_count - 1;
    while (lo <= hi) {
        int mid = (lo + hi) >> 1;
        uint32_t v = g_font_cps[mid];
        if (v == cp) return mid;
        if (v < cp) lo = mid + 1;
        else hi = mid - 1;
    }
    return -1;
}

static uint32_t utf8_next(const char **p) {
    const uint8_t *s = (const uint8_t *)(*p);
    uint8_t c0 = *s++;
    if (c0 == 0) return 0;
    uint32_t cp = c0;
    if ((c0 & 0xE0u) == 0xC0u && (s[0] & 0xC0u) == 0x80u) {
        cp = ((uint32_t)(c0 & 0x1Fu) << 6) | (uint32_t)(s[0] & 0x3Fu);
        s += 1;
    } else if ((c0 & 0xF0u) == 0xE0u && (s[0] & 0xC0u) == 0x80u && (s[1] & 0xC0u) == 0x80u) {
        cp = ((uint32_t)(c0 & 0x0Fu) << 12) | ((uint32_t)(s[0] & 0x3Fu) << 6) | (uint32_t)(s[1] & 0x3Fu);
        s += 2;
    } else if ((c0 & 0xF8u) == 0xF0u && (s[0] & 0xC0u) == 0x80u && (s[1] & 0xC0u) == 0x80u && (s[2] & 0xC0u) == 0x80u) {
        cp = ((uint32_t)(c0 & 0x07u) << 18) | ((uint32_t)(s[0] & 0x3Fu) << 12) |
             ((uint32_t)(s[1] & 0x3Fu) << 6) | (uint32_t)(s[2] & 0x3Fu);
        s += 3;
    }
    *p = (const char *)s;
    return cp;
}

static inline uint16_t blend_rgb1555(uint16_t dst, uint16_t src, int alpha_4) {
    if (alpha_4 <= 0) return dst;
    if (alpha_4 >= 16) return src;
    int inv = 16 - alpha_4;
    int dr = dst & 31, dg = (dst >> 5) & 31, db = (dst >> 10) & 31;
    int sr = src & 31, sg = (src >> 5) & 31, sb = (src >> 10) & 31;
    int r = (dr * inv + sr * alpha_4) >> 4;
    int g = (dg * inv + sg * alpha_4) >> 4;
    int b = (db * inv + sb * alpha_4) >> 4;
    return (uint16_t)(0x8000u | (b << 10) | (g << 5) | r);
}

static void fb_fill_rect(int x, int y, int w, int h, uint16_t color, int alpha_4) {
    int x0 = x < 0 ? 0 : x;
    int y0 = y < 0 ? 0 : y;
    int x1 = x + w > SCREEN_W ? SCREEN_W : x + w;
    int y1 = y + h > SCREEN_H ? SCREEN_H : y + h;
    for (int py = y0; py < y1; py++) {
        uint16_t *row = FB_ADDR + py * SCREEN_W;
        if (alpha_4 >= 16) {
            for (int px = x0; px < x1; px++) row[px] = color;
        } else {
            for (int px = x0; px < x1; px++) row[px] = blend_rgb1555(row[px], color, alpha_4);
        }
    }
}

static void fb_draw_panel(int x, int y, int w, int h, uint16_t fill, uint16_t border, int fill_alpha) {
    fb_fill_rect(x, y, w, h, fill, fill_alpha);
    fb_fill_rect(x, y, w, 1, border, 16);
    fb_fill_rect(x, y + h - 1, w, 1, border, 16);
    fb_fill_rect(x, y, 1, h, border, 16);
    fb_fill_rect(x + w - 1, y, 1, h, border, 16);
}

static int draw_glyph_idx(int x, int y, int gidx, uint16_t color) {
    if (!g_glyphs || gidx < 0 || (uint32_t)gidx >= g_font_hdr.glyph_count) return 6;
    const SatGlyph *g = &g_glyphs[gidx];
    for (int gy = 0; gy < GLYPH_CELL; gy++) {
        int dy = y + gy;
        if (dy < 0 || dy >= SCREEN_H) continue;
        for (int gx = 0; gx < GLYPH_CELL; gx++) {
            int dx = x + gx;
            if (dx < 0 || dx >= SCREEN_W) continue;
            int bit_idx = gy * GLYPH_CELL + gx;
            uint8_t byte = g->bitmap[bit_idx >> 2];
            int lv = (byte >> (6 - ((bit_idx & 3) << 1))) & 3;
            if (lv == 0) continue;
            int a4 = (lv == 3) ? 16 : (lv == 2 ? 11 : 6);
            FB_ADDR[dy * SCREEN_W + dx] = blend_rgb1555(FB_ADDR[dy * SCREEN_W + dx], color, a4);
        }
    }
    return g->advance > 0 ? g->advance : 6;
}

static int measure_utf8(const char *s) {
    int w = 0;
    while (*s) {
        uint32_t cp = utf8_next(&s);
        if (cp == 0) break;
        int idx = find_glyph_idx(cp);
        w += (idx >= 0 && g_glyphs[idx].advance > 0) ? g_glyphs[idx].advance : 6;
    }
    return w;
}

static void draw_utf8(int x, int y, const char *s, uint16_t color) {
    int cx = x;
    while (*s) {
        uint32_t cp = utf8_next(&s);
        if (cp == 0) break;
        int idx = find_glyph_idx(cp);
        cx += (idx >= 0) ? draw_glyph_idx(cx, y, idx, color) : 6;
    }
}

static uint32_t layout_glyph_page(int x, int y, int max_w, int line_h,
                                  const uint16_t *str, uint32_t len,
                                  uint16_t color, int max_lines, uint32_t target_page, int draw) {
    uint32_t page = 0;
    int line = 0;
    int cx = x;
    for (uint32_t i = 0; i < len; i++) {
        uint16_t gi = str[i];
        if (gi == 0xFFFFu) { /* newline marker */
            cx = x;
            line++;
            if (line >= max_lines) { line = 0; page++; }
            continue;
        }
        int adv = (gi < g_font_hdr.glyph_count && g_glyphs[gi].advance > 0) ? g_glyphs[gi].advance : 6;
        if (cx + adv > x + max_w) {
            cx = x;
            line++;
            if (line >= max_lines) { line = 0; page++; }
        }
        if (draw && page == target_page) {
            draw_glyph_idx(cx, y + line * line_h, (int)gi, color);
        }
        cx += adv;
    }
    return page + 1u;
}

int render_init(void) {
    const vdp2_scrn_bitmap_format_t format = {
        .scroll_screen = VDP2_SCRN_NBG0,
        .ccc           = VDP2_SCRN_CCC_RGB_32768,
        .bitmap_size   = VDP2_SCRN_BITMAP_SIZE_512X256,
        .palette_base  = 0x00000000,
        .bitmap_base   = VDP2_VRAM_ADDR(0, 0x00000)
    };
    vdp2_scrn_bitmap_format_set(&format);
    vdp2_scrn_priority_set(VDP2_SCRN_NBG0, 7);
    vdp2_scrn_display_set(VDP2_SCRN_DISP_NBG0);

    const vdp2_vram_cycp_t vram_cycp = {
        .pt[0].t0 = VDP2_VRAM_CYCP_CHPNDR_NBG0,
        .pt[0].t1 = VDP2_VRAM_CYCP_CHPNDR_NBG0,
        .pt[0].t2 = VDP2_VRAM_CYCP_CHPNDR_NBG0,
        .pt[0].t3 = VDP2_VRAM_CYCP_CHPNDR_NBG0,
        .pt[0].t4 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[0].t5 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[0].t6 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[0].t7 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[1].t0 = VDP2_VRAM_CYCP_CHPNDR_NBG0,
        .pt[1].t1 = VDP2_VRAM_CYCP_CHPNDR_NBG0,
        .pt[1].t2 = VDP2_VRAM_CYCP_CHPNDR_NBG0,
        .pt[1].t3 = VDP2_VRAM_CYCP_CHPNDR_NBG0,
        .pt[1].t4 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[1].t5 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[1].t6 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[1].t7 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[2].t0 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[2].t1 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[2].t2 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[2].t3 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[2].t4 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[2].t5 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[2].t6 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[2].t7 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[3].t0 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[3].t1 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[3].t2 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[3].t3 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[3].t4 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[3].t5 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[3].t6 = VDP2_VRAM_CYCP_NO_ACCESS,
        .pt[3].t7 = VDP2_VRAM_CYCP_NO_ACCESS
    };
    vdp2_vram_cycp_set(&vram_cycp);
    vdp2_scrn_back_color_set(VDP2_VRAM_ADDR(3, 0x01FFFE), RGB1555(1, 2, 3, 6));
    vdp2_tvmd_display_res_set(VDP2_TVMD_INTERLACE_NONE, VDP2_TVMD_HORZ_NORMAL_A, VDP2_TVMD_VERT_240);
    vdp2_tvmd_display_set();

    if (load_font_bin("FONT.BIN") != 0) {
        return -1;
    }
    uint32_t sz = 0;
    if (sat_cd_read_all("TITLELG.RAW", g_logo_buf, LOGO_BYTES, &sz) == 0 && sz == LOGO_BYTES) {
        g_has_logo = 1;
    }
    if (sat_cd_read_all("STEAMQR.RAW", g_qr_buf, QR_BYTES, &sz) == 0 && sz == QR_BYTES) {
        g_has_qr = 1;
    }
    memset(BG_ADDR, 0, SCREEN_W * SCREEN_H * 2u);
    return 0;
}

void render_load_title(void) {
    uint32_t sz = 0;
    sat_cd_read_all("TITLEBG.RAW", BG_ADDR, SCREEN_W * SCREEN_H * 2u, &sz);
    g_loaded_bg_id = -10;
    g_active_actor_count = 0;
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) g_loaded_char_ids[i] = -99;
}

void render_sync_scene(const SatStory *story, const SatUiState *ui) {
    const SatStoryNode *n = story_node(story, ui->node_id);
    if (!n) return;
    if (n->bg_id != g_loaded_bg_id) {
        char name[16];
        uint32_t sz = 0;
        if (n->bg_id >= 0) {
            snprintf(name, sizeof(name), "BG%03d.RAW", (int)n->bg_id);
            if (sat_cd_read_all(name, BG_ADDR, SCREEN_W * SCREEN_H * 2u, &sz) == 0) {
                g_loaded_bg_id = n->bg_id;
            }
        } else {
            memset(BG_ADDR, 0, SCREEN_W * SCREEN_H * 2u);
            g_loaded_bg_id = n->bg_id;
        }
    }
    int count = n->actor_count > MNADV_MAX_ACTORS ? MNADV_MAX_ACTORS : n->actor_count;
    g_active_actor_count = count;
    for (int i = 0; i < count; i++) {
        g_active_actors[i] = n->actors[i];
        int cid = n->actors[i].char_id;
        if (cid >= 0 && cid != g_loaded_char_ids[i]) {
            char name[16];
            uint32_t sz = 0;
            snprintf(name, sizeof(name), "CH%03d.SAT", cid);
            if (sat_cd_read_all(name, g_ch_bufs[i], CH_BUF_BYTES, &sz) == 0) {
                g_loaded_char_ids[i] = cid;
            }
        }
    }
}

uint32_t render_count_text_pages(const SatStory *story, uint32_t node_id) {
    const SatStoryNode *n = story_node(story, node_id);
    if (!n || n->text_len == 0) return 1u;
    const uint16_t *txt = story_str(story, n->text_off);
    if (!txt) return 1u;
    return layout_glyph_page(14, 180, 292, 13, txt, n->text_len, C_INK, 3, 0, 0);
}

static void draw_actor_slot(int slot) {
    const SatActor *a = &g_active_actors[slot];
    if (a->char_id < 0 || g_loaded_char_ids[slot] != a->char_id) return;
    const uint16_t *pal = (const uint16_t *)g_ch_bufs[slot];
    const uint8_t *px = g_ch_bufs[slot] + 512;
    int flip = (a->flags & SAT_ACTOR_FLAG_FLIP) != 0;
    int dim = (a->flags & SAT_ACTOR_FLAG_DIMMED) != 0;
    int x0 = (int)a->center_x_px - CH_W / 2;
    int y0 = (int)a->bottom_y_px - CH_H;

    for (int sy = 0; sy < CH_H; sy++) {
        int dy = y0 + sy;
        if (dy < 0 || dy >= SCREEN_H) continue;
        uint16_t *dst = FB_ADDR + dy * SCREEN_W;
        const uint8_t *src = px + sy * CH_W;
        for (int sx = 0; sx < CH_W; sx++) {
            int dx = x0 + (flip ? (CH_W - 1 - sx) : sx);
            if (dx < 0 || dx >= SCREEN_W) continue;
            uint8_t idx = src[sx];
            if (idx == 0) continue;
            uint16_t col = pal[idx];
            if (dim) {
                col = blend_rgb1555(col, 0x8000u, 6);
            }
            dst[dx] = col;
        }
    }
}

void render_frame(const SatStory *story, SatUiState *ui) {
    memcpy(FB_ADDR, BG_ADDR, SCREEN_W * SCREEN_H * 2u);

    if (ui->mode == SCREEN_TITLE) {
        if (g_has_logo) {
            int lx = (SCREEN_W - LOGO_W) / 2;
            int ly = 16;
            for (int y = 0; y < LOGO_H; y++) {
                uint16_t *dst = FB_ADDR + (ly + y) * SCREEN_W + lx;
                const uint16_t *src = g_logo_buf + y * LOGO_W;
                for (int x = 0; x < LOGO_W; x++) {
                    if (src[x] & 0x8000u) dst[x] = src[x];
                }
            }
        }
        const char *ja[4] = { "はじめから", "つづきから", "言語：日本語", "製品版 (QR)" };
        const char *zh[4] = { "开始游戏", "继续游戏", "语言：简体中文", "完整版 (QR)" };
        const char **items = (ui->locale == MNADV_LOCALE_ZH) ? zh : ja;
        for (int i = 0; i < 4; i++) {
            int bx = 84, by = 122 + i * 24, bw = 152, bh = 20;
            int sel = (ui->title_cursor == i);
            fb_draw_panel(bx, by, bw, bh, sel ? C_BTN_SEL : C_PAPER, sel ? C_BLUE : C_BORDER_OFF, 14);
            int tw = measure_utf8(items[i]);
            draw_utf8(bx + (bw - tw) / 2, by + 4, items[i], C_INK);
        }
    } else {
        for (int i = 0; i < g_active_actor_count; i++) draw_actor_slot(i);
        const SatStoryNode *n = story_node(story, ui->node_id);
        if (ui->mode == SCREEN_GAMEPLAY && n && !ui->hide_ui) {
            if (n->choice_count > 0) {
                int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                for (int i = 0; i < cnt; i++) {
                    int bx = 36, by = 40 + i * 26, bw = 248, bh = 22;
                    int sel = (ui->choice_cursor == i);
                    fb_draw_panel(bx, by, bw, bh, sel ? C_BTN_SEL : C_PAPER, sel ? C_BLUE : C_BORDER_OFF, 14);
                    const uint16_t *cs = story_str(story, n->choice_off[i]);
                    if (cs) layout_glyph_page(bx + 8, by + 5, bw - 16, 12, cs, n->choice_len[i], C_INK, 1, 0, 1);
                }
            }
            if (n->speaker_len > 0) {
                const uint16_t *sp = story_str(story, n->speaker_off);
                if (sp) {
                    fb_draw_panel(10, 154, 118, 18, C_PAPER, C_BLUE, 15);
                    layout_glyph_page(16, 157, 106, 12, sp, n->speaker_len, C_BLUE, 1, 0, 1);
                }
            }
            fb_draw_panel(10, 174, 300, 60, C_PAPER, C_BLUE, 13);
            if (n->text_len > 0) {
                const uint16_t *tx = story_str(story, n->text_off);
                if (tx) {
                    ui->text_pages_total = layout_glyph_page(18, 180, 284, 13, tx, n->text_len, C_INK, 3, ui->text_page, 1);
                }
            } else {
                ui->text_pages_total = 1u;
            }
            const char *hint = (ui->locale == MNADV_LOCALE_ZH)
                ? "A/C:推进  B:隐藏  X:存档  Y:语言  START:菜单"
                : "A/C:決定  B:非表示  X:保存  Y:言語  START:メニュー";
            draw_utf8(18, 221, hint, C_MUTED);
        } else if (ui->mode == SCREEN_PAUSE) {
            fb_fill_rect(0, 0, SCREEN_W, SCREEN_H, 0x8000u, 9);
            fb_draw_panel(72, 34, 176, 172, C_PAPER, C_BLUE, 15);
            const char *ja[6] = { "ゲームに戻る", "セーブ", "ロード", "言語切替", "製品版 (QR)", "タイトルへ" };
            const char *zh[6] = { "继续游戏", "存档", "读档", "切换语言", "完整版 (QR)", "返回标题" };
            const char **opts = (ui->locale == MNADV_LOCALE_ZH) ? zh : ja;
            for (int i = 0; i < 6; i++) {
                int by = 48 + i * 24;
                int sel = (ui->pause_cursor == i);
                fb_draw_panel(86, by, 148, 20, sel ? C_BTN_SEL : C_PAPER, sel ? C_BLUE : C_BORDER_OFF, 15);
                int tw = measure_utf8(opts[i]);
                draw_utf8(160 - tw / 2, by + 4, opts[i], C_INK);
            }
        } else if (ui->mode == SCREEN_STEAM_QR) {
            fb_fill_rect(0, 0, SCREEN_W, SCREEN_H, 0x8000u, 10);
            fb_draw_panel(20, 22, 280, 196, C_PAPER, C_BLUE, 15);
            if (ui->locale == MNADV_LOCALE_ZH) {
                draw_utf8(32, 34, "完整版指引", C_BLUE);
                draw_utf8(32, 58, "免费体验版（第1–2章）", C_INK);
                draw_utf8(32, 76, "至此结束。", C_INK);
                draw_utf8(32, 104, "请扫码访问官方网站：", C_INK);
                draw_utf8(32, 178, "https://mc2.wawe.jp/", C_BLUE);
            } else {
                draw_utf8(32, 34, "製品版のご案内", C_BLUE);
                draw_utf8(32, 58, "無料体験版（第1・2章）", C_INK);
                draw_utf8(32, 76, "はここまでです。", C_INK);
                draw_utf8(32, 104, "QRコードで公式サイトへ：", C_INK);
                draw_utf8(32, 178, "https://mc2.wawe.jp/", C_BLUE);
            }
            if (g_has_qr) {
                int qx = 176, qy = 48;
                for (int y = 0; y < QR_H; y++) {
                    memcpy(FB_ADDR + (qy + y) * SCREEN_W + qx, g_qr_buf + y * QR_W, QR_W * 2u);
                }
            }
        }
    }

    if (ui->toast_msg && ui->toast_timer > 0) {
        int tw = measure_utf8(ui->toast_msg) + 16;
        int tx = (SCREEN_W - tw) / 2;
        fb_draw_panel(tx, 10, tw, 18, C_TOAST_BG, C_GOLD, 15);
        draw_utf8(tx + 8, 13, ui->toast_msg, C_WHITE);
    }

    /* Blit 320x240 backbuffer to VDP2 NBG0 bitmap (stride 512) */
    for (int y = 0; y < SCREEN_H; y++) {
        memcpy(VDP2_FB_BASE + y * VRAM_STRIDE, FB_ADDR + y * SCREEN_W, SCREEN_W * 2u);
    }
    vdp2_sync();
    vdp2_sync_wait();
}
