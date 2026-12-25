#include "render.h"

#include <hal/video.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define SCREEN_W 640
#define SCREEN_H 480
#define CH_W     260
#define CH_H     480
#define LOGO_W   360
#define LOGO_H   144
#define QR_W     180
#define QR_H     180
#define GLYPH_CELL  20
#define GLYPH_BYTES ((GLYPH_CELL * GLYPH_CELL) / 4)

#define XCOL(r, g, b) ((0xFFu << 24) | ((uint32_t)(r) << 16) | ((uint32_t)(g) << 8) | (uint32_t)(b))

#define C_PAPER      XCOL(242, 236, 224)
#define C_BLUE       XCOL(40, 76, 125)
#define C_BORDER_OFF XCOL(150, 144, 132)
#define C_BTN_SEL    XCOL(214, 226, 240)
#define C_INK        XCOL(32, 30, 26)
#define C_MUTED      XCOL(96, 92, 84)
#define C_TOAST_BG   XCOL(24, 34, 48)
#define C_GOLD       XCOL(216, 174, 92)
#define C_WHITE      XCOL(255, 255, 255)

static uint32_t *g_fb = NULL;
static uint32_t *g_bg_buf = NULL;
static uint32_t *g_logo_buf = NULL;
static uint32_t *g_qr_buf = NULL;
static uint8_t  *g_tmp565 = NULL;
static uint32_t *g_ch_buf[MNADV_MAX_ACTORS];

static int g_has_logo = 0;
static int g_has_qr = 0;
static int g_loaded_bg_id = -99;
static int g_loaded_char_ids[MNADV_MAX_ACTORS] = { -99, -99, -99 };
static XboxActor g_active_actors[MNADV_MAX_ACTORS];
static int g_active_actor_count = 0;

typedef struct {
    uint8_t advance;
    int8_t off_x;
    int8_t off_y;
    uint8_t pad;
    uint8_t bitmap[GLYPH_BYTES];
} GlyphRec;

static uint32_t g_glyph_count = 0;
static uint32_t *g_font_cps = NULL;
static GlyphRec *g_glyphs = NULL;

static uint32_t rd_le32(const uint8_t *p) {
    return (uint32_t)p[0] | ((uint32_t)p[1] << 8) |
           ((uint32_t)p[2] << 16) | ((uint32_t)p[3] << 24);
}

static uint32_t rgb565_to_xcol(uint16_t px) {
    uint32_t r = (uint32_t)(((px >> 11) & 0x1Fu) * 255u / 31u);
    uint32_t g = (uint32_t)(((px >> 5) & 0x3Fu) * 255u / 63u);
    uint32_t b = (uint32_t)((px & 0x1Fu) * 255u / 31u);
    return XCOL(r, g, b);
}

static uint32_t blend_xcol(uint32_t dst, uint32_t src, uint32_t alpha) {
    if (alpha == 0) return dst;
    if (alpha >= 255) return src;
    uint32_t inv = 255u - alpha;
    uint32_t dr = (dst >> 16) & 0xFFu, dg = (dst >> 8) & 0xFFu, db = dst & 0xFFu;
    uint32_t sr = (src >> 16) & 0xFFu, sg = (src >> 8) & 0xFFu, sb = src & 0xFFu;
    uint32_t r = (sr * alpha + dr * inv) / 255u;
    uint32_t g = (sg * alpha + dg * inv) / 255u;
    uint32_t b = (sb * alpha + db * inv) / 255u;
    return XCOL(r, g, b);
}

static int load_rgb565_to_xcol(const char *rel, uint32_t *dst, int w, int h) {
    FILE *fp = xbox_open_data(rel);
    if (!fp) return -1;
    size_t n = (size_t)w * (size_t)h;
    size_t rd = fread(g_tmp565, 2, n, fp);
    fclose(fp);
    if (rd != n) return -1;
    for (size_t i = 0; i < n; i++) {
        uint16_t px = (uint16_t)g_tmp565[i * 2] | ((uint16_t)g_tmp565[i * 2 + 1] << 8);
        dst[i] = rgb565_to_xcol(px);
    }
    return 0;
}

static int load_rgba_to_argb(const char *rel, uint32_t *dst, int w, int h) {
    FILE *fp = xbox_open_data(rel);
    if (!fp) return -1;
    size_t n = (size_t)w * (size_t)h;
    for (size_t i = 0; i < n; i++) {
        uint8_t rgba[4];
        if (fread(rgba, 1, 4, fp) != 4) { fclose(fp); return -1; }
        dst[i] = ((uint32_t)rgba[3] << 24) | ((uint32_t)rgba[0] << 16) |
                 ((uint32_t)rgba[1] << 8) | (uint32_t)rgba[2];
    }
    fclose(fp);
    return 0;
}

