#include "render.h"
#include "paths.h"

#include <pspkernel.h>
#include <pspdisplay.h>
#include <pspgu.h>
#include <malloc.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define SCR_W      480
#define SCR_H      272
#define BUF_W      512

#define BG_TEX_W   512
#define BG_TEX_H   512
#define BG_FILE_SZ (512 * 272 * 2)
#define BG_TEX_SZ  (BG_TEX_W * BG_TEX_H * 2)

#define LOGO_TEX_W  512
#define LOGO_TEX_H  128
#define LOGO_TEX_SZ (LOGO_TEX_W * LOGO_TEX_H * 2)

#define CH_TEX_W   256
#define CH_TEX_H   256
#define CH_TEX_SZ  (CH_TEX_W * CH_TEX_H * 2)

#define UI_TEX_W   512
#define UI_TEX_H   512
#define UI_TEX_SZ  (UI_TEX_W * UI_TEX_H * 2)

#define QR_TEX_W   256
#define QR_TEX_H   256
#define QR_TEX_SZ  (QR_TEX_W * QR_TEX_H * 2)

#define GLYPH_CELL 16
#define GLYPH_PACKED_BYTES 128

#define ABGR4(a,r,g,b) ((uint16_t)((((a) & 0xFu) << 12) | (((b) & 0xFu) << 8) | (((g) & 0xFu) << 4) | ((r) & 0xFu)))
#define BGR12(r,g,b)   ((uint16_t)((((b) & 0xFu) << 8) | (((g) & 0xFu) << 4) | ((r) & 0xFu)))

#define C4_TRANSP     ABGR4(0, 0, 0, 0)
#define C4_WHITE      ABGR4(15, 15, 15, 15)
#define C4_PAPER      ABGR4(14, 15, 15, 13)
#define C4_PAPER_SOL  ABGR4(15, 15, 15, 13)
#define C4_BTN_SEL    ABGR4(15, 15, 14, 10)
#define C4_BLUE       ABGR4(15, 2, 4, 7)
#define C4_BORDER_MID ABGR4(15, 6, 7, 9)
#define C4_DIM_SCRIM  ABGR4(9, 0, 0, 0)
#define C4_TOAST_BG   ABGR4(14, 1, 2, 4)
#define C4_GOLD       ABGR4(15, 13, 10, 4)

#define R12_WHITE     BGR12(15, 15, 15)
#define R12_BLUE      BGR12(2, 4, 7)
#define R12_INK       BGR12(1, 2, 4)
#define R12_MUTED     BGR12(5, 6, 7)

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t version;
    uint32_t glyph_count;
    uint32_t line_height;
} PspFontHeader;

typedef struct __attribute__((packed)) {
    uint32_t codepoint;
    uint8_t advance;
    int8_t bearing_x;
    int8_t bearing_y;
    uint8_t pad;
    uint8_t bitmap[GLYPH_PACKED_BYTES];
} PspGlyph;

typedef struct {
    float u, v;
    uint32_t color;
    float x, y, z;
} GuVertex2D;

static unsigned int __attribute__((aligned(16))) g_gu_list[65536];

static uint16_t *g_tex_bg = NULL;
static uint16_t *g_tex_logo = NULL;
static uint16_t *g_tex_actors[MNADV_MAX_ACTORS] = { NULL, NULL, NULL };
static uint16_t *g_tex_ui = NULL;
static uint16_t *g_tex_qr = NULL;

static PspFontHeader g_font_hdr;
static PspGlyph *g_glyphs = NULL;

static int g_loaded_bg_id = -99;
static int g_loaded_char_ids[MNADV_MAX_ACTORS] = { -99, -99, -99 };
static int g_active_actor_count = 0;
static PspActor g_active_actors[MNADV_MAX_ACTORS];

