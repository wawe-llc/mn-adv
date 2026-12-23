#include "render.h"

#include <3ds.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define TOP_W 400
#define TOP_H 240
#define BOT_W 320
#define BOT_H 240

#define CH_W 180
#define CH_H 228
#define LOGO_W 260
#define LOGO_H 104
#define QR_W 120
#define QR_H 120

#define GLYPH_CELL 14
#define GLYPH_BYTES 49 /* 14*14 = 196 pixels, 2bpp -> 49 bytes */

typedef struct { uint8_t r, g, b; } Rgb;

static const Rgb C_PAPER      = { 246, 238, 220 };
static const Rgb C_BTN_SEL    = { 252, 234, 166 };
static const Rgb C_BLUE       = { 40,  76,  125 };
static const Rgb C_INK        = { 20,  38,  68  };
static const Rgb C_MUTED      = { 76,  94,  118 };
static const Rgb C_WHITE      = { 248, 248, 248 };
static const Rgb C_GOLD       = { 204, 158, 60  };
static const Rgb C_TOAST_BG   = { 18,  36,  68  };
static const Rgb C_BORDER_OFF = { 120, 136, 168 };
static const Rgb C_BG_BOT     = { 232, 224, 206 };

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t version;
    uint32_t glyph_count;
    uint32_t cell_size;
} Ds3FontHeader;

typedef struct __attribute__((packed)) {
    uint8_t advance;
    int8_t bearing_x;
    int8_t bearing_y;
    uint8_t pad;
    uint8_t bitmap[GLYPH_BYTES];
} Ds3Glyph;

static uint16_t g_bg_buf[TOP_W * TOP_H];
static uint32_t g_logo_buf[LOGO_W * LOGO_H];
static uint32_t g_ch_buf[MNADV_MAX_ACTORS][CH_W * CH_H];
static uint16_t g_qr_buf[QR_W * QR_H];
static int g_has_logo = 0;
static int g_has_qr = 0;

static Ds3FontHeader g_font_hdr;
static uint32_t *g_font_cps = NULL;
static Ds3Glyph *g_glyphs = NULL;

static int g_loaded_bg_id = -99;
static int g_loaded_char_ids[MNADV_MAX_ACTORS] = { -99, -99, -99 };
static int g_active_actor_count = 0;
static Ds3Actor g_active_actors[MNADV_MAX_ACTORS];

static inline void put_px(uint8_t *fb, int w, int h, int x, int y, Rgb c) {
    (void)w;
    int off = (x * h + (h - 1 - y)) * 3;
    fb[off + 0] = c.b;
    fb[off + 1] = c.g;
    fb[off + 2] = c.r;
}

static inline void blend_px(uint8_t *fb, int h, int x, int y, Rgb c, uint8_t a) {
    int off = (x * h + (h - 1 - y)) * 3;
    uint32_t inv = 255u - a;
    fb[off + 0] = (uint8_t)((fb[off + 0] * inv + c.b * a) >> 8);
    fb[off + 1] = (uint8_t)((fb[off + 1] * inv + c.g * a) >> 8);
    fb[off + 2] = (uint8_t)((fb[off + 2] * inv + c.r * a) >> 8);
}

static void fill_rect(uint8_t *fb, int w, int h, int x, int y, int rw, int rh, Rgb c, uint8_t a) {
    int x0 = x < 0 ? 0 : x;
    int y0 = y < 0 ? 0 : y;
    int x1 = x + rw > w ? w : x + rw;
    int y1 = y + rh > h ? h : y + rh;
    for (int py = y0; py < y1; py++) {
        for (int px = x0; px < x1; px++) {
            if (a == 255) put_px(fb, w, h, px, py, c);
            else blend_px(fb, h, px, py, c, a);
        }
    }
}

static void draw_panel(uint8_t *fb, int w, int h, int x, int y, int rw, int rh, Rgb fill, Rgb border, uint8_t a) {
    fill_rect(fb, w, h, x, y, rw, rh, fill, a);
    fill_rect(fb, w, h, x, y, rw, 2, border, 255);
    fill_rect(fb, w, h, x, y + rh - 2, rw, 2, border, 255);
    fill_rect(fb, w, h, x, y, 2, rh, border, 255);
    fill_rect(fb, w, h, x + rw - 2, y, 2, rh, border, 255);
}

