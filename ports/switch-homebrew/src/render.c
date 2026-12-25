#include "render.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <switch.h>

#define SCREEN_W 1280
#define SCREEN_H 720
#define CH_W     480
#define CH_H     720
#define LOGO_W   640
#define LOGO_H   256
#define QR_W     240
#define QR_H     240

#define GLYPH_CELL  28
#define GLYPH_BYTES ((GLYPH_CELL * GLYPH_CELL) / 4) /* 196 B @ 2bpp */

/* ABGR8888 (little-endian RGBA8888) */
#define NCOL(r, g, b) (0xFF000000u | ((uint32_t)(b) << 16) | ((uint32_t)(g) << 8) | (uint32_t)(r))

#define C_PAPER      NCOL(246, 238, 220)
#define C_BTN_SEL    NCOL(252, 234, 166)
#define C_BLUE       NCOL(40,  76,  125)
#define C_INK        NCOL(20,  38,  68)
#define C_MUTED      NCOL(76,  94,  118)
#define C_WHITE      NCOL(248, 248, 248)
#define C_GOLD       NCOL(204, 158, 60)
#define C_TOAST_BG   NCOL(18,  36,  68)
#define C_BORDER_OFF NCOL(120, 136, 168)

typedef struct {
    uint8_t advance;
    int8_t bearing_x;
    int8_t bearing_y;
    uint8_t pad;
    uint8_t bitmap[GLYPH_BYTES];
} NxGlyph;

static Framebuffer g_fb;
static int g_fb_ready = 0;

static uint32_t *g_bg_buf = NULL;
static uint32_t *g_logo_buf = NULL;
static uint32_t *g_ch_buf[MNADV_MAX_ACTORS] = { NULL, NULL, NULL };
static uint32_t *g_qr_buf = NULL;
static uint16_t *g_tmp565 = NULL;
static int g_has_logo = 0;
static int g_has_qr = 0;

static uint32_t g_glyph_count = 0;
static uint32_t *g_font_cps = NULL;
static NxGlyph *g_glyphs = NULL;

static int g_loaded_bg_id = -99;
static int g_loaded_char_ids[MNADV_MAX_ACTORS] = { -99, -99, -99 };
static int g_active_actor_count = 0;
static NxActor g_active_actors[MNADV_MAX_ACTORS];

static uint32_t rd_le32(const uint8_t *p) {
    return (uint32_t)p[0] | ((uint32_t)p[1] << 8) |
           ((uint32_t)p[2] << 16) | ((uint32_t)p[3] << 24);
}

static int read_exact(const char *path, void *dst, size_t bytes) {
    FILE *fp = fopen(path, "rb");
    if (!fp) return -1;
    size_t rd = fread(dst, 1, bytes, fp);
    fclose(fp);
    return (rd == bytes) ? 0 : -1;
}

static int load_rgb565_to_rgba(const char *path, uint32_t *dst, int w, int h) {
    size_t n = (size_t)w * (size_t)h;
    if (read_exact(path, g_tmp565, n * 2u) != 0) return -1;
    const uint8_t *b = (const uint8_t *)g_tmp565;
    for (size_t i = 0; i < n; i++) {
        uint16_t p = (uint16_t)b[i * 2] | ((uint16_t)b[i * 2 + 1] << 8);
        uint32_t r = ((p >> 11) & 31u) * 255u / 31u;
        uint32_t g = ((p >> 5) & 63u) * 255u / 63u;
        uint32_t bl = (p & 31u) * 255u / 31u;
        dst[i] = NCOL(r, g, bl);
    }
    return 0;
}

static int load_font_bin(const char *path) {
    FILE *fp = fopen(path, "rb");
    if (!fp) return -1;
    uint8_t hdr[16];
    if (fread(hdr, 1, sizeof(hdr), fp) != sizeof(hdr) ||
        memcmp(hdr, "MNAF", 4) != 0 || rd_le32(hdr + 4) != 1u ||
        rd_le32(hdr + 12) != GLYPH_CELL) {
        fclose(fp);
        return -1;
    }
    uint32_t count = rd_le32(hdr + 8);
    g_font_cps = (uint32_t *)malloc((size_t)count * sizeof(uint32_t));
    g_glyphs = (NxGlyph *)malloc((size_t)count * sizeof(NxGlyph));
    if (!g_font_cps || !g_glyphs) {
        fclose(fp);
        return -1;
    }
    for (uint32_t i = 0; i < count; i++) {
        uint8_t b[4];
        if (fread(b, 1, 4, fp) != 4) { fclose(fp); return -1; }
        g_font_cps[i] = rd_le32(b);
    }
    if (fread(g_glyphs, sizeof(NxGlyph), count, fp) != count) {
        fclose(fp);
        return -1;
    }
    fclose(fp);
    g_glyph_count = count;
    return 0;
}

