#include "render.h"

#include <psp2/display.h>
#include <psp2/io/fcntl.h>
#include <psp2/kernel/sysmem.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define SCREEN_W 960
#define SCREEN_H 544
#define FB_SIZE  (((SCREEN_W * SCREEN_H * 4u) + 0x3FFFFu) & ~0x3FFFFu)

#define CH_W 400
#define CH_H 544
#define LOGO_W 480
#define LOGO_H 192
#define QR_W 200
#define QR_H 200

#define GLYPH_CELL  24
#define GLYPH_BYTES 144 /* 24*24 = 576 px @ 2bpp = 144 B */

/* ABGR8888 (SCE_DISPLAY_PIXELFORMAT_A8B8G8R8) */
#define VCOL(r, g, b) (0xFF000000u | ((uint32_t)(b) << 16) | ((uint32_t)(g) << 8) | (uint32_t)(r))

#define C_PAPER      VCOL(246, 238, 220)
#define C_BTN_SEL    VCOL(252, 234, 166)
#define C_BLUE       VCOL(40,  76,  125)
#define C_INK        VCOL(20,  38,  68)
#define C_MUTED      VCOL(76,  94,  118)
#define C_WHITE      VCOL(248, 248, 248)
#define C_GOLD       VCOL(204, 158, 60)
#define C_TOAST_BG   VCOL(18,  36,  68)
#define C_BORDER_OFF VCOL(120, 136, 168)

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t version;
    uint32_t glyph_count;
    uint32_t cell_size;
} VitaFontHeader;

typedef struct __attribute__((packed)) {
    uint8_t advance;
    int8_t bearing_x;
    int8_t bearing_y;
    uint8_t pad;
    uint8_t bitmap[GLYPH_BYTES];
} VitaGlyph;

static SceUID g_fb_uid[2] = { -1, -1 };
static uint32_t *g_fb[2] = { NULL, NULL };
static int g_fb_idx = 0;

static uint32_t *g_bg_buf = NULL;
static uint32_t *g_logo_buf = NULL;
static uint32_t *g_ch_buf[MNADV_MAX_ACTORS] = { NULL, NULL, NULL };
static uint32_t *g_qr_buf = NULL;
static uint16_t *g_tmp565 = NULL;
static int g_has_logo = 0;
static int g_has_qr = 0;

static VitaFontHeader g_font_hdr;
static uint32_t *g_font_cps = NULL;
static VitaGlyph *g_glyphs = NULL;

static int g_loaded_bg_id = -99;
static int g_loaded_char_ids[MNADV_MAX_ACTORS] = { -99, -99, -99 };
static int g_active_actor_count = 0;
static VitaActor g_active_actors[MNADV_MAX_ACTORS];

static int read_exact(const char *path, void *dst, uint32_t bytes) {
    SceUID fd = sceIoOpen(path, SCE_O_RDONLY, 0);
    if (fd < 0) return -1;
    int rd = sceIoRead(fd, dst, bytes);
    sceIoClose(fd);
    return (rd == (int)bytes) ? 0 : -1;
}

static int load_rgb565_to_abgr(const char *path, uint32_t *dst, int w, int h) {
    uint32_t n = (uint32_t)(w * h);
    if (read_exact(path, g_tmp565, n * 2u) != 0) return -1;
    for (uint32_t i = 0; i < n; i++) {
        uint16_t p = g_tmp565[i];
        uint32_t r = ((p >> 11) & 31) * 255 / 31;
        uint32_t g = ((p >> 5) & 63) * 255 / 63;
        uint32_t b = (p & 31) * 255 / 31;
        dst[i] = VCOL(r, g, b);
    }
    return 0;
}