static int read_exact(const char *path, void *dst, size_t bytes) {
    FILE *fp = fopen(path, "rb");
    if (!fp) return -1;
    size_t got = fread(dst, 1, bytes, fp);
    fclose(fp);
    return (got == bytes) ? 0 : -1;
}

static int load_font_bin(const char *path) {
    FILE *fp = fopen(path, "rb");
    if (!fp) return -1;
    if (fread(&g_font_hdr, 1, sizeof(g_font_hdr), fp) != sizeof(g_font_hdr) ||
        memcmp(g_font_hdr.magic, "MC2F", 4) != 0 || g_font_hdr.version != 1) {
        fclose(fp);
        return -1;
    }
    size_t cp_sz = (size_t)g_font_hdr.glyph_count * sizeof(uint32_t);
    size_t gl_sz = (size_t)g_font_hdr.glyph_count * sizeof(Ds3Glyph);
    g_font_cps = (uint32_t *)malloc(cp_sz);
    g_glyphs = (Ds3Glyph *)malloc(gl_sz);
    if (!g_font_cps || !g_glyphs ||
        fread(g_font_cps, 1, cp_sz, fp) != cp_sz ||
        fread(g_glyphs, 1, gl_sz, fp) != gl_sz) {
        fclose(fp);
        return -1;
    }
    fclose(fp);
    return 0;
}

static int find_glyph(uint32_t cp) {
    int lo = 0, hi = (int)g_font_hdr.glyph_count - 1;
    while (lo <= hi) {
        int mid = (lo + hi) >> 1;
        uint32_t v = g_font_cps[mid];
        if (v == cp) return mid;
        if (v < cp) lo = mid + 1;
        else hi = mid - 1;
    }
    return -1;
}

static int draw_glyph(uint8_t *fb, int w, int h, int x, int y, int idx, Rgb c) {
    if (!g_glyphs || idx < 0 || (uint32_t)idx >= g_font_hdr.glyph_count) return 7;
    const Ds3Glyph *g = &g_glyphs[idx];
    for (int gy = 0; gy < GLYPH_CELL; gy++) {
        int dy = y + gy;
        if (dy < 0 || dy >= h) continue;
        for (int gx = 0; gx < GLYPH_CELL; gx++) {
            int dx = x + gx;
            if (dx < 0 || dx >= w) continue;
            int bi = gy * GLYPH_CELL + gx;
            uint8_t byte = g->bitmap[bi >> 2];
            int lv = (byte >> (6 - ((bi & 3) << 1))) & 3;
            if (lv == 0) continue;
            uint8_t a = (lv == 3) ? 255 : (lv == 2 ? 180 : 96);
            blend_px(fb, h, dx, dy, c, a);
        }
    }
    return g->advance > 0 ? g->advance : 7;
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

static int measure_utf8(const char *s) {
    int w = 0;
    while (*s) {
        uint32_t cp = utf8_next(&s);
        if (!cp) break;
        int idx = find_glyph(cp);
        w += (idx >= 0 && g_glyphs[idx].advance > 0) ? g_glyphs[idx].advance : 7;
    }
    return w;
}

static void draw_utf8(uint8_t *fb, int w, int h, int x, int y, const char *s, Rgb c) {
    int cx = x;
    while (*s) {
        uint32_t cp = utf8_next(&s);
        if (!cp) break;
        int idx = find_glyph(cp);
        cx += (idx >= 0) ? draw_glyph(fb, w, h, cx, y, idx, c) : 7;
    }
}

static uint32_t layout_cp_page(uint8_t *fb, int w, int h, int x, int y, int max_w, int line_h,
                               const uint32_t *cps, uint32_t len, Rgb c,
                               int max_lines, uint32_t target_page, int draw) {
    uint32_t page = 0;
    int line = 0, cx = x;
    for (uint32_t i = 0; i < len; i++) {
        uint32_t cp = cps[i];
        if (cp == '\n') {
            cx = x;
            if (++line >= max_lines) { line = 0; page++; }
            continue;
        }
        int idx = find_glyph(cp);
        int adv = (idx >= 0 && g_glyphs[idx].advance > 0) ? g_glyphs[idx].advance : 7;
        if (cx + adv > x + max_w) {
            cx = x;
            if (++line >= max_lines) { line = 0; page++; }
        }
        if (draw && page == target_page && idx >= 0) {
            draw_glyph(fb, w, h, cx, y + line * line_h, idx, c);
        }
        cx += adv;
    }
    return page + 1u;
}

int render_init(void) {
    if (load_font_bin("romfs:/DATA/FONT.BIN") != 0) return -1;
    if (read_exact("romfs:/DATA/TITLELG.RAW", g_logo_buf, sizeof(g_logo_buf)) == 0) g_has_logo = 1;
    if (read_exact("romfs:/DATA/STEAMQR.RAW", g_qr_buf, sizeof(g_qr_buf)) == 0) g_has_qr = 1;
    memset(g_bg_buf, 0, sizeof(g_bg_buf));
    return 0;
}

void render_shutdown(void) {
    free(g_font_cps); g_font_cps = NULL;
    free(g_glyphs); g_glyphs = NULL;
}

void render_load_title(void) {
    read_exact("romfs:/DATA/TITLEBG.RAW", g_bg_buf, sizeof(g_bg_buf));
    g_loaded_bg_id = -10;
    g_active_actor_count = 0;
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) g_loaded_char_ids[i] = -99;
}