static int find_glyph(uint32_t cp) {
    int lo = 0, hi = (int)g_glyph_count - 1;
    while (lo <= hi) {
        int mid = (lo + hi) >> 1;
        uint32_t v = g_font_cps[mid];
        if (v == cp) return mid;
        if (v < cp) lo = mid + 1;
        else hi = mid - 1;
    }
    return -1;
}

static inline uint32_t blend_rgba(uint32_t dst, uint32_t src, uint32_t a) {
    if (a == 0) return dst;
    if (a >= 255) return src | 0xFF000000u;
    uint32_t inv = 255u - a;
    uint32_t r = (((dst & 0xFFu) * inv) + ((src & 0xFFu) * a)) >> 8;
    uint32_t g = ((((dst >> 8) & 0xFFu) * inv) + (((src >> 8) & 0xFFu) * a)) >> 8;
    uint32_t b = ((((dst >> 16) & 0xFFu) * inv) + (((src >> 16) & 0xFFu) * a)) >> 8;
    return NCOL(r, g, b);
}

static void fill_rect(uint32_t *fb, int stride_px, int x, int y, int rw, int rh, uint32_t col, uint32_t a) {
    int x0 = x < 0 ? 0 : x;
    int y0 = y < 0 ? 0 : y;
    int x1 = x + rw > SCREEN_W ? SCREEN_W : x + rw;
    int y1 = y + rh > SCREEN_H ? SCREEN_H : y + rh;
    for (int py = y0; py < y1; py++) {
        uint32_t *row = fb + py * stride_px;
        if (a >= 255) {
            for (int px = x0; px < x1; px++) row[px] = col;
        } else {
            for (int px = x0; px < x1; px++) row[px] = blend_rgba(row[px], col, a);
        }
    }
}

static void draw_panel(uint32_t *fb, int stride_px, int x, int y, int w, int h,
                       uint32_t fill, uint32_t border, uint32_t alpha) {
    fill_rect(fb, stride_px, x, y, w, h, fill, alpha);
    fill_rect(fb, stride_px, x, y, w, 3, border, 255);
    fill_rect(fb, stride_px, x, y + h - 3, w, 3, border, 255);
    fill_rect(fb, stride_px, x, y, 3, h, border, 255);
    fill_rect(fb, stride_px, x + w - 3, y, 3, h, border, 255);
}

static int draw_glyph(uint32_t *fb, int stride_px, int x, int y, uint32_t cp, uint32_t col) {
    int idx = find_glyph(cp);
    if (idx < 0) return (cp < 128) ? 14 : 24;
    const NxGlyph *g = &g_glyphs[idx];
    if (fb) {
        for (int gy = 0; gy < GLYPH_CELL; gy++) {
            int dy = y + gy;
            if (dy < 0 || dy >= SCREEN_H) continue;
            uint32_t *row = fb + dy * stride_px;
            for (int gx = 0; gx < GLYPH_CELL; gx++) {
                int dx = x + gx;
                if (dx < 0 || dx >= SCREEN_W) continue;
                int pi = gy * GLYPH_CELL + gx;
                uint32_t lv = (g->bitmap[pi >> 2] >> (6 - ((pi & 3) << 1))) & 3u;
                if (lv == 0) continue;
                uint32_t a = (lv == 3) ? 255u : (lv == 2 ? 175u : 88u);
                row[dx] = blend_rgba(row[dx], col, a);
            }
        }
    }
    return g->advance > 0 ? g->advance : 14;
}

static int glyph_adv(uint32_t cp) {
    int idx = find_glyph(cp);
    if (idx < 0) return (cp < 128) ? 14 : 24;
    return g_glyphs[idx].advance > 0 ? g_glyphs[idx].advance : 14;
}

static uint32_t next_utf8(const char **p) {
    const unsigned char *s = (const unsigned char *)(*p);
    if (!*s) return 0;
    if (*s < 0x80) { (*p)++; return *s; }
    if ((*s & 0xE0) == 0xC0 && s[1]) {
        uint32_t cp = ((*s & 0x1Fu) << 6) | (s[1] & 0x3Fu);
        *p += 2; return cp;
    }
    if ((*s & 0xF0) == 0xE0 && s[1] && s[2]) {
        uint32_t cp = ((*s & 0x0Fu) << 12) | ((s[1] & 0x3Fu) << 6) | (s[2] & 0x3Fu);
        *p += 3; return cp;
    }
    if ((*s & 0xF8) == 0xF0 && s[1] && s[2] && s[3]) {
        uint32_t cp = ((*s & 0x07u) << 18) | ((s[1] & 0x3Fu) << 12) |
                      ((s[2] & 0x3Fu) << 6) | (s[3] & 0x3Fu);
        *p += 4; return cp;
    }
    (*p)++;
    return '?';
}

