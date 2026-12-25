#include "render.h"

#include <graphics/gfxbase.h>
#include <proto/exec.h>
#include <proto/graphics.h>
#include <proto/intuition.h>
#include <stdlib.h>
#include <string.h>

#define SCREEN_W 320
#define SCREEN_H 256
#define DEPTH    5
#define CH_W     120
#define CH_H     220
#define LOGO_W   180
#define LOGO_H   72
#define QR_W     120
#define QR_H     120
#define GLYPH_CELL  12
#define GLYPH_BYTES ((GLYPH_CELL * GLYPH_CELL) / 4)

/* Dedicated UI indices 24..31 matching pack_amiga.py */
#define C_PAPER  24
#define C_INK    25
#define C_BLUE   26
#define C_SEL    27
#define C_GOLD   28
#define C_TOAST  29
#define C_WHITE  30
#define C_BLACK  31
#define C_TRANSP 255

struct IntuitionBase *IntuitionBase = NULL;
struct GfxBase *GfxBase = NULL;
static struct Screen *g_scr = NULL;
static struct Window *g_win = NULL;

static uint8_t *g_fb = NULL;
static uint8_t *g_bg = NULL;
static uint8_t *g_logo = NULL;
static uint8_t *g_qr = NULL;
static uint8_t *g_ch[MNADV_MAX_ACTORS];

static int g_has_logo = 0;
static int g_has_qr = 0;
static int g_loaded_bg = -99;
static int g_loaded_ch[MNADV_MAX_ACTORS] = { -99, -99, -99 };
static AmigaActor g_actors[MNADV_MAX_ACTORS];
static int g_actor_cnt = 0;

typedef struct {
    uint8_t advance;
    int8_t off_x;
    int8_t off_y;
    uint8_t pad;
    uint8_t bitmap[GLYPH_BYTES];
} GlyphRec;

static uint32_t g_glyph_count = 0;
static uint32_t *g_cps = NULL;
static GlyphRec *g_glyphs = NULL;

static uint32_t rd_le32(const uint8_t *p) {
    return (uint32_t)p[0] | ((uint32_t)p[1] << 8) |
           ((uint32_t)p[2] << 16) | ((uint32_t)p[3] << 24);
}

static int load_raw(const char *rel, uint8_t *dst, size_t bytes) {
    FILE *fp = amiga_open_data(rel);
    if (!fp) return -1;
    size_t rd = fread(dst, 1, bytes, fp);
    fclose(fp);
    return (rd == bytes) ? 0 : -1;
}

static int load_font_bin(const char *rel) {
    FILE *fp = amiga_open_data(rel);
    if (!fp) return -1;
    uint8_t hdr[16];
    if (fread(hdr, 1, sizeof(hdr), fp) != sizeof(hdr) ||
        memcmp(hdr, "MNAF", 4) != 0 || rd_le32(hdr + 4) != 1u ||
        rd_le32(hdr + 12) != GLYPH_CELL) {
        fclose(fp);
        return -1;
    }
    uint32_t count = rd_le32(hdr + 8);
    g_cps = (uint32_t *)malloc(count * sizeof(uint32_t));
    g_glyphs = (GlyphRec *)malloc(count * sizeof(GlyphRec));
    if (!g_cps || !g_glyphs) { fclose(fp); return -1; }
    for (uint32_t i = 0; i < count; i++) {
        uint8_t b[4];
        if (fread(b, 1, 4, fp) != 4) { fclose(fp); return -1; }
        g_cps[i] = rd_le32(b);
    }
    if (fread(g_glyphs, sizeof(GlyphRec), count, fp) != count) { fclose(fp); return -1; }
    fclose(fp);
    g_glyph_count = count;
    return 0;
}

static const GlyphRec *find_glyph(uint32_t cp) {
    uint32_t lo = 0, hi = g_glyph_count;
    while (lo < hi) {
        uint32_t mid = lo + (hi - lo) / 2u;
        uint32_t m = g_cps[mid];
        if (m == cp) return &g_glyphs[mid];
        if (m < cp) lo = mid + 1u; else hi = mid;
    }
    return NULL;
}