static int load_font_bin(const char *rel) {
    FILE *fp = xbox_open_data(rel);
    if (!fp) return -1;
    uint8_t hdr[16];
    if (fread(hdr, 1, sizeof(hdr), fp) != sizeof(hdr) ||
        memcmp(hdr, "MNAF", 4) != 0 || rd_le32(hdr + 4) != 1u ||
        rd_le32(hdr + 12) != GLYPH_CELL) {
        fclose(fp);
        return -1;
    }
    uint32_t count = rd_le32(hdr + 8);
    g_font_cps = (uint32_t *)malloc(count * sizeof(uint32_t));
    g_glyphs = (GlyphRec *)malloc(count * sizeof(GlyphRec));
    if (!g_font_cps || !g_glyphs) {
        free(g_font_cps); g_font_cps = NULL;
        free(g_glyphs); g_glyphs = NULL;
        fclose(fp);
        return -1;
    }
    if (fread(g_font_cps, sizeof(uint32_t), count, fp) != count ||
        fread(g_glyphs, sizeof(GlyphRec), count, fp) != count) {
        free(g_font_cps); g_font_cps = NULL;
        free(g_glyphs); g_glyphs = NULL;
        fclose(fp);
        return -1;
    }
    fclose(fp);
    g_glyph_count = count;
    return 0;
}

static const GlyphRec *find_glyph(uint32_t cp) {
    uint32_t lo = 0, hi = g_glyph_count;
    while (lo < hi) {
        uint32_t mid = lo + (hi - lo) / 2u;
        uint32_t m = g_font_cps[mid];
        if (m == cp) return &g_glyphs[mid];
        if (m < cp) lo = mid + 1u;
        else hi = mid;
    }
    return NULL;
}

static int glyph_adv(uint32_t cp) {
    const GlyphRec *g = find_glyph(cp);
    return g ? (int)g->advance : (cp < 128 ? 8 : 16);
}

static int draw_glyph(uint32_t *fb, int x, int y, uint32_t cp, uint32_t col) {
    const GlyphRec *g = find_glyph(cp);
    if (!g) return (cp < 128 ? 8 : 16);
    for (int gy = 0; gy < GLYPH_CELL; gy++) {
        int dy = y + gy;
        if (dy < 0 || dy >= SCREEN_H) continue;
        uint32_t *row = fb + dy * SCREEN_W;
        for (int gx = 0; gx < GLYPH_CELL; gx++) {
            int dx = x + gx;
            if (dx < 0 || dx >= SCREEN_W) continue;
            int idx = gy * GLYPH_CELL + gx;
            uint8_t lv = (g->bitmap[idx >> 2] >> (6 - ((idx & 3) << 1))) & 3u;
            if (lv == 0) continue;
            uint32_t a = (lv == 3u) ? 255u : (lv == 2u ? 180u : 96u);
            row[dx] = blend_xcol(row[dx], col, a);
        }
    }
    return (int)g->advance;
}

static void fill_rect(uint32_t *fb, int x, int y, int w, int h, uint32_t col, uint32_t alpha) {
    int x0 = x < 0 ? 0 : x, y0 = y < 0 ? 0 : y;
    int x1 = x + w > SCREEN_W ? SCREEN_W : x + w;
    int y1 = y + h > SCREEN_H ? SCREEN_H : y + h;
    for (int yy = y0; yy < y1; yy++) {
        uint32_t *row = fb + yy * SCREEN_W;
        for (int xx = x0; xx < x1; xx++) row[xx] = blend_xcol(row[xx], col, alpha);
    }
}

static void draw_panel(uint32_t *fb, int x, int y, int w, int h, uint32_t bg, uint32_t border, uint32_t alpha) {
    fill_rect(fb, x, y, w, h, bg, alpha);
    fill_rect(fb, x, y, w, 2, border, 255);
    fill_rect(fb, x, y + h - 2, w, 2, border, 255);
    fill_rect(fb, x, y, 2, h, border, 255);
    fill_rect(fb, x + w - 2, y, 2, h, border, 255);
}