static int measure_utf8(const char *s) {
    int w = 0;
    const char *p = s;
    uint32_t cp;
    while ((cp = next_utf8(&p)) != 0) w += glyph_adv(cp);
    return w;
}

static void draw_utf8(uint32_t *fb, int stride_px, int x, int y, const char *s, uint32_t col) {
    const char *p = s;
    uint32_t cp;
    while ((cp = next_utf8(&p)) != 0) x += draw_glyph(fb, stride_px, x, y, cp, col);
}

static uint32_t layout_cp_page(uint32_t *fb, int stride_px, int x, int y, int max_w, int line_h,
                               const uint32_t *cps, uint32_t len, uint32_t col,
                               int max_lines, uint32_t target_page, int do_draw) {
    int cx = x, line = 0;
    uint32_t page = 0;
    for (uint32_t i = 0; i < len; i++) {
        uint32_t cp = cps[i];
        if (cp == '\n') {
            cx = x;
            line++;
            if (line >= max_lines) { line = 0; page++; }
            continue;
        }
        int adv = glyph_adv(cp);
        if (cx > x && cx + adv > x + max_w) {
            cx = x;
            line++;
            if (line >= max_lines) { line = 0; page++; }
        }
        if (do_draw && fb && page == target_page) {
            draw_glyph(fb, stride_px, cx, y + line * line_h, cp, col);
        }
        cx += adv;
    }
    if (cx == x && line == 0 && page > 0) return page;
    return page + 1u;
}

int render_init(void) {
    Result rc = framebufferCreate(&g_fb, nwindowGetDefault(), SCREEN_W, SCREEN_H, PIXEL_FORMAT_RGBA_8888, 2);
    if (R_FAILED(rc)) return -1;
    rc = framebufferMakeLinear(&g_fb);
    if (R_FAILED(rc)) return -1;
    g_fb_ready = 1;

    g_bg_buf = (uint32_t *)malloc(SCREEN_W * SCREEN_H * 4u);
    g_logo_buf = (uint32_t *)malloc(LOGO_W * LOGO_H * 4u);
    g_qr_buf = (uint32_t *)malloc(QR_W * QR_H * 4u);
    g_tmp565 = (uint16_t *)malloc(SCREEN_W * SCREEN_H * 2u);
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) {
        g_ch_buf[i] = (uint32_t *)malloc(CH_W * CH_H * 4u);
    }
    if (!g_bg_buf || !g_logo_buf || !g_qr_buf || !g_tmp565) return -1;
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) if (!g_ch_buf[i]) return -1;

    if (load_font_bin("romfs:/DATA/FONT.BIN") != 0) return -1;
    g_has_logo = (read_exact("romfs:/DATA/TITLELG.RAW", g_logo_buf, LOGO_W * LOGO_H * 4u) == 0);
    g_has_qr = (load_rgb565_to_rgba("romfs:/DATA/STEAMQR.RAW", g_qr_buf, QR_W, QR_H) == 0);
    return 0;
}

void render_shutdown(void) {
    free(g_bg_buf); g_bg_buf = NULL;
    free(g_logo_buf); g_logo_buf = NULL;
    free(g_qr_buf); g_qr_buf = NULL;
    free(g_tmp565); g_tmp565 = NULL;
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) { free(g_ch_buf[i]); g_ch_buf[i] = NULL; }
    free(g_font_cps); g_font_cps = NULL;
    free(g_glyphs); g_glyphs = NULL;
    if (g_fb_ready) { framebufferClose(&g_fb); g_fb_ready = 0; }
}

void render_load_title(void) {
    if (load_rgb565_to_rgba("romfs:/DATA/TITLEBG.RAW", g_bg_buf, SCREEN_W, SCREEN_H) != 0) {
        for (int i = 0; i < SCREEN_W * SCREEN_H; i++) g_bg_buf[i] = NCOL(22, 42, 72);
    }
    g_loaded_bg_id = -1;
    g_active_actor_count = 0;
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) g_loaded_char_ids[i] = -99;
}