static int load_raw_file(const char *rel, void *dst, size_t read_bytes, size_t total_buf_bytes) {
    char path[300];
    psp_data_path(path, sizeof(path), rel);
    FILE *f = fopen(path, "rb");
    if (!f) return -1;
    size_t rd = fread(dst, 1, read_bytes, f);
    fclose(f);
    if (rd != read_bytes) return -1;
    sceKernelDcacheWritebackRange(dst, total_buf_bytes);
    return 0;
}

static int load_font_bin(const char *rel) {
    char path[300];
    psp_data_path(path, sizeof(path), rel);
    FILE *f = fopen(path, "rb");
    if (!f) return -1;

    if (fread(&g_font_hdr, sizeof(g_font_hdr), 1, f) != 1 ||
        memcmp(g_font_hdr.magic, "MC2F", 4) != 0) {
        fclose(f);
        return -1;
    }
    g_glyphs = (PspGlyph *)malloc((size_t)g_font_hdr.glyph_count * sizeof(PspGlyph));
    if (!g_glyphs) {
        fclose(f);
        return -1;
    }
    if (fread(g_glyphs, sizeof(PspGlyph), g_font_hdr.glyph_count, f) != g_font_hdr.glyph_count) {
        free(g_glyphs);
        g_glyphs = NULL;
        fclose(f);
        return -1;
    }
    fclose(f);
    return 0;
}

static const PspGlyph *find_glyph(uint32_t cp) {
    if (!g_glyphs || g_font_hdr.glyph_count == 0) return NULL;
    uint32_t lo = 0, hi = g_font_hdr.glyph_count;
    while (lo < hi) {
        uint32_t mid = lo + ((hi - lo) >> 1);
        uint32_t m_cp = g_glyphs[mid].codepoint;
        if (m_cp == cp) return &g_glyphs[mid];
        if (m_cp < cp) lo = mid + 1;
        else hi = mid;
    }
    return NULL;
}

static inline uint16_t blend_4bit(uint16_t dst, uint16_t fg_bgr12, uint32_t a4) {
    if (a4 == 0) return dst;
    if (a4 == 15) return (uint16_t)(0xF000u | fg_bgr12);
    uint32_t da = (dst >> 12) & 0xFu;
    uint32_t db = (dst >> 8) & 0xFu;
    uint32_t dg = (dst >> 4) & 0xFu;
    uint32_t dr = dst & 0xFu;
    uint32_t fb = (fg_bgr12 >> 8) & 0xFu;
    uint32_t fg = (fg_bgr12 >> 4) & 0xFu;
    uint32_t fr = fg_bgr12 & 0xFu;
    uint32_t inv = 15u - a4;
    uint32_t oa = a4 + ((da * inv) / 15u);
    uint32_t ob = (fb * a4 + db * inv) / 15u;
    uint32_t og = (fg * a4 + dg * inv) / 15u;
    uint32_t or_ = (fr * a4 + dr * inv) / 15u;
    if (oa > 15u) oa = 15u;
    if (ob > 15u) ob = 15u;
    if (og > 15u) og = 15u;
    if (or_ > 15u) or_ = 15u;
    return (uint16_t)((oa << 12) | (ob << 8) | (og << 4) | or_);
}

static void ui_fill_rect(int x, int y, int w, int h, uint16_t color) {
    if (x < 0) { w += x; x = 0; }
    if (y < 0) { h += y; y = 0; }
    if (x + w > SCR_W) w = SCR_W - x;
    if (y + h > SCR_H) h = SCR_H - y;
    if (w <= 0 || h <= 0) return;

    for (int py = y; py < y + h; py++) {
        uint16_t *row = g_tex_ui + py * UI_TEX_W + x;
        for (int px = 0; px < w; px++) {
            row[px] = color;
        }
    }
}

static void ui_stroke_rect(int x, int y, int w, int h, int thick, uint16_t color) {
    ui_fill_rect(x, y, w, thick, color);
    ui_fill_rect(x, y + h - thick, w, thick, color);
    ui_fill_rect(x, y, thick, h, color);
    ui_fill_rect(x + w - thick, y, thick, h, color);
}