static int load_font_bin(const char *path) {
    SceUID fd = sceIoOpen(path, SCE_O_RDONLY, 0);
    if (fd < 0) return -1;
    if (sceIoRead(fd, &g_font_hdr, sizeof(g_font_hdr)) != (int)sizeof(g_font_hdr) ||
        memcmp(g_font_hdr.magic, "MC2F", 4) != 0 || g_font_hdr.version != 1) {
        sceIoClose(fd);
        return -1;
    }
    size_t cp_sz = (size_t)g_font_hdr.glyph_count * sizeof(uint32_t);
    size_t gl_sz = (size_t)g_font_hdr.glyph_count * sizeof(VitaGlyph);
    g_font_cps = (uint32_t *)malloc(cp_sz);
    g_glyphs = (VitaGlyph *)malloc(gl_sz);
    if (!g_font_cps || !g_glyphs ||
        sceIoRead(fd, g_font_cps, cp_sz) != (int)cp_sz ||
        sceIoRead(fd, g_glyphs, gl_sz) != (int)gl_sz) {
        sceIoClose(fd);
        return -1;
    }
    sceIoClose(fd);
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

static inline uint32_t blend_abgr(uint32_t dst, uint32_t src, uint32_t a) {
    if (a == 0) return dst;
    if (a >= 255) return src | 0xFF000000u;
    uint32_t inv = 255u - a;
    uint32_t r = (((dst & 0xFFu) * inv) + ((src & 0xFFu) * a)) >> 8;
    uint32_t g = ((((dst >> 8) & 0xFFu) * inv) + (((src >> 8) & 0xFFu) * a)) >> 8;
    uint32_t b = ((((dst >> 16) & 0xFFu) * inv) + (((src >> 16) & 0xFFu) * a)) >> 8;
    return VCOL(r, g, b);
}

static void fill_rect(uint32_t *fb, int x, int y, int rw, int rh, uint32_t col, uint32_t a) {
    int x0 = x < 0 ? 0 : x;
    int y0 = y < 0 ? 0 : y;
    int x1 = x + rw > SCREEN_W ? SCREEN_W : x + rw;
    int y1 = y + rh > SCREEN_H ? SCREEN_H : y + rh;
    for (int py = y0; py < y1; py++) {
        uint32_t *row = fb + py * SCREEN_W;
        if (a >= 255) {
            for (int px = x0; px < x1; px++) row[px] = col;
        } else {
            for (int px = x0; px < x1; px++) row[px] = blend_abgr(row[px], col, a);
        }
    }
}

static void draw_panel(uint32_t *fb, int x, int y, int rw, int rh, uint32_t fill, uint32_t border, uint32_t a) {
    fill_rect(fb, x, y, rw, rh, fill, a);
    fill_rect(fb, x, y, rw, 3, border, 255);
    fill_rect(fb, x, y + rh - 3, rw, 3, border, 255);
    fill_rect(fb, x, y, 3, rh, border, 255);
    fill_rect(fb, x + rw - 3, y, 3, rh, border, 255);
}

static int draw_glyph(uint32_t *fb, int x, int y, int idx, uint32_t col) {
    if (!g_glyphs || idx < 0 || (uint32_t)idx >= g_font_hdr.glyph_count) return 12;
    const VitaGlyph *g = &g_glyphs[idx];
    for (int gy = 0; gy < GLYPH_CELL; gy++) {
        int dy = y + gy;
        if (dy < 0 || dy >= SCREEN_H) continue;
        uint32_t *row = fb + dy * SCREEN_W;
        for (int gx = 0; gx < GLYPH_CELL; gx++) {
            int dx = x + gx;
            if (dx < 0 || dx >= SCREEN_W) continue;
            int bi = gy * GLYPH_CELL + gx;
            uint8_t byte = g->bitmap[bi >> 2];
            int lv = (byte >> (6 - ((bi & 3) << 1))) & 3;
            if (lv == 0) continue;
            uint32_t a = (lv == 3) ? 255u : (lv == 2 ? 180u : 96u);
            row[dx] = blend_abgr(row[dx], col, a);
        }
    }
    return g->advance > 0 ? g->advance : 12;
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
        w += (idx >= 0 && g_glyphs[idx].advance > 0) ? g_glyphs[idx].advance : 12;
    }
    return w;
}

