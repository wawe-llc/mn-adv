#include "render.h"

#include <conio.h>
#include <dos.h>
#include <i86.h>
#include <malloc.h>
#include <stdlib.h>
#include <string.h>

#define SCREEN_W 640
#define SCREEN_H 400
#define ROW_BYTES 80
#define PLANE_BYTES 32000UL
#define QR_SIZE 160
#define QR_ROW_BYTES 20
#define GLYPH_CELL 16
#define GLYPH_BYTES 32
#define GLYPH_CACHE_SZ 64

/* PC-98 VRAM 4 bitplanes: B=A800, R=B000, G=B800, I=E000 */
#define VRAM_B ((u8 __far *)MK_FP(0xA800, 0x0000))
#define VRAM_R ((u8 __far *)MK_FP(0xB000, 0x0000))
#define VRAM_G ((u8 __far *)MK_FP(0xB800, 0x0000))
#define VRAM_I ((u8 __far *)MK_FP(0xE000, 0x0000))

/* Curated 16-color palette indices matching pack_pc98.py */
#define C_BLACK  0
#define C_BLUE   1
#define C_PAPER  2
#define C_SEL    3
#define C_GOLD   4
#define C_INK    11
#define C_WHITE  15

static FILE *g_font_fp = NULL;
static u32 g_glyph_count = 0;
static u32 __far *g_cps = NULL;
static u32 g_glyph_data_off = 0;

typedef struct {
    u32 cp;
    u8 adv;
    u8 bits[GLYPH_BYTES];
    u16 stamp;
} GlyphCache;

static GlyphCache g_cache[GLYPH_CACHE_SZ];
static u16 g_stamp = 1;
static u8 g_io_buf[4000];
static u32 g_str_buf[PC98_MAX_STR];
static u32 g_ch_buf[64];
static int g_loaded_bg = -99;

static u32 rd_le32(const u8 *p) {
    return (u32)p[0] | ((u32)p[1] << 8) | ((u32)p[2] << 16) | ((u32)p[3] << 24);
}

static void vram_set_pixel_byte(u16 byte_off, u8 mask, u8 col) {
    u8 inv = (u8)(~mask);
    VRAM_B[byte_off] = (u8)((VRAM_B[byte_off] & inv) | ((col & 1u) ? mask : 0));
    VRAM_R[byte_off] = (u8)((VRAM_R[byte_off] & inv) | ((col & 2u) ? mask : 0));
    VRAM_G[byte_off] = (u8)((VRAM_G[byte_off] & inv) | ((col & 4u) ? mask : 0));
    VRAM_I[byte_off] = (u8)((VRAM_I[byte_off] & inv) | ((col & 8u) ? mask : 0));
}

static void fill_rect(int x, int y, int w, int h, u8 col) {
    int x0 = x < 0 ? 0 : x;
    int y0 = y < 0 ? 0 : y;
    int x1 = x + w > SCREEN_W ? SCREEN_W : x + w;
    int y1 = y + h > SCREEN_H ? SCREEN_H : y + h;
    int yy, bx, bx0 = x0 >> 3, bx1 = (x1 + 7) >> 3;
    u8 bval = (col & 1u) ? 0xFFu : 0;
    u8 rval = (col & 2u) ? 0xFFu : 0;
    u8 gval = (col & 4u) ? 0xFFu : 0;
    u8 ival = (col & 8u) ? 0xFFu : 0;
    for (yy = y0; yy < y1; yy++) {
        u16 row = (u16)(yy * ROW_BYTES);
        for (bx = bx0; bx < bx1; bx++) {
            VRAM_B[row + bx] = bval;
            VRAM_R[row + bx] = rval;
            VRAM_G[row + bx] = gval;
            VRAM_I[row + bx] = ival;
        }
    }
}

static void draw_panel(int x, int y, int w, int h, u8 bg, u8 border) {
    fill_rect(x, y, w, h, bg);
    fill_rect(x, y, w, 2, border);
    fill_rect(x, y + h - 2, w, 2, border);
    fill_rect(x, y, 8, h, border);
    fill_rect(x + w - 8, y, 8, h, border);
}

static void stream_bg_to_vram(const char *rel) {
    FILE *fp = pc98_open_data(rel);
    u8 __far *planes[4];
    int p;
    unsigned int k;
    if (!fp) { fill_rect(0, 0, SCREEN_W, SCREEN_H, C_BLUE); return; }
    planes[0] = VRAM_B; planes[1] = VRAM_R; planes[2] = VRAM_G; planes[3] = VRAM_I;
    for (p = 0; p < 4; p++) {
        for (k = 0; k < 8; k++) {
            if (fread(g_io_buf, 1, 4000, fp) != 4000) break;
            _fmemcpy(planes[p] + (u16)(k * 4000u), g_io_buf, 4000);
        }
    }
    fclose(fp);
}