void render_sync_scene(const NxStory *story, const NxUiState *ui) {
    const NxStoryNode *n = story_node(story, ui->node_id);
    if (!n) return;
    if (n->bg_id >= 0 && n->bg_id != g_loaded_bg_id) {
        char path[64];
        snprintf(path, sizeof(path), "romfs:/DATA/BG/BG%03d.RAW", n->bg_id);
        if (load_rgb565_to_rgba(path, g_bg_buf, SCREEN_W, SCREEN_H) == 0) {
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
            if (read_exact(path, g_ch_buf[i], CH_W * CH_H * 4u) == 0) {
                g_loaded_char_ids[i] = cid;
            }
        }
    }
}

uint32_t render_count_text_pages(const NxStory *story, uint32_t node_id) {
    const NxStoryNode *n = story_node(story, node_id);
    if (!n || n->text_len == 0) return 1u;
    const uint32_t *txt = story_str(story, n->text_off);
    if (!txt) return 1u;
    return layout_cp_page(NULL, SCREEN_W, 84, 520, 1112, 38, txt, n->text_len, C_INK, 3, 0, 0);
}

static void blit_rgba(uint32_t *fb, int stride_px, const uint32_t *src, int sw, int sh,
                      int x0, int y0, int flip, int dim) {
    for (int sy = 0; sy < sh; sy++) {
        int dy = y0 + sy;
        if (dy < 0 || dy >= SCREEN_H) continue;
        uint32_t *dst = fb + dy * stride_px;
        for (int sx = 0; sx < sw; sx++) {
            int dx = x0 + (flip ? (sw - 1 - sx) : sx);
            if (dx < 0 || dx >= SCREEN_W) continue;
            uint32_t px = src[sy * sw + sx];
            uint32_t a = (px >> 24) & 0xFFu;
            if (a < 8) continue;
            if (dim) {
                uint32_t r = ((px & 0xFFu) * 3u) / 5u;
                uint32_t g = (((px >> 8) & 0xFFu) * 3u) / 5u;
                uint32_t b = (((px >> 16) & 0xFFu) * 3u) / 5u;
                px = NCOL(r, g, b);
            }
            dst[dx] = blend_rgba(dst[dx], px, a);
        }
    }
}