static int glyph_adv(uint32_t cp) {
    const GlyphRec *g = find_glyph(cp);
    return g ? (int)g->advance : (cp < 128 ? 5 : 11);
}

static int draw_glyph(int x, int y, uint32_t cp, uint8_t col) {
    const GlyphRec *g = find_glyph(cp);
    if (!g) return (cp < 128 ? 5 : 11);
    for (int gy = 0; gy < GLYPH_CELL; gy++) {
        int dy = y + gy;
        if (dy < 0 || dy >= SCREEN_H) continue;
        uint8_t *row = g_fb + dy * SCREEN_W;
        for (int gx = 0; gx < GLYPH_CELL; gx++) {
            int dx = x + gx;
            if (dx < 0 || dx >= SCREEN_W) continue;
            int idx = gy * GLYPH_CELL + gx;
            uint8_t lv = (g->bitmap[idx >> 2] >> (6 - ((idx & 3) << 1))) & 3u;
            if (lv >= 2u) row[dx] = col;
        }
    }
    return (int)g->advance;
}

static void fill_rect(int x, int y, int w, int h, uint8_t col) {
    int x0 = x < 0 ? 0 : x, y0 = y < 0 ? 0 : y;
    int x1 = x + w > SCREEN_W ? SCREEN_W : x + w;
    int y1 = y + h > SCREEN_H ? SCREEN_H : y + h;
    for (int yy = y0; yy < y1; yy++) memset(g_fb + yy * SCREEN_W + x0, col, (size_t)(x1 - x0));
}

static void draw_panel(int x, int y, int w, int h, uint8_t bg, uint8_t border) {
    fill_rect(x, y, w, h, bg);
    fill_rect(x, y, w, 1, border);
    fill_rect(x, y + h - 1, w, 1, border);
    fill_rect(x, y, 1, h, border);
    fill_rect(x + w - 1, y, 1, h, border);
}

static uint32_t next_utf8(const char **p) {
    const unsigned char *s = (const unsigned char *)(*p);
    if (!*s) return 0;
    if (*s < 0x80) { (*p)++; return *s; }
    if ((*s & 0xE0) == 0xC0 && s[1]) { uint32_t cp = ((*s & 0x1Fu) << 6) | (s[1] & 0x3Fu); *p += 2; return cp; }
    if ((*s & 0xF0) == 0xE0 && s[1] && s[2]) { uint32_t cp = ((*s & 0x0Fu) << 12) | ((s[1] & 0x3Fu) << 6) | (s[2] & 0x3Fu); *p += 3; return cp; }
    (*p)++; return '?';
}

static int measure_utf8(const char *s) {
    int w = 0; const char *p = s; uint32_t cp;
    while ((cp = next_utf8(&p)) != 0) w += glyph_adv(cp);
    return w;
}

static void draw_utf8(int x, int y, const char *s, uint8_t col) {
    const char *p = s; uint32_t cp;
    while ((cp = next_utf8(&p)) != 0) x += draw_glyph(x, y, cp, col);
}

static uint32_t layout_cp_page(int x, int y, int max_w, int line_h,
                               const uint32_t *cps, uint32_t len, uint8_t col,
                               int max_lines, uint32_t target_page, int do_draw) {
    int cx = x, line = 0; uint32_t page = 0;
    for (uint32_t i = 0; i < len; i++) {
        uint32_t cp = cps[i];
        if (cp == '\n') { cx = x; line++; if (line >= max_lines) { line = 0; page++; } continue; }
        int adv = glyph_adv(cp);
        if (cx > x && cx + adv > x + max_w) { cx = x; line++; if (line >= max_lines) { line = 0; page++; } }
        if (do_draw && page == target_page) draw_glyph(cx, y + line * line_h, cp, col);
        cx += adv;
    }
    if (cx == x && line == 0 && page > 0) return page;
    return page + 1u;
}