static uint32_t next_utf8(const char **p) {
    const unsigned char *s = (const unsigned char *)(*p);
    if (!*s) return 0;
    if (*s < 0x80) { (*p)++; return *s; }
    if ((*s & 0xE0) == 0xC0 && s[1]) { uint32_t cp = ((*s & 0x1Fu) << 6) | (s[1] & 0x3Fu); *p += 2; return cp; }
    if ((*s & 0xF0) == 0xE0 && s[1] && s[2]) { uint32_t cp = ((*s & 0x0Fu) << 12) | ((s[1] & 0x3Fu) << 6) | (s[2] & 0x3Fu); *p += 3; return cp; }
    if ((*s & 0xF8) == 0xF0 && s[1] && s[2] && s[3]) { uint32_t cp = ((*s & 0x07u) << 18) | ((s[1] & 0x3Fu) << 12) | ((s[2] & 0x3Fu) << 6) | (s[3] & 0x3Fu); *p += 4; return cp; }
    (*p)++; return '?';
}

static int measure_utf8(const char *s) {
    int w = 0; const char *p = s; uint32_t cp;
    while ((cp = next_utf8(&p)) != 0) w += glyph_adv(cp);
    return w;
}

static void draw_utf8(uint32_t *fb, int x, int y, const char *s, uint32_t col) {
    const char *p = s; uint32_t cp;
    while ((cp = next_utf8(&p)) != 0) x += draw_glyph(fb, x, y, cp, col);
}

static uint32_t layout_cp_page(uint32_t *fb, int x, int y, int max_w, int line_h,
                               const uint32_t *cps, uint32_t len, uint32_t col,
                               int max_lines, uint32_t target_page, int do_draw) {
    int cx = x, line = 0; uint32_t page = 0;
    for (uint32_t i = 0; i < len; i++) {
        uint32_t cp = cps[i];
        if (cp == '\n') { cx = x; line++; if (line >= max_lines) { line = 0; page++; } continue; }
        int adv = glyph_adv(cp);
        if (cx > x && cx + adv > x + max_w) { cx = x; line++; if (line >= max_lines) { line = 0; page++; } }
        if (do_draw && fb && page == target_page) draw_glyph(fb, cx, y + line * line_h, cp, col);
        cx += adv;
    }
    if (cx == x && line == 0 && page > 0) return page;
    return page + 1u;
}

int render_init(void) {
    XVideoSetMode(SCREEN_W, SCREEN_H, 32, REFRESH_DEFAULT);

    g_fb = (uint32_t *)malloc(SCREEN_W * SCREEN_H * 4u);
    g_bg_buf = (uint32_t *)malloc(SCREEN_W * SCREEN_H * 4u);
    g_logo_buf = (uint32_t *)malloc(LOGO_W * LOGO_H * 4u);
    g_qr_buf = (uint32_t *)malloc(QR_W * QR_H * 4u);
    g_tmp565 = (uint8_t *)malloc(SCREEN_W * SCREEN_H * 2u);
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) g_ch_buf[i] = (uint32_t *)malloc(CH_W * CH_H * 4u);
    if (!g_fb || !g_bg_buf || !g_logo_buf || !g_qr_buf || !g_tmp565) return -1;
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) if (!g_ch_buf[i]) return -1;

    memset(g_fb, 0, SCREEN_W * SCREEN_H * 4u);
    if (load_font_bin("FONT.BIN") != 0) return -1;
    g_has_logo = (load_rgba_to_argb("TITLELG.RAW", g_logo_buf, LOGO_W, LOGO_H) == 0);
    g_has_qr = (load_rgb565_to_xcol("STEAMQR.RAW", g_qr_buf, QR_W, QR_H) == 0);
    return 0;
}

void render_shutdown(void) {
    free(g_fb); g_fb = NULL;
    free(g_bg_buf); g_bg_buf = NULL;
    free(g_logo_buf); g_logo_buf = NULL;
    free(g_qr_buf); g_qr_buf = NULL;
    free(g_tmp565); g_tmp565 = NULL;
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) { free(g_ch_buf[i]); g_ch_buf[i] = NULL; }
    free(g_font_cps); g_font_cps = NULL;
    free(g_glyphs); g_glyphs = NULL;
}

void render_load_title(void) {
    if (load_rgb565_to_xcol("TITLEBG.RAW", g_bg_buf, SCREEN_W, SCREEN_H) != 0) {
        for (int i = 0; i < SCREEN_W * SCREEN_H; i++) g_bg_buf[i] = XCOL(22, 42, 72);
    }
    g_loaded_bg_id = -1;
    g_active_actor_count = 0;
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) g_loaded_char_ids[i] = -99;
}