static void draw_utf8(uint32_t *fb, int x, int y, const char *s, uint32_t col) {
    int cx = x;
    while (*s) {
        uint32_t cp = utf8_next(&s);
        if (!cp) break;
        int idx = find_glyph(cp);
        cx += (idx >= 0) ? draw_glyph(fb, cx, y, idx, col) : 12;
    }
}

static uint32_t layout_cp_page(uint32_t *fb, int x, int y, int max_w, int line_h,
                               const uint32_t *cps, uint32_t len, uint32_t col,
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
        int adv = (idx >= 0 && g_glyphs[idx].advance > 0) ? g_glyphs[idx].advance : 12;
        if (cx + adv > x + max_w) {
            cx = x;
            if (++line >= max_lines) { line = 0; page++; }
        }
        if (draw && page == target_page && idx >= 0) {
            draw_glyph(fb, cx, y + line * line_h, idx, col);
        }
        cx += adv;
    }
    return page + 1u;
}

int render_init(void) {
    for (int i = 0; i < 2; i++) {
        g_fb_uid[i] = sceKernelAllocMemBlock(i == 0 ? "fb0" : "fb1",
            SCE_KERNEL_MEMBLOCK_TYPE_USER_CDRAM_RW, FB_SIZE, NULL);
        if (g_fb_uid[i] < 0) return -1;
        sceKernelGetMemBlockBase(g_fb_uid[i], (void **)&g_fb[i]);
        memset(g_fb[i], 0, FB_SIZE);
    }

    g_bg_buf = (uint32_t *)malloc(SCREEN_W * SCREEN_H * 4u);
    g_logo_buf = (uint32_t *)malloc(LOGO_W * LOGO_H * 4u);
    g_qr_buf = (uint32_t *)malloc(QR_W * QR_H * 4u);
    g_tmp565 = (uint16_t *)malloc(SCREEN_W * SCREEN_H * 2u);
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) {
        g_ch_buf[i] = (uint32_t *)malloc(CH_W * CH_H * 4u);
    }
    if (!g_bg_buf || !g_logo_buf || !g_qr_buf || !g_tmp565 || load_font_bin("app0:/DATA/FONT.BIN") != 0) {
        return -1;
    }
    if (read_exact("app0:/DATA/TITLELG.RAW", g_logo_buf, LOGO_W * LOGO_H * 4u) == 0) g_has_logo = 1;
    if (load_rgb565_to_abgr("app0:/DATA/STEAMQR.RAW", g_qr_buf, QR_W, QR_H) == 0) g_has_qr = 1;
    memset(g_bg_buf, 0, SCREEN_W * SCREEN_H * 4u);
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
    for (int i = 0; i < 2; i++) {
        if (g_fb_uid[i] >= 0) { sceKernelFreeMemBlock(g_fb_uid[i]); g_fb_uid[i] = -1; }
    }
}

void render_load_title(void) {
    load_rgb565_to_abgr("app0:/DATA/TITLEBG.RAW", g_bg_buf, SCREEN_W, SCREEN_H);
    g_loaded_bg_id = -10;
    g_active_actor_count = 0;
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) g_loaded_char_ids[i] = -99;
}

void render_sync_scene(const VitaStory *story, const VitaUiState *ui) {
    const VitaStoryNode *n = story_node(story, ui->node_id);
    if (!n) return;
    if (n->bg_id != g_loaded_bg_id) {
        if (n->bg_id >= 0) {
            char path[64];
            snprintf(path, sizeof(path), "app0:/DATA/BG/BG%03d.RAW", (int)n->bg_id);
            if (load_rgb565_to_abgr(path, g_bg_buf, SCREEN_W, SCREEN_H) == 0) g_loaded_bg_id = n->bg_id;
        } else {
            memset(g_bg_buf, 0, SCREEN_W * SCREEN_H * 4u);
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
            snprintf(path, sizeof(path), "app0:/DATA/CH/CH%03d.RAW", cid);
            if (read_exact(path, g_ch_buf[i], CH_W * CH_H * 4u) == 0) g_loaded_char_ids[i] = cid;
        }
    }
}