static void blit_sprite(const uint8_t *src, int sw, int sh, int x0, int y0, int flip) {
    for (int sy = 0; sy < sh; sy++) {
        int dy = y0 + sy;
        if (dy < 0 || dy >= SCREEN_H) continue;
        uint8_t *dst = g_fb + dy * SCREEN_W;
        for (int sx = 0; sx < sw; sx++) {
            int dx = x0 + (flip ? (sw - 1 - sx) : sx);
            if (dx < 0 || dx >= SCREEN_W) continue;
            uint8_t px = src[sy * sw + sx];
            if (px != C_TRANSP) dst[dx] = px;
        }
    }
}

static void present_chunky_to_planar(void) {
    struct BitMap *bm = g_scr->RastPort.BitMap;
    uint16_t bpr = bm->BytesPerRow;
    for (int y = 0; y < SCREEN_H; y++) {
        const uint8_t *src = g_fb + y * SCREEN_W;
        uint32_t row_off = (uint32_t)y * bpr;
        for (int bx = 0; bx < SCREEN_W / 8; bx++) {
            uint8_t p0 = 0, p1 = 0, p2 = 0, p3 = 0, p4 = 0;
            for (int bit = 0; bit < 8; bit++) {
                uint8_t px = src[bx * 8 + bit];
                uint8_t m = (uint8_t)(0x80u >> bit);
                if (px & 1u) p0 |= m;
                if (px & 2u) p1 |= m;
                if (px & 4u) p2 |= m;
                if (px & 8u) p3 |= m;
                if (px & 16u) p4 |= m;
            }
            bm->Planes[0][row_off + bx] = p0;
            bm->Planes[1][row_off + bx] = p1;
            bm->Planes[2][row_off + bx] = p2;
            bm->Planes[3][row_off + bx] = p3;
            bm->Planes[4][row_off + bx] = p4;
        }
    }
}

int render_init(void) {
    IntuitionBase = (struct IntuitionBase *)OpenLibrary((STRPTR)"intuition.library", 37);
    GfxBase = (struct GfxBase *)OpenLibrary((STRPTR)"graphics.library", 37);
    if (!IntuitionBase || !GfxBase) return -1;

    g_fb = (uint8_t *)malloc(SCREEN_W * SCREEN_H);
    g_bg = (uint8_t *)malloc(SCREEN_W * SCREEN_H);
    g_logo = (uint8_t *)malloc(LOGO_W * LOGO_H);
    g_qr = (uint8_t *)malloc(QR_W * QR_H);
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) g_ch[i] = (uint8_t *)malloc(CH_W * CH_H);
    if (!g_fb || !g_bg || !g_logo || !g_qr) return -1;
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) if (!g_ch[i]) return -1;

    if (load_font_bin("FONT.BIN") != 0) return -1;
    g_has_logo = (load_raw("TITLELG.RAW", g_logo, LOGO_W * LOGO_H) == 0);
    g_has_qr = (load_raw("STEAMQR.RAW", g_qr, QR_W * QR_H) == 0);

    g_scr = OpenScreenTags(NULL,
        SA_Width, SCREEN_W,
        SA_Height, SCREEN_H,
        SA_Depth, DEPTH,
        SA_ShowTitle, FALSE,
        SA_Quiet, TRUE,
        SA_Type, CUSTOMSCREEN,
        TAG_DONE);
    if (!g_scr) return -1;

    g_win = OpenWindowTags(NULL,
        WA_CustomScreen, (ULONG)g_scr,
        WA_Left, 0,
        WA_Top, 0,
        WA_Width, SCREEN_W,
        WA_Height, SCREEN_H,
        WA_Borderless, TRUE,
        WA_Backdrop, TRUE,
        WA_Activate, TRUE,
        WA_IDCMP, IDCMP_RAWKEY,
        TAG_DONE);
    if (!g_win) return -1;

    uint8_t pal[96];
    if (load_raw("PALETTE.BIN", pal, sizeof(pal)) == 0) {
        for (int i = 0; i < 32; i++) {
            SetRGB4(&g_scr->ViewPort, i, pal[i * 3] >> 4, pal[i * 3 + 1] >> 4, pal[i * 3 + 2] >> 4);
        }
    }
    return 0;
}