void render_sync_scene(const XboxStory *story, const XboxUiState *ui) {
    const XboxStoryNode *n = story_node(story, ui->node_id);
    if (!n) return;
    if (n->bg_id >= 0 && n->bg_id != g_loaded_bg_id) {
        char rel[32];
        snprintf(rel, sizeof(rel), "BG/BG%03d.RAW", n->bg_id);
        if (load_rgb565_to_xcol(rel, g_bg_buf, SCREEN_W, SCREEN_H) == 0) g_loaded_bg_id = n->bg_id;
    }
    int cnt = n->actor_count > MNADV_MAX_ACTORS ? MNADV_MAX_ACTORS : n->actor_count;
    g_active_actor_count = cnt;
    for (int i = 0; i < cnt; i++) {
        g_active_actors[i] = n->actors[i];
        int cid = n->actors[i].char_id;
        if (cid >= 0 && cid != g_loaded_char_ids[i]) {
            char rel[32];
            snprintf(rel, sizeof(rel), "CH/CH%03d.RAW", cid);
            if (load_rgba_to_argb(rel, g_ch_buf[i], CH_W, CH_H) == 0) g_loaded_char_ids[i] = cid;
        }
    }
}

uint32_t render_count_text_pages(const XboxStory *story, uint32_t node_id) {
    const XboxStoryNode *n = story_node(story, node_id);
    if (!n || n->text_len == 0) return 1u;
    const uint32_t *txt = story_str(story, n->text_off);
    if (!txt) return 1u;
    return layout_cp_page(NULL, 40, 344, 560, 26, txt, n->text_len, C_INK, 3, 0, 0);
}

static void blit_argb(uint32_t *fb, const uint32_t *src, int sw, int sh, int x0, int y0, int flip, int dim) {
    for (int sy = 0; sy < sh; sy++) {
        int dy = y0 + sy;
        if (dy < 0 || dy >= SCREEN_H) continue;
        uint32_t *dst = fb + dy * SCREEN_W;
        for (int sx = 0; sx < sw; sx++) {
            int dx = x0 + (flip ? (sw - 1 - sx) : sx);
            if (dx < 0 || dx >= SCREEN_W) continue;
            uint32_t px = src[sy * sw + sx];
            uint32_t a = (px >> 24) & 0xFFu;
            if (a < 8) continue;
            if (dim) {
                uint32_t r = (((px >> 16) & 0xFFu) * 3u) / 5u;
                uint32_t g = (((px >> 8) & 0xFFu) * 3u) / 5u;
                uint32_t b = ((px & 0xFFu) * 3u) / 5u;
                px = XCOL(r, g, b);
            }
            dst[dx] = blend_xcol(dst[dx], px, a);
        }
    }
}