static void ui_draw_panel(int x, int y, int w, int h, uint16_t fill, uint16_t border) {
    ui_fill_rect(x, y, w, h, fill);
    ui_stroke_rect(x, y, w, h, 1, border);
    if (w > 6 && h > 6) {
        ui_stroke_rect(x + 2, y + 2, w - 4, h - 4, 1, border);
    }
}

static void ui_draw_glyph(int pen_x, int top_y, const PspGlyph *g, uint16_t bgr12) {
    if (!g) return;
    int gx0 = pen_x + g->bearing_x;
    int gy0 = top_y;
    for (int cy = 0; cy < GLYPH_CELL; cy++) {
        int dy = gy0 + cy;
        if (dy < 0 || dy >= SCR_H) continue;
        uint16_t *row = g_tex_ui + dy * UI_TEX_W;
        const uint8_t *src = g->bitmap + cy * (GLYPH_CELL / 2);
        for (int cx = 0; cx < GLYPH_CELL; cx += 2) {
            uint8_t byte = src[cx >> 1];
            if (!byte) continue;
            uint32_t a0 = (byte >> 4) & 0xFu;
            uint32_t a1 = byte & 0xFu;
            int dx0 = gx0 + cx;
            if (a0 && dx0 >= 0 && dx0 < SCR_W) row[dx0] = blend_4bit(row[dx0], bgr12, a0);
            int dx1 = dx0 + 1;
            if (a1 && dx1 >= 0 && dx1 < SCR_W) row[dx1] = blend_4bit(row[dx1], bgr12, a1);
        }
    }
}

static int measure_cp_str(const uint32_t *cps, uint32_t len) {
    int w = 0;
    for (uint32_t i = 0; i < len; i++) {
        if (cps[i] == '\n') break;
        const PspGlyph *g = find_glyph(cps[i]);
        w += g ? g->advance : 8;
    }
    return w;
}

static int layout_cp_pages(int x, int y, int max_w, int line_h,
                           const uint32_t *cps, uint32_t len, uint16_t bgr12,
                           int lines_per_page, int target_page, int draw) {
    int cx = x;
    int cy = y;
    int line = 0;
    int page = 0;

    for (uint32_t i = 0; i < len; i++) {
        uint32_t cp = cps[i];
        if (cp == '\r') continue;
        if (cp == '\n') {
            cx = x;
            line++;
            if (line >= lines_per_page) {
                page++;
                line = 0;
                cy = y;
            } else {
                cy += line_h;
            }
            continue;
        }
        const PspGlyph *g = find_glyph(cp);
        int adv = g ? g->advance : 8;
        if (cx > x && cx + adv > x + max_w) {
            cx = x;
            line++;
            if (line >= lines_per_page) {
                page++;
                line = 0;
                cy = y;
            } else {
                cy += line_h;
            }
            if (cp == ' ') continue;
        }
        if (draw && page == target_page) {
            ui_draw_glyph(cx, cy, g, bgr12);
        }
        cx += adv;
    }
    return page + 1;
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
        const PspGlyph *g = find_glyph(cp);
        w += g ? g->advance : 8;
    }
    return w;
}

static void ui_draw_utf8(int x, int y, const char *str, uint16_t bgr12) {
    int cx = x;
    const char *p = str;
    uint32_t cp;
    while ((cp = next_utf8(&p)) != 0) {
        const PspGlyph *g = find_glyph(cp);
        ui_draw_glyph(cx, y, g, bgr12);
        cx += g ? g->advance : 8;
    }
}