void render_sync_scene(const Ds3Story *story, const Ds3UiState *ui) {
    const Ds3StoryNode *n = story_node(story, ui->node_id);
    if (!n) return;
    if (n->bg_id != g_loaded_bg_id) {
        if (n->bg_id >= 0) {
            char path[64];
            snprintf(path, sizeof(path), "romfs:/DATA/BG/BG%03d.RAW", (int)n->bg_id);
            if (read_exact(path, g_bg_buf, sizeof(g_bg_buf)) == 0) g_loaded_bg_id = n->bg_id;
        } else {
            memset(g_bg_buf, 0, sizeof(g_bg_buf));
            g_loaded_bg_id = n->bg_id;
        }
    }
    int cnt = n->actor_count > MNADV_MAX_ACTORS ? MNADV_MAX_ACTORS : n->actor_count;
    g_active_actor_count = cnt;
    for (int i = 0; i < cnt; i++) {
        g_active_actors[i] = n->actors[i];
        int cid = n->actors[i].char_id;
        if (cid >= 0 && cid != g_loaded_char_ids[i]) {
            char path[64];
            snprintf(path, sizeof(path), "romfs:/DATA/CH/CH%03d.RAW", cid);
            if (read_exact(path, g_ch_buf[i], sizeof(g_ch_buf[i])) == 0) g_loaded_char_ids[i] = cid;
        }
    }
}

uint32_t render_count_text_pages(const Ds3Story *story, uint32_t node_id) {
    const Ds3StoryNode *n = story_node(story, node_id);
    if (!n || n->text_len == 0) return 1u;
    const uint32_t *txt = story_str(story, n->text_off);
    if (!txt) return 1u;
    return layout_cp_page(NULL, BOT_W, BOT_H, 20, 44, 280, 18, txt, n->text_len, C_INK, 7, 0, 0);
}

static void draw_top_bg(uint8_t *top) {
    for (int y = 0; y < TOP_H; y++) {
        for (int x = 0; x < TOP_W; x++) {
            uint16_t p = g_bg_buf[y * TOP_W + x];
            Rgb c = {
                (uint8_t)(((p >> 11) & 31) * 255 / 31),
                (uint8_t)(((p >> 5) & 63) * 255 / 63),
                (uint8_t)((p & 31) * 255 / 31),
            };
            put_px(top, TOP_W, TOP_H, x, y, c);
        }
    }
}

static void draw_rgba_sprite(uint8_t *fb, int w, int h, const uint32_t *src, int sw, int sh,
                             int x0, int y0, int flip, int dim) {
    for (int sy = 0; sy < sh; sy++) {
        int dy = y0 + sy;
        if (dy < 0 || dy >= h) continue;
        for (int sx = 0; sx < sw; sx++) {
            int dx = x0 + (flip ? (sw - 1 - sx) : sx);
            if (dx < 0 || dx >= w) continue;
            uint32_t px = src[sy * sw + sx];
            uint8_t a = (uint8_t)(px >> 24);
            if (a < 8) continue;
            Rgb c = { (uint8_t)(px & 0xFF), (uint8_t)((px >> 8) & 0xFF), (uint8_t)((px >> 16) & 0xFF) };
            if (dim) { c.r = (uint8_t)(c.r * 3 / 5); c.g = (uint8_t)(c.g * 3 / 5); c.b = (uint8_t)(c.b * 3 / 5); }
            blend_px(fb, h, dx, dy, c, a);
        }
    }
}