void render_frame(const XboxStory *story, XboxUiState *ui) {
    uint32_t *fb = g_fb;
    memcpy(fb, g_bg_buf, SCREEN_W * SCREEN_H * 4u);

    if (ui->mode == SCREEN_TITLE) {
        if (g_has_logo) blit_argb(fb, g_logo_buf, LOGO_W, LOGO_H, (SCREEN_W - LOGO_W) / 2, 32, 0, 0);
        const char *ja[4] = { "はじめから", "つづきから", "言語：日本語", "製品版 (QR)" };
        const char *zh[4] = { "开始游戏", "继续游戏", "语言：简体中文", "完整版 (QR)" };
        const char **items = (ui->locale == MNADV_LOCALE_ZH) ? zh : ja;
        for (int i = 0; i < 4; i++) {
            int bx = 190, by = 224 + i * 54, bw = 260, bh = 42;
            int sel = (ui->title_cursor == i);
            draw_panel(fb, bx, by, bw, bh, sel ? C_BTN_SEL : C_PAPER, sel ? C_BLUE : C_BORDER_OFF, 232);
            draw_utf8(fb, bx + (bw - measure_utf8(items[i])) / 2, by + 11, items[i], C_INK);
        }
    } else {
        for (int i = 0; i < g_active_actor_count; i++) {
            const XboxActor *a = &g_active_actors[i];
            if (a->char_id < 0 || g_loaded_char_ids[i] != a->char_id) continue;
            blit_argb(fb, g_ch_buf[i], CH_W, CH_H,
                      (int)a->center_x_px - CH_W / 2, (int)a->bottom_y_px - CH_H,
                      (a->flags & XBOX_ACTOR_FLAG_FLIP) != 0,
                      (a->flags & XBOX_ACTOR_FLAG_DIMMED) != 0);
        }
        const XboxStoryNode *n = story_node(story, ui->node_id);
        if (ui->mode == SCREEN_GAMEPLAY && n && !ui->hide_ui) {
            if (n->choice_count > 0 && ui->text_page + 1u >= ui->text_pages_total) {
                int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                for (int i = 0; i < cnt; i++) {
                    int bx = 80, by = 92 + i * 54, bw = 480, bh = 42;
                    int sel = (ui->choice_cursor == i);
                    draw_panel(fb, bx, by, bw, bh, sel ? C_BTN_SEL : C_PAPER, sel ? C_BLUE : C_BORDER_OFF, 236);
                    const uint32_t *cs = story_str(story, n->choice_off[i]);
                    if (cs) layout_cp_page(fb, bx + 16, by + 11, bw - 32, 22, cs, n->choice_len[i], C_INK, 1, 0, 1);
                }
            }
            if (n->speaker_len > 0) {
                const uint32_t *sp = story_str(story, n->speaker_off);
                draw_panel(fb, 24, 290, 220, 36, C_PAPER, C_BLUE, 240);
                if (sp) layout_cp_page(fb, 36, 298, 196, 22, sp, n->speaker_len, C_BLUE, 1, 0, 1);
            }
            draw_panel(fb, 24, 332, 592, 134, C_PAPER, C_BLUE, 226);
            if (n->text_len > 0) {
                const uint32_t *tx = story_str(story, n->text_off);
                if (tx) ui->text_pages_total = layout_cp_page(fb, 40, 344, 560, 26, tx, n->text_len, C_INK, 3, ui->text_page, 1);
            }
            const char *hint = (ui->locale == MNADV_LOCALE_ZH)
                ? "A:推进 B:隐藏 X:存档 Y:语言 START:菜单"
                : "A:決定 B:非表示 X:保存 Y:言語 START:メニュー";
            draw_utf8(fb, 40, 434, hint, C_MUTED);
        } else if (ui->mode == SCREEN_PAUSE) {
            fill_rect(fb, 0, 0, SCREEN_W, SCREEN_H, 0x000000u, 150);
            draw_panel(fb, 170, 62, 300, 356, C_PAPER, C_BLUE, 245);
            const char *ja[6] = { "ゲームに戻る", "セーブ", "ロード", "言語切替", "製品版 (QR)", "タイトルへ" };
            const char *zh[6] = { "继续游戏", "存档", "读档", "切换语言", "完整版 (QR)", "返回标题" };
            const char **opts = (ui->locale == MNADV_LOCALE_ZH) ? zh : ja;
            for (int i = 0; i < 6; i++) {
                int by = 84 + i * 52;
                int sel = (ui->pause_cursor == i);
                draw_panel(fb, 198, by, 244, 40, sel ? C_BTN_SEL : C_PAPER, sel ? C_BLUE : C_BORDER_OFF, 248);
                draw_utf8(fb, 320 - measure_utf8(opts[i]) / 2, by + 10, opts[i], C_INK);
            }
        } else if (ui->mode == SCREEN_QR) {
            fill_rect(fb, 0, 0, SCREEN_W, SCREEN_H, 0x000000u, 160);
            draw_panel(fb, 48, 72, 544, 336, C_PAPER, C_BLUE, 248);
            if (ui->locale == MNADV_LOCALE_ZH) {
                draw_utf8(fb, 74, 108, "完整版指引", C_BLUE);
                draw_utf8(fb, 74, 162, "免费体验版（第1–2章）至此结束。", C_INK);
                draw_utf8(fb, 74, 200, "请扫描右侧二维码访问官网：", C_INK);
                draw_utf8(fb, 74, 344, "https://mc2.wawe.jp/", C_BLUE);
            } else {
                draw_utf8(fb, 74, 108, "製品版のご案内", C_BLUE);
                draw_utf8(fb, 74, 162, "無料体験版（第1・2章）はここまでです。", C_INK);
                draw_utf8(fb, 74, 200, "右のQRコードから公式サイトへ：", C_INK);
                draw_utf8(fb, 74, 344, "https://mc2.wawe.jp/", C_BLUE);
            }
            if (g_has_qr) {
                for (int y = 0; y < QR_H; y++) memcpy(fb + (150 + y) * SCREEN_W + 390, g_qr_buf + y * QR_W, QR_W * 4u);
            }
        }
    }

    if (ui->toast_msg && ui->toast_timer > 0) {
        int tw = measure_utf8(ui->toast_msg) + 28;
        int tx = (SCREEN_W - tw) / 2;
        draw_panel(fb, tx, 18, tw, 36, C_TOAST_BG, C_GOLD, 240);
        draw_utf8(fb, tx + 14, 26, ui->toast_msg, C_WHITE);
    }

    XVideoWaitForVBlank();
    unsigned char *hw = XVideoGetFB();
    if (hw) memcpy(hw, fb, SCREEN_W * SCREEN_H * 4u);
}