uint32_t render_count_text_pages(const VitaStory *story, uint32_t node_id) {
    const VitaStoryNode *n = story_node(story, node_id);
    if (!n || n->text_len == 0) return 1u;
    const uint32_t *txt = story_str(story, n->text_off);
    if (!txt) return 1u;
    return layout_cp_page(NULL, 64, 392, 832, 30, txt, n->text_len, C_INK, 3, 0, 0);
}

static void blit_rgba(uint32_t *fb, const uint32_t *src, int sw, int sh, int x0, int y0, int flip, int dim) {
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
                uint32_t r = ((px & 0xFFu) * 3u) / 5u;
                uint32_t g = (((px >> 8) & 0xFFu) * 3u) / 5u;
                uint32_t b = (((px >> 16) & 0xFFu) * 3u) / 5u;
                px = VCOL(r, g, b);
            }
            dst[dx] = blend_abgr(dst[dx], px, a);
        }
    }
}

void render_frame(const VitaStory *story, VitaUiState *ui) {
    uint32_t *fb = g_fb[g_fb_idx];
    memcpy(fb, g_bg_buf, SCREEN_W * SCREEN_H * 4u);

    if (ui->mode == SCREEN_TITLE) {
        if (g_has_logo) {
            blit_rgba(fb, g_logo_buf, LOGO_W, LOGO_H, (SCREEN_W - LOGO_W) / 2, 40, 0, 0);
        }
        const char *ja[4] = { "はじめから", "つづきから", "言語：日本語", "製品版 (QR)" };
        const char *zh[4] = { "开始游戏", "继续游戏", "语言：简体中文", "完整版 (QR)" };
        const char **items = (ui->locale == MNADV_LOCALE_ZH) ? zh : ja;
        for (int i = 0; i < 4; i++) {
            int bx = 330, by = 260 + i * 62, bw = 300, bh = 48;
            int sel = (ui->title_cursor == i);
            draw_panel(fb, bx, by, bw, bh, sel ? C_BTN_SEL : C_PAPER, sel ? C_BLUE : C_BORDER_OFF, 232);
            draw_utf8(fb, bx + (bw - measure_utf8(items[i])) / 2, by + 12, items[i], C_INK);
        }
    } else {
        for (int i = 0; i < g_active_actor_count; i++) {
            const VitaActor *a = &g_active_actors[i];
            if (a->char_id < 0 || g_loaded_char_ids[i] != a->char_id) continue;
            blit_rgba(fb, g_ch_buf[i], CH_W, CH_H,
                      (int)a->center_x_px - CH_W / 2,
                      (int)a->bottom_y_px - CH_H,
                      (a->flags & VITA_ACTOR_FLAG_FLIP) != 0,
                      (a->flags & VITA_ACTOR_FLAG_DIMMED) != 0);
        }
        const VitaStoryNode *n = story_node(story, ui->node_id);
        if (ui->mode == SCREEN_GAMEPLAY && n && !ui->hide_ui) {
            if (n->choice_count > 0 && ui->text_page + 1u >= ui->text_pages_total) {
                int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                for (int i = 0; i < cnt; i++) {
                    int bx = 180, by = 110 + i * 62, bw = 600, bh = 48;
                    int sel = (ui->choice_cursor == i);
                    draw_panel(fb, bx, by, bw, bh, sel ? C_BTN_SEL : C_PAPER, sel ? C_BLUE : C_BORDER_OFF, 236);
                    const uint32_t *cs = story_str(story, n->choice_off[i]);
                    if (cs) layout_cp_page(fb, bx + 20, by + 12, bw - 40, 26, cs, n->choice_len[i], C_INK, 1, 0, 1);
                }
            }
            if (n->speaker_len > 0) {
                const uint32_t *sp = story_str(story, n->speaker_off);
                draw_panel(fb, 42, 332, 280, 42, C_PAPER, C_BLUE, 240);
                if (sp) layout_cp_page(fb, 60, 340, 244, 24, sp, n->speaker_len, C_BLUE, 1, 0, 1);
            }
            draw_panel(fb, 42, 380, 876, 146, C_PAPER, C_BLUE, 224);
            if (n->text_len > 0) {
                const uint32_t *tx = story_str(story, n->text_off);
                if (tx) {
                    ui->text_pages_total = layout_cp_page(fb, 64, 394, 832, 32, tx, n->text_len,
                                                          C_INK, 3, ui->text_page, 1);
                }
            }
            const char *hint = (ui->locale == MNADV_LOCALE_ZH)
                ? "×/触控:推进  ○:隐藏  □:存档  △:语言  START:菜单"
                : "×/タッチ:決定  ○:非表示  □:保存  △:言語  START:メニュー";
            draw_utf8(fb, 64, 494, hint, C_MUTED);
        } else if (ui->mode == SCREEN_PAUSE) {
            fill_rect(fb, 0, 0, SCREEN_W, SCREEN_H, 0xFF000000u, 150);
            draw_panel(fb, 260, 84, 440, 376, C_PAPER, C_BLUE, 245);
            const char *ja[6] = { "ゲームに戻る", "セーブ", "ロード", "言語切替", "製品版 (QR)", "タイトルへ" };
            const char *zh[6] = { "继续游戏", "存档", "读档", "切换语言", "完整版 (QR)", "返回标题" };
            const char **opts = (ui->locale == MNADV_LOCALE_ZH) ? zh : ja;
            for (int i = 0; i < 6; i++) {
                int by = 108 + i * 54;
                int sel = (ui->pause_cursor == i);
                draw_panel(fb, 300, by, 360, 42, sel ? C_BTN_SEL : C_PAPER, sel ? C_BLUE : C_BORDER_OFF, 248);
                draw_utf8(fb, 480 - measure_utf8(opts[i]) / 2, by + 9, opts[i], C_INK);
            }
        } else if (ui->mode == SCREEN_STEAM_QR) {
            fill_rect(fb, 0, 0, SCREEN_W, SCREEN_H, 0xFF000000u, 160);
            draw_panel(fb, 110, 72, 740, 400, C_PAPER, C_BLUE, 248);
            if (ui->locale == MNADV_LOCALE_ZH) {
                draw_utf8(fb, 146, 108, "完整版指引", C_BLUE);
                draw_utf8(fb, 146, 164, "免费体验版（第1–2章）至此结束。", C_INK);
                draw_utf8(fb, 146, 206, "请扫描右侧二维码访问官方网站：", C_INK);
                draw_utf8(fb, 146, 396, "https://mc2.wawe.jp/", C_BLUE);
            } else {
                draw_utf8(fb, 146, 108, "製品版のご案内", C_BLUE);
                draw_utf8(fb, 146, 164, "無料体験版（第1・2章）はここまでです。", C_INK);
                draw_utf8(fb, 146, 206, "右のQRコードから公式サイトへ：", C_INK);
                draw_utf8(fb, 146, 396, "https://mc2.wawe.jp/", C_BLUE);
            }
            if (g_has_qr) {
                int qx = 610, qy = 136;
                for (int y = 0; y < QR_H; y++) {
                    memcpy(fb + (qy + y) * SCREEN_W + qx, g_qr_buf + y * QR_W, QR_W * 4u);
                }
            }
        }
    }

    if (ui->toast_msg && ui->toast_timer > 0) {
        int tw = measure_utf8(ui->toast_msg) + 32;
        int tx = (SCREEN_W - tw) / 2;
        draw_panel(fb, tx, 20, tw, 40, C_TOAST_BG, C_GOLD, 240);
        draw_utf8(fb, tx + 16, 28, ui->toast_msg, C_WHITE);
    }

    SceDisplayFrameBuf param;
    memset(&param, 0, sizeof(param));
    param.size = sizeof(param);
    param.base = fb;
    param.pitch = SCREEN_W;
    param.pixelformat = SCE_DISPLAY_PIXELFORMAT_A8B8G8R8;
    param.width = SCREEN_W;
    param.height = SCREEN_H;
    sceDisplaySetFrameBuf(&param, SCE_DISPLAY_SETBUF_NEXTFRAME);
    sceDisplayWaitVblankStart();
    g_fb_idx ^= 1;
}