void render_frame(const Ds3Story *story, Ds3UiState *ui) {
    u16 tw_fb, th_fb, bw_fb, bh_fb;
    uint8_t *top = gfxGetFramebuffer(GFX_TOP, GFX_LEFT, &tw_fb, &th_fb);
    uint8_t *bot = gfxGetFramebuffer(GFX_BOTTOM, GFX_LEFT, &bw_fb, &bh_fb);
    (void)tw_fb; (void)th_fb; (void)bw_fb; (void)bh_fb;

    draw_top_bg(top);
    fill_rect(bot, BOT_W, BOT_H, 0, 0, BOT_W, BOT_H, C_BG_BOT, 255);

    if (ui->mode == SCREEN_TITLE) {
        if (g_has_logo) {
            draw_rgba_sprite(top, TOP_W, TOP_H, g_logo_buf, LOGO_W, LOGO_H,
                             (TOP_W - LOGO_W) / 2, 42, 0, 0);
        }
        draw_panel(bot, BOT_W, BOT_H, 16, 16, 288, 208, C_PAPER, C_BLUE, 255);
        const char *hdr = "mn-adv Demo (Ch.1-2)";
        draw_utf8(bot, BOT_W, BOT_H, 160 - measure_utf8(hdr) / 2, 28, hdr, C_BLUE);

        const char *ja[4] = { "はじめから", "つづきから", "言語：日本語", "製品版 (QR)" };
        const char *zh[4] = { "开始游戏", "继续游戏", "语言：简体中文", "完整版 (QR)" };
        const char **items = (ui->locale == MNADV_LOCALE_ZH) ? zh : ja;
        for (int i = 0; i < 4; i++) {
            int bx = 56, by = 60 + i * 38, bw = 208, bh = 30;
            int sel = (ui->title_cursor == i);
            draw_panel(bot, BOT_W, BOT_H, bx, by, bw, bh, sel ? C_BTN_SEL : C_PAPER, sel ? C_BLUE : C_BORDER_OFF, 255);
            draw_utf8(bot, BOT_W, BOT_H, bx + (bw - measure_utf8(items[i])) / 2, by + 8, items[i], C_INK);
        }
    } else {
        for (int i = 0; i < g_active_actor_count; i++) {
            const Ds3Actor *a = &g_active_actors[i];
            if (a->char_id < 0 || g_loaded_char_ids[i] != a->char_id) continue;
            draw_rgba_sprite(top, TOP_W, TOP_H, g_ch_buf[i], CH_W, CH_H,
                             (int)a->center_x_px - CH_W / 2,
                             (int)a->bottom_y_px - CH_H,
                             (a->flags & DS3_ACTOR_FLAG_FLIP) != 0,
                             (a->flags & DS3_ACTOR_FLAG_DIMMED) != 0);
        }
        const Ds3StoryNode *n = story_node(story, ui->node_id);
        if (ui->mode == SCREEN_GAMEPLAY && n) {
            if (n->speaker_len > 0) {
                const uint32_t *sp = story_str(story, n->speaker_off);
                draw_panel(bot, BOT_W, BOT_H, 10, 8, 160, 24, C_PAPER, C_BLUE, 255);
                if (sp) layout_cp_page(bot, BOT_W, BOT_H, 18, 13, 144, 16, sp, n->speaker_len, C_BLUE, 1, 0, 1);
            }
            draw_panel(bot, BOT_W, BOT_H, 10, 36, 300, 172, C_PAPER, C_BLUE, 255);
            if (n->choice_count > 0 && ui->text_page + 1u >= ui->text_pages_total) {
                int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                for (int i = 0; i < cnt; i++) {
                    int by = 48 + i * 36;
                    int sel = (ui->choice_cursor == i);
                    draw_panel(bot, BOT_W, BOT_H, 24, by, 272, 28, sel ? C_BTN_SEL : C_PAPER, sel ? C_BLUE : C_BORDER_OFF, 255);
                    const uint32_t *cs = story_str(story, n->choice_off[i]);
                    if (cs) layout_cp_page(bot, BOT_W, BOT_H, 34, by + 7, 252, 16, cs, n->choice_len[i], C_INK, 1, 0, 1);
                }
            } else if (n->text_len > 0) {
                const uint32_t *tx = story_str(story, n->text_off);
                if (tx) {
                    ui->text_pages_total = layout_cp_page(bot, BOT_W, BOT_H, 20, 46, 280, 19,
                                                          tx, n->text_len, C_INK, 7, ui->text_page, 1);
                }
            }
            const char *hint = (ui->locale == MNADV_LOCALE_ZH)
                ? "A/触摸:推进  X:存档  Y:语言  START:菜单"
                : "A/タッチ:決定  X:保存  Y:言語  START:メニュー";
            draw_utf8(bot, BOT_W, BOT_H, 14, 216, hint, C_MUTED);
        } else if (ui->mode == SCREEN_PAUSE) {
            draw_panel(bot, BOT_W, BOT_H, 36, 16, 248, 208, C_PAPER, C_BLUE, 255);
            const char *ja[6] = { "ゲームに戻る", "SD にセーブ", "SD からロード", "言語切替", "製品版 (QR)", "タイトルへ" };
            const char *zh[6] = { "继续游戏", "存档到 SD", "从 SD 读档", "切换语言", "完整版 (QR)", "返回标题" };
            const char **opts = (ui->locale == MNADV_LOCALE_ZH) ? zh : ja;
            for (int i = 0; i < 6; i++) {
                int by = 28 + i * 31;
                int sel = (ui->pause_cursor == i);
                draw_panel(bot, BOT_W, BOT_H, 56, by, 208, 25, sel ? C_BTN_SEL : C_PAPER, sel ? C_BLUE : C_BORDER_OFF, 255);
                draw_utf8(bot, BOT_W, BOT_H, 160 - measure_utf8(opts[i]) / 2, by + 5, opts[i], C_INK);
            }
        } else if (ui->mode == SCREEN_STEAM_QR) {
            draw_panel(bot, BOT_W, BOT_H, 14, 14, 292, 212, C_PAPER, C_BLUE, 255);
            if (ui->locale == MNADV_LOCALE_ZH) {
                draw_utf8(bot, BOT_W, BOT_H, 26, 28, "完整版指引", C_BLUE);
                draw_utf8(bot, BOT_W, BOT_H, 26, 56, "免费体验版至此结束。", C_INK);
                draw_utf8(bot, BOT_W, BOT_H, 26, 80, "扫码访问官方网站：", C_INK);
                draw_utf8(bot, BOT_W, BOT_H, 26, 192, "https://mc2.wawe.jp/", C_BLUE);
            } else {
                draw_utf8(bot, BOT_W, BOT_H, 26, 28, "製品版のご案内", C_BLUE);
                draw_utf8(bot, BOT_W, BOT_H, 26, 56, "無料体験版はここまで。", C_INK);
                draw_utf8(bot, BOT_W, BOT_H, 26, 80, "QRで公式サイトへ：", C_INK);
                draw_utf8(bot, BOT_W, BOT_H, 26, 192, "https://mc2.wawe.jp/", C_BLUE);
            }
            if (g_has_qr) {
                int qx = 180, qy = 48;
                for (int y = 0; y < QR_H; y++) {
                    for (int x = 0; x < QR_W; x++) {
                        uint16_t p = g_qr_buf[y * QR_W + x];
                        Rgb c = {
                            (uint8_t)(((p >> 11) & 31) * 255 / 31),
                            (uint8_t)(((p >> 5) & 63) * 255 / 63),
                            (uint8_t)((p & 31) * 255 / 31),
                        };
                        put_px(bot, BOT_W, BOT_H, qx + x, qy + y, c);
                    }
                }
            }
        }
    }

    if (ui->toast_msg && ui->toast_timer > 0) {
        int tw = measure_utf8(ui->toast_msg) + 18;
        int tx = (BOT_W - tw) / 2;
        draw_panel(bot, BOT_W, BOT_H, tx, 4, tw, 22, C_TOAST_BG, C_GOLD, 255);
        draw_utf8(bot, BOT_W, BOT_H, tx + 9, 8, ui->toast_msg, C_WHITE);
    }

    gfxFlushBuffers();
    gfxSwapBuffers();
    gspWaitForVBlank();
}