static void load_palette(void) {
    FILE *fp = pc98_open_data("PALETTE.BIN");
    u8 pal[48];
    int i;
    outp(0x6A, 0x01); /* analog 16-color mode */
    if (!fp || fread(pal, 1, 48, fp) != 48) {
        if (fp) fclose(fp);
        return;
    }
    fclose(fp);
    for (i = 0; i < 16; i++) {
        outp(0xA8, i);
        outp(0xAA, pal[i * 3 + 1]); /* G */
        outp(0xAC, pal[i * 3 + 0]); /* R */
        outp(0xAE, pal[i * 3 + 2]); /* B */
    }
}

static int init_font(void) {
    u8 hdr[16];
    u32 i;
    u8 b[4];
    g_font_fp = pc98_open_data("FONT.BIN");
    if (!g_font_fp) return -1;
    if (fread(hdr, 1, 16, g_font_fp) != 16 || memcmp(hdr, "MNAF", 4) != 0 ||
        rd_le32(hdr + 4) != 1UL || rd_le32(hdr + 12) != GLYPH_CELL) {
        fclose(g_font_fp); g_font_fp = NULL; return -1;
    }
    g_glyph_count = rd_le32(hdr + 8);
    g_cps = (u32 __far *)_fmalloc((size_t)(g_glyph_count * 4UL));
    if (!g_cps) { fclose(g_font_fp); g_font_fp = NULL; return -1; }
    for (i = 0; i < g_glyph_count; i++) {
        if (fread(b, 1, 4, g_font_fp) != 4) return -1;
        g_cps[i] = rd_le32(b);
    }
    g_glyph_data_off = 16UL + g_glyph_count * 4UL;
    memset(g_cache, 0, sizeof(g_cache));
    return 0;
}

static const GlyphCache *get_glyph(u32 cp) {
    int i, victim = 0;
    u16 oldest = 0xFFFFu;
    u32 lo = 0, hi = g_glyph_count, mid;
    int found = -1;
    u8 rec[1 + GLYPH_BYTES];

    for (i = 0; i < GLYPH_CACHE_SZ; i++) {
        if (g_cache[i].stamp && g_cache[i].cp == cp) {
            g_cache[i].stamp = g_stamp++;
            return &g_cache[i];
        }
        if (g_cache[i].stamp < oldest) { oldest = g_cache[i].stamp; victim = i; }
    }
    while (lo < hi) {
        mid = lo + (hi - lo) / 2UL;
        if (g_cps[mid] == cp) { found = (int)mid; break; }
        if (g_cps[mid] < cp) lo = mid + 1UL; else hi = mid;
    }
    if (found < 0 || !g_font_fp) return NULL;
    fseek(g_font_fp, (long)(g_glyph_data_off + (u32)found * (1UL + GLYPH_BYTES)), SEEK_SET);
    if (fread(rec, 1, sizeof(rec), g_font_fp) != sizeof(rec)) return NULL;
    g_cache[victim].cp = cp;
    g_cache[victim].adv = rec[0];
    memcpy(g_cache[victim].bits, rec + 1, GLYPH_BYTES);
    g_cache[victim].stamp = g_stamp++;
    if (g_stamp == 0) g_stamp = 1;
    return &g_cache[victim];
}

static int draw_glyph(int x, int y, u32 cp, u8 col) {
    const GlyphCache *g = get_glyph(cp);
    int gy, bx;
    u8 shift = (u8)(x & 7);
    if (!g) return (cp < 128UL ? 8 : 16);
    bx = x >> 3;
    for (gy = 0; gy < GLYPH_CELL; gy++) {
        int dy = y + gy;
        u16 row;
        u8 b0, b1;
        if (dy < 0 || dy >= SCREEN_H) continue;
        row = (u16)(dy * ROW_BYTES);
        b0 = g->bits[gy * 2];
        b1 = g->bits[gy * 2 + 1];
        if (shift == 0) {
            if (bx >= 0 && bx < ROW_BYTES) vram_set_pixel_byte(row + bx, b0, col);
            if (bx + 1 >= 0 && bx + 1 < ROW_BYTES) vram_set_pixel_byte(row + bx + 1, b1, col);
        } else {
            u8 m0 = (u8)(b0 >> shift);
            u8 m1 = (u8)((b0 << (8 - shift)) | (b1 >> shift));
            u8 m2 = (u8)(b1 << (8 - shift));
            if (bx >= 0 && bx < ROW_BYTES && m0) vram_set_pixel_byte(row + bx, m0, col);
            if (bx + 1 >= 0 && bx + 1 < ROW_BYTES && m1) vram_set_pixel_byte(row + bx + 1, m1, col);
            if (bx + 2 >= 0 && bx + 2 < ROW_BYTES && m2) vram_set_pixel_byte(row + bx + 2, m2, col);
        }
    }
    return (int)g->adv;
}