void render_shutdown(void) {
    if (g_win) { CloseWindow(g_win); g_win = NULL; }
    if (g_scr) { CloseScreen(g_scr); g_scr = NULL; }
    free(g_fb); free(g_bg); free(g_logo); free(g_qr);
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) free(g_ch[i]);
    free(g_cps); free(g_glyphs);
    if (GfxBase) { CloseLibrary((struct Library *)GfxBase); GfxBase = NULL; }
    if (IntuitionBase) { CloseLibrary((struct Library *)IntuitionBase); IntuitionBase = NULL; }
}

struct Window *render_window(void) { return g_win; }

void render_load_title(void) {
    if (load_raw("TITLEBG.RAW", g_bg, SCREEN_W * SCREEN_H) != 0) memset(g_bg, C_BLUE, SCREEN_W * SCREEN_H);
    g_loaded_bg = -1;
    g_actor_cnt = 0;
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) g_loaded_ch[i] = -99;
}

void render_sync_scene(const AmigaStory *story, const AmigaUiState *ui) {
    const AmigaStoryNode *n = story_node(story, ui->node_id);
    if (!n) return;
    if (n->bg_id >= 0 && n->bg_id != g_loaded_bg) {
        char rel[32];
        snprintf(rel, sizeof(rel), "BG/BG%03d.RAW", n->bg_id);
        if (load_raw(rel, g_bg, SCREEN_W * SCREEN_H) == 0) g_loaded_bg = n->bg_id;
    }
    int cnt = n->actor_count > MNADV_MAX_ACTORS ? MNADV_MAX_ACTORS : n->actor_count;
    g_actor_cnt = cnt;
    for (int i = 0; i < cnt; i++) {
        g_actors[i] = n->actors[i];
        int cid = n->actors[i].char_id;
        if (cid >= 0 && cid != g_loaded_ch[i]) {
            char rel[32];
            snprintf(rel, sizeof(rel), "CH/CH%03d.RAW", cid);
            if (load_raw(rel, g_ch[i], CH_W * CH_H) == 0) g_loaded_ch[i] = cid;
        }
    }
}

uint32_t render_count_text_pages(const AmigaStory *story, uint32_t node_id) {
    const AmigaStoryNode *n = story_node(story, node_id);
    if (!n || n->text_len == 0) return 1u;
    const uint32_t *tx = story_str(story, n->text_off);
    if (!tx) return 1u;
    return layout_cp_page(14, 182, 292, 16, tx, n->text_len, C_INK, 3, 0, 0);
}