int render_init(void) {
    g_tex_bg = (uint16_t *)memalign(16, BG_TEX_SZ);
    g_tex_logo = (uint16_t *)memalign(16, LOGO_TEX_SZ);
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) {
        g_tex_actors[i] = (uint16_t *)memalign(16, CH_TEX_SZ);
    }
    g_tex_ui = (uint16_t *)memalign(16, UI_TEX_SZ);
    g_tex_qr = (uint16_t *)memalign(16, QR_TEX_SZ);

    if (!g_tex_bg || !g_tex_logo || !g_tex_ui || !g_tex_qr ||
        !g_tex_actors[0] || !g_tex_actors[1] || !g_tex_actors[2]) {
        return -1;
    }
    memset(g_tex_bg, 0, BG_TEX_SZ);
    memset(g_tex_ui, 0, UI_TEX_SZ);
    sceKernelDcacheWritebackRange(g_tex_ui, UI_TEX_SZ);

    if (load_font_bin("FONT.BIN") != 0) return -1;
    load_raw_file("TITLELG.RAW", g_tex_logo, LOGO_TEX_SZ, LOGO_TEX_SZ);
    load_raw_file("STEAMQR.RAW", g_tex_qr, QR_TEX_SZ, QR_TEX_SZ);

    sceGuInit();
    void *fbp0 = guGetStaticVramBuffer(BUF_W, SCR_H, GU_PSM_8888);
    void *fbp1 = guGetStaticVramBuffer(BUF_W, SCR_H, GU_PSM_8888);
    void *zbp  = guGetStaticVramBuffer(BUF_W, SCR_H, GU_PSM_4444);

    sceGuStart(GU_DIRECT, g_gu_list);
    sceGuDrawBuffer(GU_PSM_8888, fbp0, BUF_W);
    sceGuDispBuffer(SCR_W, SCR_H, fbp1, BUF_W);
    sceGuDepthBuffer(zbp, BUF_W);
    sceGuOffset(2048 - (SCR_W / 2), 2048 - (SCR_H / 2));
    sceGuViewport(2048, 2048, SCR_W, SCR_H);
    sceGuDepthRange(65535, 0);
    sceGuScissor(0, 0, SCR_W, SCR_H);
    sceGuEnable(GU_SCISSOR_TEST);
    sceGuDisable(GU_DEPTH_TEST);
    sceGuDisable(GU_CULL_FACE);
    sceGuEnable(GU_TEXTURE_2D);
    sceGuEnable(GU_BLEND);
    sceGuBlendFunc(GU_ADD, GU_SRC_ALPHA, GU_ONE_MINUS_SRC_ALPHA, 0, 0);
    sceGuTexWrap(GU_CLAMP, GU_CLAMP);
    sceGuTexScale(1.0f, 1.0f);
    sceGuTexOffset(0.0f, 0.0f);
    sceGuFinish();
    sceGuSync(GU_SYNC_FINISH, GU_SYNC_WHAT_DONE);

    sceDisplayWaitVblankStart();
    sceGuDisplay(GU_TRUE);
    return 0;
}

void render_shutdown(void) {
    sceGuTerm();
    free(g_glyphs);
    g_glyphs = NULL;
    free(g_tex_bg);
    free(g_tex_logo);
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) free(g_tex_actors[i]);
    free(g_tex_ui);
    free(g_tex_qr);
}

void render_load_title(void) {
    g_loaded_bg_id = -2;
    g_active_actor_count = 0;
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) g_loaded_char_ids[i] = -99;
    load_raw_file("TITLEBG.RAW", g_tex_bg, BG_FILE_SZ, BG_TEX_SZ);
}

void render_sync_scene(const PspStory *story, const PspUiState *ui) {
    const PspStoryNode *n = story_node(story, ui->node_id);
    if (!n) return;

    if (n->bg_id >= 0 && n->bg_id != g_loaded_bg_id) {
        char rel[64];
        snprintf(rel, sizeof(rel), "BG/BG%03d.RAW", n->bg_id);
        if (load_raw_file(rel, g_tex_bg, BG_FILE_SZ, BG_TEX_SZ) == 0) {
            g_loaded_bg_id = n->bg_id;
        }
    }

    int count = n->actor_count;
    if (count > MNADV_MAX_ACTORS) count = MNADV_MAX_ACTORS;
    g_active_actor_count = count;
    for (int i = 0; i < count; i++) {
        g_active_actors[i] = n->actors[i];
        int cid = n->actors[i].char_id;
        if (cid >= 0 && cid != g_loaded_char_ids[i]) {
            char rel[64];
            snprintf(rel, sizeof(rel), "CH/CH%03d.RAW", cid);
            if (load_raw_file(rel, g_tex_actors[i], CH_TEX_SZ, CH_TEX_SZ) == 0) {
                g_loaded_char_ids[i] = cid;
            }
        }
    }
}