static u32 next_utf8(const char **p) {
    const u8 *s = (const u8 *)(*p);
    if (!*s) return 0;
    if (*s < 0x80) { (*p)++; return *s; }
    if ((*s & 0xE0) == 0xC0 && s[1]) { u32 cp = ((*s & 0x1FUL) << 6) | (s[1] & 0x3FUL); *p += 2; return cp; }
    if ((*s & 0xF0) == 0xE0 && s[1] && s[2]) { u32 cp = ((*s & 0x0FUL) << 12) | ((s[1] & 0x3FUL) << 6) | (s[2] & 0x3FUL); *p += 3; return cp; }
    (*p)++; return '?';
}

static void draw_utf8(int x, int y, const char *s, u8 col) {
    const char *p = s; u32 cp;
    while ((cp = next_utf8(&p)) != 0) x += draw_glyph(x, y, cp, col);
}

static u32 layout_cps(int x, int y, int max_w, int line_h, const u32 *cps, u32 len,
                      u8 col, int max_lines, u32 target_page, int do_draw) {
    int cx = x, line = 0; u32 page = 0, i;
    for (i = 0; i < len; i++) {
        u32 cp = cps[i];
        int adv;
        const GlyphCache *g;
        if (cp == 10UL) { cx = x; line++; if (line >= max_lines) { line = 0; page++; } continue; }
        g = get_glyph(cp);
        adv = g ? (int)g->adv : (cp < 128UL ? 8 : 16);
        if (cx > x && cx + adv > x + max_w) { cx = x; line++; if (line >= max_lines) { line = 0; page++; } }
        if (do_draw && page == target_page) draw_glyph(cx, y + line * line_h, cp, col);
        cx += adv;
    }
    if (cx == x && line == 0 && page > 0) return page;
    return page + 1UL;
}

static void draw_qr(int x0, int y0) {
    FILE *fp = pc98_open_data("STEAMQR.RAW");
    u8 rowbuf[QR_ROW_BYTES];
    int y, bx;
    if (!fp) return;
    fill_rect(x0 - 8, y0 - 8, QR_SIZE + 16, QR_SIZE + 16, C_WHITE);
    for (y = 0; y < QR_SIZE; y++) {
        if (fread(rowbuf, 1, QR_ROW_BYTES, fp) != QR_ROW_BYTES) break;
        for (bx = 0; bx < QR_ROW_BYTES; bx++) {
            vram_set_pixel_byte((u16)((y0 + y) * ROW_BYTES + (x0 >> 3) + bx), rowbuf[bx], C_BLACK);
        }
    }
    fclose(fp);
}

int render_init(void) {
    union REGS r;
    if (init_font() != 0) return -1;
    memset(&r, 0, sizeof(r));
    r.h.ah = 0x42; r.h.ch = 0xC0; /* 640x400 16-color */
    int86(0x18, &r, &r);
    r.h.ah = 0x0D; /* text OFF */
    int86(0x18, &r, &r);
    r.h.ah = 0x40; /* graphics ON */
    int86(0x18, &r, &r);
    load_palette();
    return 0;
}

void render_shutdown(void) {
    union REGS r;
    memset(&r, 0, sizeof(r));
    r.h.ah = 0x41; int86(0x18, &r, &r); /* graphics OFF */
    r.h.ah = 0x0C; int86(0x18, &r, &r); /* text ON */
    if (g_font_fp) { fclose(g_font_fp); g_font_fp = NULL; }
    if (g_cps) { _ffree(g_cps); g_cps = NULL; }
}

void render_load_title(void) {
    stream_bg_to_vram("TITLEBG.RAW");
    g_loaded_bg = -1;
}