void render_frame(const AmigaStory *story, AmigaUiState *ui) {
    memcpy(g_fb, g_bg, SCREEN_W * SCREEN_H);

    if (ui->mode == SCREEN_TITLE) {
        if (g_has_logo) blit_sprite(g_logo, LOGO_W, LOGO_H, (SCREEN_W - LOGO_W) / 2, 18, 0);
        const char *ja[4] = { "はじめから", "つづきから", "言語：日本語", "製品版 (QR)" };
        const char *zh[4] = { "开始游戏", "继续游戏", "语言：中文", "完整版 (QR)" };
        const char **items = (ui->locale == MNADV_LOCALE_ZH) ? zh : ja;
        for (int i = 0; i < 4; i++) {
            int bx = 86, by = 112 + i * 32, bw = 148, bh = 24;
            int sel = (ui->title_cursor == i);
            draw_panel(bx, by, bw, bh, sel ? C_SEL : C_PAPER, sel ? C_BLUE : C_INK);
            draw_utf8(bx + (bw - measure_utf8(items[i])) / 2, by + 6, items[i], sel ? C_BLUE : C_INK);
        }
    } else {
        for (int i = 0; i < g_actor_cnt; i++) {
            const AmigaActor *a = &g_actors[i];
            if (a->char_id < 0 || g_loaded_ch[i] != a->char_id) continue;
            blit_sprite(g_ch[i], CH_W, CH_H, (int)a->center_x_px - CH_W / 2, (int)a->bottom_y_px - CH_H, (a->flags & AMIGA_ACTOR_FLAG_FLIP) != 0);
        }
        const AmigaStoryNode *n = story_node(story, ui->node_id);
        if (ui->mode == SCREEN_GAMEPLAY && n && !ui->hide_ui) {
            if (n->choice_count > 0 && ui->text_page + 1u >= ui->text_pages_total) {
                int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                for (int i = 0; i < cnt; i++) {
                    int bx = 24, by = 40 + i * 28, bw = 272, bh = 22;
                    int sel = (ui->choice_cursor == i);
                    draw_panel(bx, by, bw, bh, sel ? C_SEL : C_PAPER, sel ? C_BLUE : C_INK);
                    const uint32_t *cs = story_str(story, n->choice_off[i]);
                    if (cs) layout_cp_page(bx + 8, by + 5, bw - 16, 13, cs, n->choice_len[i], sel ? C_BLUE : C_INK, 1, 0, 1);
                }
            }
            if (n->speaker_len > 0) {
                const uint32_t *sp = story_str(story, n->speaker_off);
                draw_panel(8, 158, 114, 17, C_BLUE, C_GOLD);
                if (sp) layout_cp_page(14, 160, 102, 13, sp, n->speaker_len, C_WHITE, 1, 0, 1);
            }
            draw_panel(8, 176, 304, 72, C_PAPER, C_BLUE);
            if (n->text_len > 0) {
                const uint32_t *tx = story_str(story, n->text_off);
                if (tx) ui->text_pages_total = layout_cp_page(14, 182, 292, 16, tx, n->text_len, C_INK, 3, ui->text_page, 1);
            }
            const char *hint = (ui->locale == MNADV_LOCALE_ZH)
                ? "Ret:推进 H:隐藏 S:存档 L:语言 Esc:菜单"
                : "Ret:決定 H:隠す S:保存 L:言語 Esc:メニュー";
            draw_utf8(14, 232, hint, C_BLUE);
        } else if (ui->mode == SCREEN_PAUSE) {
            draw_panel(78, 36, 164, 184, C_PAPER, C_BLUE);
            const char *ja[6] = { "ゲームに戻る", "セーブ", "ロード", "言語切替", "製品版 (QR)", "タイトルへ" };
            const char *zh[6] = { "继续游戏", "存档", "读档", "切换语言", "完整版 (QR)", "返回标题" };
            const char **opts = (ui->locale == MNADV_LOCALE_ZH) ? zh : ja;
            for (int i = 0; i < 6; i++) {
                int by = 48 + i * 27;
                int sel = (ui->pause_cursor == i);
                draw_panel(92, by, 136, 21, sel ? C_SEL : C_PAPER, sel ? C_BLUE : C_INK);
                draw_utf8(160 - measure_utf8(opts[i]) / 2, by + 5, opts[i], sel ? C_BLUE : C_INK);
            }
        } else if (ui->mode == SCREEN_QR) {
            draw_panel(14, 34, 292, 188, C_PAPER, C_BLUE);
            if (ui->locale == MNADV_LOCALE_ZH) {
                draw_utf8(26, 56, "完整版指引", C_BLUE);
                draw_utf8(26, 86, "免费体验版(1-2章)结束", C_INK);
                draw_utf8(26, 110, "扫描右侧二维码：", C_INK);
            } else {
                draw_utf8(26, 56, "製品版のご案内", C_BLUE);
                draw_utf8(26, 86, "無料体験版(1・2章)終了", C_INK);
                draw_utf8(26, 110, "右のQRをスキャン：", C_INK);
            }
            draw_utf8(26, 194, "https://mc2.wawe.jp/", C_BLUE);
            if (g_has_qr) {
                for (int y = 0; y < QR_H; y++) memcpy(g_fb + (66 + y) * SCREEN_W + 174, g_qr + y * QR_W, QR_W);
            }
        }
    }

    if (ui->toast_msg && ui->toast_timer > 0) {
        int tw = measure_utf8(ui->toast_msg) + 16;
        int tx = (SCREEN_W - tw) / 2;
        draw_panel(tx, 8, tw, 17, C_TOAST, C_GOLD);
        draw_utf8(tx + 8, 11, ui->toast_msg, C_WHITE);
    }

    WaitTOF();
    present_chunky_to_planar();
}