void render_frame(const NxStory *story, NxUiState *ui) {
    u32 stride = 0;
    uint32_t *fb = (uint32_t *)framebufferBegin(&g_fb, &stride);
    if (!fb) return;
    int stride_px = (int)(stride / 4u);

    for (int y = 0; y < SCREEN_H; y++) {
        memcpy(fb + y * stride_px, g_bg_buf + y * SCREEN_W, SCREEN_W * 4u);
    }

    if (ui->mode == SCREEN_TITLE) {
        if (g_has_logo) {
            blit_rgba(fb, stride_px, g_logo_buf, LOGO_W, LOGO_H, (SCREEN_W - LOGO_W) / 2, 56, 0, 0);
        }
        const char *ja[4] = { "はじめから", "つづきから", "言語：日本語", "製品版 (QR)" };
        const char *zh[4] = { "开始游戏", "继续游戏", "语言：简体中文", "完整版 (QR)" };
        const char **items = (ui->locale == MNADV_LOCALE_ZH) ? zh : ja;
        for (int i = 0; i < 4; i++) {
            int bx = 440, by = 350 + i * 76, bw = 400, bh = 58;
            int sel = (ui->title_cursor == i);
            draw_panel(fb, stride_px, bx, by, bw, bh, sel ? C_BTN_SEL : C_PAPER, sel ? C_BLUE : C_BORDER_OFF, 232);
            draw_utf8(fb, stride_px, bx + (bw - measure_utf8(items[i])) / 2, by + 15, items[i], C_INK);
        }
    } else {
        for (int i = 0; i < g_active_actor_count; i++) {
            const NxActor *a = &g_active_actors[i];
            if (a->char_id < 0 || g_loaded_char_ids[i] != a->char_id) continue;
            blit_rgba(fb, stride_px, g_ch_buf[i], CH_W, CH_H,
                      (int)a->center_x_px - CH_W / 2,
                      (int)a->bottom_y_px - CH_H,
                      (a->flags & NX_ACTOR_FLAG_FLIP) != 0,
                      (a->flags & NX_ACTOR_FLAG_DIMMED) != 0);
        }
        const NxStoryNode *n = story_node(story, ui->node_id);
        if (ui->mode == SCREEN_GAMEPLAY && n && !ui->hide_ui) {
            if (n->choice_count > 0 && ui->text_page + 1u >= ui->text_pages_total) {
                int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                for (int i = 0; i < cnt; i++) {
                    int bx = 240, by = 148 + i * 78, bw = 800, bh = 60;
                    int sel = (ui->choice_cursor == i);
                    draw_panel(fb, stride_px, bx, by, bw, bh, sel ? C_BTN_SEL : C_PAPER, sel ? C_BLUE : C_BORDER_OFF, 236);
                    const uint32_t *cs = story_str(story, n->choice_off[i]);
                    if (cs) layout_cp_page(fb, stride_px, bx + 28, by + 16, bw - 56, 32, cs, n->choice_len[i], C_INK, 1, 0, 1);
                }
            }
            if (n->speaker_len > 0) {
                const uint32_t *sp = story_str(story, n->speaker_off);
                draw_panel(fb, stride_px, 56, 444, 360, 52, C_PAPER, C_BLUE, 240);
                if (sp) layout_cp_page(fb, stride_px, 78, 456, 316, 30, sp, n->speaker_len, C_BLUE, 1, 0, 1);
            }
            draw_panel(fb, stride_px, 56, 504, 1168, 192, C_PAPER, C_BLUE, 224);
            if (n->text_len > 0) {
                const uint32_t *tx = story_str(story, n->text_off);
                if (tx) {
                    ui->text_pages_total = layout_cp_page(fb, stride_px, 84, 520, 1112, 38, tx, n->text_len,
                                                          C_INK, 3, ui->text_page, 1);
                }
            }
            const char *hint = (ui->locale == MNADV_LOCALE_ZH)
                ? "A/触控:推进  B:隐藏  Y:存档  X:语言  +:菜单"
                : "A/タッチ:決定  B:非表示  Y:保存  X:言語  +:メニュー";
            draw_utf8(fb, stride_px, 84, 654, hint, C_MUTED);
        } else if (ui->mode == SCREEN_PAUSE) {
            fill_rect(fb, stride_px, 0, 0, SCREEN_W, SCREEN_H, 0xFF000000u, 150);
            draw_panel(fb, stride_px, 360, 112, 560, 496, C_PAPER, C_BLUE, 245);
            const char *ja[6] = { "ゲームに戻る", "セーブ", "ロード", "言語切替", "製品版 (QR)", "タイトルへ" };
            const char *zh[6] = { "继续游戏", "存档", "读档", "切换语言", "完整版 (QR)", "返回标题" };
            const char **opts = (ui->locale == MNADV_LOCALE_ZH) ? zh : ja;
            for (int i = 0; i < 6; i++) {
                int by = 144 + i * 72;
                int sel = (ui->pause_cursor == i);
                draw_panel(fb, stride_px, 410, by, 460, 54, sel ? C_BTN_SEL : C_PAPER, sel ? C_BLUE : C_BORDER_OFF, 248);
                draw_utf8(fb, stride_px, 640 - measure_utf8(opts[i]) / 2, by + 13, opts[i], C_INK);
            }
        } else if (ui->mode == SCREEN_QR) {
            fill_rect(fb, stride_px, 0, 0, SCREEN_W, SCREEN_H, 0xFF000000u, 160);
            draw_panel(fb, stride_px, 160, 110, 960, 500, C_PAPER, C_BLUE, 248);
            if (ui->locale == MNADV_LOCALE_ZH) {
                draw_utf8(fb, stride_px, 210, 160, "完整版指引", C_BLUE);
                draw_utf8(fb, stride_px, 210, 232, "免费体验版（第1–2章）至此结束。", C_INK);
                draw_utf8(fb, stride_px, 210, 286, "请扫描右侧二维码访问官方网站：", C_INK);
                draw_utf8(fb, stride_px, 210, 500, "https://mc2.wawe.jp/", C_BLUE);
            } else {
                draw_utf8(fb, stride_px, 210, 160, "製品版のご案内", C_BLUE);
                draw_utf8(fb, stride_px, 210, 232, "無料体験版（第1・2章）はここまでです。", C_INK);
                draw_utf8(fb, stride_px, 210, 286, "右のQRコードから公式サイトへ：", C_INK);
                draw_utf8(fb, stride_px, 210, 500, "https://mc2.wawe.jp/", C_BLUE);
            }
            if (g_has_qr) {
                int qx = 810, qy = 200;
                for (int y = 0; y < QR_H; y++) {
                    memcpy(fb + (qy + y) * stride_px + qx, g_qr_buf + y * QR_W, QR_W * 4u);
                }
            }
        }
    }

    if (ui->toast_msg && ui->toast_timer > 0) {
        int tw = measure_utf8(ui->toast_msg) + 40;
        int tx = (SCREEN_W - tw) / 2;
        draw_panel(fb, stride_px, tx, 28, tw, 48, C_TOAST_BG, C_GOLD, 240);
        draw_utf8(fb, stride_px, tx + 20, 38, ui->toast_msg, C_WHITE);
    }

    framebufferEnd(&g_fb);
}