void render_draw(Pc98Story *story, Pc98UiState *ui, const Pc98StoryNode *node) {
    int i;
    if (ui->mode == SCREEN_TITLE) {
        const char *ja[4] = { "はじめから", "つづきから", "言語：日本語", "製品版 (QR)" };
        const char *zh[4] = { "开始游戏", "继续游戏", "语言：中文", "完整版 (QR)" };
        const char **items = (ui->locale == MNADV_LOCALE_ZH) ? zh : ja;
        stream_bg_to_vram("TITLEBG.RAW");
        for (i = 0; i < 4; i++) {
            int sel = (ui->title_cursor == i);
            draw_panel(192, 184 + i * 44, 256, 36, sel ? C_SEL : C_PAPER, sel ? C_BLUE : C_INK);
            draw_utf8(248, 194 + i * 44, items[i], sel ? C_BLUE : C_INK);
        }
    } else if (ui->mode == SCREEN_GAMEPLAY && node) {
        if (node->bg_id >= 0 && node->bg_id != g_loaded_bg) {
            char rel[32];
            sprintf(rel, "BG/BG%03d.RAW", node->bg_id);
            stream_bg_to_vram(rel);
            g_loaded_bg = node->bg_id;
        }
        if (!ui->hide_ui) {
            u32 tlen = story_read_str(story, node->text_off, node->text_len, g_str_buf, PC98_MAX_STR);
            ui->text_pages_total = layout_cps(40, 296, 560, 22, g_str_buf, tlen, C_INK, 3, 0, 0);

            if (node->choice_count > 0 && ui->text_page + 1UL >= ui->text_pages_total) {
                int cnt = node->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : node->choice_count;
                for (i = 0; i < cnt; i++) {
                    int sel = (ui->choice_cursor == i);
                    u32 clen = story_read_str(story, node->choice_off[i], node->choice_len[i], g_ch_buf, 64);
                    draw_panel(96, 68 + i * 44, 448, 36, sel ? C_SEL : C_PAPER, sel ? C_BLUE : C_INK);
                    layout_cps(112, 78 + i * 44, 416, 20, g_ch_buf, clen, sel ? C_BLUE : C_INK, 1, 0, 1);
                }
            }
            if (node->speaker_len > 0) {
                u32 slen = story_read_str(story, node->speaker_off, node->speaker_len, g_ch_buf, 64);
                draw_panel(24, 250, 208, 30, C_BLUE, C_GOLD);
                layout_cps(40, 257, 176, 18, g_ch_buf, slen, C_WHITE, 1, 0, 1);
            }
            draw_panel(24, 282, 592, 108, C_PAPER, C_BLUE);
            layout_cps(40, 296, 560, 22, g_str_buf, tlen, C_INK, 3, ui->text_page, 1);
            draw_utf8(40, 366,
                      (ui->locale == MNADV_LOCALE_ZH)
                          ? "Enter:推进 H:隐藏 S:存档 L:语言 Esc:菜单"
                          : "Enter:決定 H:隠す S:保存 L:言語 Esc:メニュー",
                      C_BLUE);
        }
    } else if (ui->mode == SCREEN_PAUSE) {
        const char *ja[6] = { "ゲームに戻る", "セーブ", "ロード", "言語切替", "製品版 (QR)", "タイトルへ" };
        const char *zh[6] = { "继续游戏", "存档", "读档", "切换语言", "完整版 (QR)", "返回标题" };
        const char **opts = (ui->locale == MNADV_LOCALE_ZH) ? zh : ja;
        draw_panel(192, 52, 256, 296, C_PAPER, C_BLUE);
        for (i = 0; i < 6; i++) {
            int sel = (ui->pause_cursor == i);
            draw_panel(216, 70 + i * 44, 208, 34, sel ? C_SEL : C_PAPER, sel ? C_BLUE : C_INK);
            draw_utf8(248, 79 + i * 44, opts[i], sel ? C_BLUE : C_INK);
        }
    } else if (ui->mode == SCREEN_QR) {
        draw_panel(48, 60, 544, 280, C_PAPER, C_BLUE);
        if (ui->locale == MNADV_LOCALE_ZH) {
            draw_utf8(80, 98, "完整版指引", C_BLUE);
            draw_utf8(80, 140, "免费体验版（第1–2章）结束", C_INK);
            draw_utf8(80, 174, "请扫描右侧二维码访问官网：", C_INK);
        } else {
            draw_utf8(80, 98, "製品版のご案内", C_BLUE);
            draw_utf8(80, 140, "無料体験版（第1・2章）は終了です", C_INK);
            draw_utf8(80, 174, "右のQRコードをスキャン：", C_INK);
        }
        draw_utf8(80, 290, "https://mc2.wawe.jp/", C_BLUE);
        draw_qr(400, 120);
    }

    if (ui->toast_timer > 0 && ui->toast_msg) {
        draw_panel(224, 16, 192, 32, C_BLUE, C_GOLD);
        draw_utf8(240, 24, ui->toast_msg, C_WHITE);
    }
}