void render_rebuild_ui(const PspStory *story, PspUiState *ui) {
    memset(g_tex_ui, 0, SCR_H * UI_TEX_W * 2);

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
            int bx = 140;
            int by = 132 + i * 28;
            int bw = 200;
            int bh = 23;
            int selected = (ui->title_cursor == i);
            int disabled = (i == 1 && !ui->has_save);
            uint16_t fill = selected ? C4_BTN_SEL : C4_PAPER;
            uint16_t border = selected ? C4_BLUE : C4_BORDER_MID;
            uint16_t txt_rgb = disabled ? R12_MUTED : R12_INK;

            ui_draw_panel(bx, by, bw, bh, fill, border);
            int tw = measure_utf8(items[i]);
            ui_draw_utf8(bx + (bw - tw) / 2, by + 4, items[i], txt_rgb);
        }

        const char *sub = "PSP Free Edition (Ch.1-2)";
        int sw = measure_utf8(sub);
        ui_fill_rect(240 - sw / 2 - 8, 248, sw + 16, 18, ABGR4(10, 0, 0, 0));
        ui_draw_utf8(240 - sw / 2, 249, sub, R12_WHITE);
    } else if (ui->mode == SCREEN_GAMEPLAY) {
        const PspStoryNode *n = story_node(story, ui->node_id);
        if (n) {
            if (n->text_len > 0) {
                const uint32_t *txt = story_str(story, n->text_off);
                if (txt) {
                    ui->text_pages = layout_cp_pages(26, 192, 428, 17, txt, n->text_len, R12_INK, 3, ui->text_page, 0);
                    if (ui->text_page >= ui->text_pages) ui->text_page = ui->text_pages - 1;
                    if (ui->text_page < 0) ui->text_page = 0;
                } else {
                    ui->text_pages = 1;
                }
            } else {
                ui->text_pages = 1;
            }
        }

        if (n && !ui->hide_ui) {
            if (n->choice_count > 0) {
                int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                int start_y = (cnt == 1) ? 100 : (110 - cnt * 15);
                for (int i = 0; i < cnt; i++) {
                    int bx = 80;
                    int by = start_y + i * 32;
                    int bw = 320;
                    int bh = 26;
                    int sel = (ui->choice_cursor == i);
                    ui_draw_panel(bx, by, bw, bh, sel ? C4_BTN_SEL : C4_PAPER_SOL, C4_BLUE);
                    const uint32_t *cs = story_str(story, n->choice_off[i]);
                    if (cs) {
                        int tw = measure_cp_str(cs, n->choice_len[i]);
                        int tx = bx + (bw - tw) / 2;
                        if (tx < bx + 8) tx = bx + 8;
                        layout_cp_pages(tx, by + 5, bw - 16, 16, cs, n->choice_len[i], R12_INK, 1, 0, 1);
                    }
                }
            }

            if (n->speaker_len > 0) {
                const uint32_t *spk = story_str(story, n->speaker_off);
                if (spk) {
                    int sw = measure_cp_str(spk, n->speaker_len);
                    int pw = sw + 22;
                    if (pw < 84) pw = 84;
                    if (pw > 230) pw = 230;
                    ui_draw_panel(16, 163, pw, 22, C4_PAPER_SOL, C4_BLUE);
                    layout_cp_pages(27, 166, pw - 20, 16, spk, n->speaker_len, R12_BLUE, 1, 0, 1);
                }
            }

            ui_draw_panel(16, 186, 448, 80, C4_PAPER, C4_BLUE);
            if (n->text_len > 0) {
                const uint32_t *txt = story_str(story, n->text_off);
                if (txt) {
                    layout_cp_pages(26, 192, 428, 17, txt, n->text_len, R12_INK, 3, ui->text_page, 1);
                }
            }

            const char *hint = (ui->locale == MNADV_LOCALE_ZH)
                ? "X:确定 □/○:隐藏 △:存档 SEL:语言 START:菜单"
                : "X:決定 □/○:非表示 △:保存 SEL:言語 START:メニュー";
            ui_draw_utf8(26, 247, hint, R12_MUTED);
            if (n->choice_count == 0) {
                const char *mark = (ui->text_page + 1 < ui->text_pages) ? "▶" : "▼";
                ui_draw_utf8(442, 247, mark, R12_BLUE);
            }
        }
    } else if (ui->mode == SCREEN_PAUSE) {
        ui_fill_rect(0, 0, SCR_W, SCR_H, C4_DIM_SCRIM);
        ui_draw_panel(105, 22, 270, 228, C4_PAPER_SOL, C4_BLUE);
        const char *hdr = "PAUSE MENU";
        int hw = measure_utf8(hdr);
        ui_draw_utf8(240 - hw / 2, 32, hdr, R12_BLUE);

        const char *opts_ja[6] = {
            "ゲームに戻る",
            "メモリースティックにセーブ",
            "メモリースティックからロード",
            "言語切替：日本語 / 简体中文",
            "Steam 製品版 (QR)",
            "タイトルへ戻る"
        };
        const char *opts_zh[6] = {
            "继续游戏（返回剧情）",
            "存档到记忆棒",
            "从记忆棒读取存档",
            "切换语言：日本語 / 简体中文",
            "Steam 完整版 (QR)",
            "返回标题界面"
        };
        const char **opts = (ui->locale == MNADV_LOCALE_ZH) ? opts_zh : opts_ja;
        for (int i = 0; i < 6; i++) {
            int bx = 123;
            int by = 56 + i * 30;
            int bw = 234;
            int bh = 24;
            int sel = (ui->pause_cursor == i);
            ui_draw_panel(bx, by, bw, bh, sel ? C4_BTN_SEL : C4_PAPER_SOL, sel ? C4_BLUE : C4_BORDER_MID);
            int tw = measure_utf8(opts[i]);
            ui_draw_utf8(bx + (bw - tw) / 2, by + 4, opts[i], R12_INK);
        }
    } else if (ui->mode == SCREEN_STEAM_QR) {
        ui_fill_rect(0, 0, SCR_W, SCR_H, C4_DIM_SCRIM);
        ui_draw_panel(16, 12, 448, 248, C4_PAPER_SOL, C4_BLUE);

        if (ui->locale == MNADV_LOCALE_ZH) {
            ui_draw_utf8(28, 22, "Steam 完整版购买指引", R12_BLUE);
            ui_fill_rect(28, 41, 268, 2, C4_BLUE);
            ui_draw_utf8(28, 50, "免费体验版（第1–2章）至此结束。", R12_INK);
            ui_draw_utf8(28, 76, "第3章起的完整剧情、高清CG、", R12_INK);
            ui_draw_utf8(28, 95, "6国语言与 Steam 成就", R12_INK);
            ui_draw_utf8(28, 114, "可在 Steam 完整版体验。", R12_INK);
            ui_draw_utf8(28, 142, "请使用手机扫描右侧二维码", R12_INK);
            ui_draw_utf8(28, 161, "前往 Steam 商店主页。", R12_INK);
            ui_draw_panel(28, 194, 424, 26, C4_BTN_SEL, C4_BLUE);
            const char *url = "https://mc2.wawe.jp/";
            int uw = measure_utf8(url);
            ui_draw_utf8(240 - uw / 2, 200, url, R12_BLUE);
            ui_draw_utf8(28, 232, "X / ○ / START：返回   SELECT：切换语言", R12_MUTED);
        } else {
            ui_draw_utf8(28, 22, "Steam 製品版のご案内", R12_BLUE);
            ui_fill_rect(28, 41, 268, 2, C4_BLUE);
            ui_draw_utf8(28, 50, "無料体験版（第1・2章）は", R12_INK);
            ui_draw_utf8(28, 69, "ここまでです。", R12_INK);
            ui_draw_utf8(28, 95, "第3章以降の物語・高画質CG・", R12_INK);
            ui_draw_utf8(28, 114, "全6言語・実績は Steam 製品版", R12_INK);
            ui_draw_utf8(28, 133, "でお楽しみいただけます。", R12_INK);
            ui_draw_utf8(28, 158, "右の QR コードをスマホで", R12_INK);
            ui_draw_utf8(28, 174, "読み取りストアページへ。", R12_INK);
            ui_draw_panel(28, 194, 424, 26, C4_BTN_SEL, C4_BLUE);
            const char *url = "https://mc2.wawe.jp/";
            int uw = measure_utf8(url);
            ui_draw_utf8(240 - uw / 2, 200, url, R12_BLUE);
            ui_draw_utf8(28, 232, "X / ○ / START：戻る   SELECT：言語切替", R12_MUTED);
        }
    }

    if (ui->toast_timer > 0 && ui->toast_msg) {
        int tw = measure_utf8(ui->toast_msg);
        int bw = tw + 24;
        int bx = 240 - bw / 2;
        ui_draw_panel(bx, 10, bw, 24, C4_TOAST_BG, C4_GOLD);
        ui_draw_utf8(bx + 12, 14, ui->toast_msg, R12_WHITE);
    }

    sceKernelDcacheWritebackRange(g_tex_ui, SCR_H * UI_TEX_W * 2);
}

static void draw_sprite_quad(float x0, float y0, float x1, float y1,
                             float u0, float v0, float u1, float v1, uint32_t abgr) {
    GuVertex2D *v = (GuVertex2D *)sceGuGetMemory(2 * sizeof(GuVertex2D));
    v[0].u = u0; v[0].v = v0; v[0].color = abgr; v[0].x = x0; v[0].y = y0; v[0].z = 0.0f;
    v[1].u = u1; v[1].v = v1; v[1].color = abgr; v[1].x = x1; v[1].y = y1; v[1].z = 0.0f;
    sceGuDrawArray(GU_SPRITES, GU_TEXTURE_32BITF | GU_COLOR_8888 | GU_VERTEX_32BITF | GU_TRANSFORM_2D, 2, 0, v);
}

static void draw_actor_layer(const PspUiState *ui, int front_pass) {
    for (int i = 0; i < g_active_actor_count; i++) {
        const PspActor *a = &g_active_actors[i];
        if (a->char_id < 0) continue;
        int is_front = (a->flags & PSP_ACTOR_FLAG_FRONT) != 0;
        if (is_front != front_pass) continue;

        sceGuTexMode(GU_PSM_4444, 0, 0, 0);
        sceGuTexImage(0, CH_TEX_W, CH_TEX_H, CH_TEX_W, g_tex_actors[i]);
        sceGuTexFunc(GU_TFX_MODULATE, GU_TCC_RGBA);
        sceGuTexFilter(GU_LINEAR, GU_LINEAR);

        float scale = (a->scale_pct > 0) ? ((float)a->scale_pct / 100.0f) : 1.0f;
        float qw = 256.0f * scale;
        float qh = 256.0f * scale;
        float x0 = (float)a->center_x_px - qw * 0.5f;
        float x1 = x0 + qw;
        float y1 = ui->hide_ui ? 272.0f : (float)a->bottom_y_px;
        float y0 = y1 - qh;

        int flip = (a->flags & PSP_ACTOR_FLAG_FLIP) != 0;
        int dimmed = (a->flags & PSP_ACTOR_FLAG_DIMMED) != 0;
        float u0 = flip ? 256.0f : 0.0f;
        float u1 = flip ? 0.0f : 256.0f;
        uint32_t abgr = dimmed ? 0xFFC0C0C0u : 0xFFFFFFFFu;
        draw_sprite_quad(x0, y0, x1, y1, u0, 0.0f, u1, 256.0f, abgr);
    }
}

void render_frame(const PspStory *story, const PspUiState *ui) {
    (void)story;
    sceGuStart(GU_DIRECT, g_gu_list);
    sceGuClearColor(0xFF100E0Eu);
    sceGuClear(GU_COLOR_BUFFER_BIT);

    /* 1. Opaque 480x272 Background (512x512 BGR565 texture, active 480x272) */
    sceGuDisable(GU_BLEND);
    sceGuTexMode(GU_PSM_5650, 0, 0, 0);
    sceGuTexImage(0, BG_TEX_W, BG_TEX_H, BG_TEX_W, g_tex_bg);
    sceGuTexFunc(GU_TFX_REPLACE, GU_TCC_RGB);
    sceGuTexFilter(GU_NEAREST, GU_NEAREST);
    draw_sprite_quad(0.0f, 0.0f, 480.0f, 272.0f, 0.0f, 0.0f, 480.0f, 272.0f, 0xFFFFFFFFu);

    /* 2. Translucent Layer: Title Logo or Standing Characters */
    sceGuEnable(GU_BLEND);
    if (ui->mode == SCREEN_TITLE) {
        sceGuTexMode(GU_PSM_4444, 0, 0, 0);
        sceGuTexImage(0, LOGO_TEX_W, LOGO_TEX_H, LOGO_TEX_W, g_tex_logo);
        sceGuTexFunc(GU_TFX_MODULATE, GU_TCC_RGBA);
        sceGuTexFilter(GU_LINEAR, GU_LINEAR);
        draw_sprite_quad(-16.0f, 4.0f, 496.0f, 132.0f, 0.0f, 0.0f, 512.0f, 128.0f, 0xFFFFFFFFu);
    } else if (ui->mode != SCREEN_STEAM_QR) {
        draw_actor_layer(ui, 0);
        draw_actor_layer(ui, 1);
    }

    /* 3. Software UI Overlay (512x512 ABGR4444, active 480x272) */
    sceGuTexMode(GU_PSM_4444, 0, 0, 0);
    sceGuTexImage(0, UI_TEX_W, UI_TEX_H, UI_TEX_W, g_tex_ui);
    sceGuTexFunc(GU_TFX_REPLACE, GU_TCC_RGBA);
    sceGuTexFilter(GU_NEAREST, GU_NEAREST);
    draw_sprite_quad(0.0f, 0.0f, 480.0f, 272.0f, 0.0f, 0.0f, 480.0f, 272.0f, 0xFFFFFFFFu);

    /* 4. Steam QR Code (136x136 crisp integer pixels with GU_NEAREST) */
    if (ui->mode == SCREEN_STEAM_QR) {
        sceGuTexMode(GU_PSM_4444, 0, 0, 0);
        sceGuTexImage(0, QR_TEX_W, QR_TEX_H, QR_TEX_W, g_tex_qr);
        sceGuTexFunc(GU_TFX_REPLACE, GU_TCC_RGBA);
        sceGuTexFilter(GU_NEAREST, GU_NEAREST);
        draw_sprite_quad(314.0f, 46.0f, 450.0f, 182.0f, 0.0f, 0.0f, 136.0f, 136.0f, 0xFFFFFFFFu);
    }

    sceGuFinish();
    sceGuSync(GU_SYNC_FINISH, GU_SYNC_WHAT_DONE);
    sceDisplayWaitVblankStart();
    sceGuSwapBuffers();
}
