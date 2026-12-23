#include "render.h"
#include <dc/pvr.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <malloc.h>

#define BG_TEX_W   1024
#define BG_TEX_H   512
#define BG_TEX_SZ  (BG_TEX_W * BG_TEX_H * 2)

#define LOGO_TEX_W  512
#define LOGO_TEX_H  256
#define LOGO_TEX_SZ (LOGO_TEX_W * LOGO_TEX_H * 2)

#define CH_TEX_W   512
#define CH_TEX_H   512
#define CH_TEX_SZ  (CH_TEX_W * CH_TEX_H * 2)

#define UI_TEX_W   1024
#define UI_TEX_H   512
#define UI_TEX_SZ  (UI_TEX_W * UI_TEX_H * 2)

#define QR_TEX_W   256
#define QR_TEX_H   256
#define QR_TEX_SZ  (QR_TEX_W * QR_TEX_H * 2)

#define GLYPH_CELL 24
#define GLYPH_PACKED_BYTES 288

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t version;
    uint32_t glyph_count;
    uint32_t line_height;
} DcFontHeader;

typedef struct __attribute__((packed)) {
    uint32_t codepoint;
    uint8_t advance;
    int8_t bearing_x;
    int8_t bearing_y;
    uint8_t pad;
    uint8_t bitmap[GLYPH_PACKED_BYTES];
} DcGlyph;

static pvr_ptr_t g_vram_bg = NULL;
static pvr_ptr_t g_vram_logo = NULL;
static pvr_ptr_t g_vram_actors[MNADV_MAX_ACTORS] = { NULL, NULL, NULL };
static pvr_ptr_t g_vram_ui = NULL;
static pvr_ptr_t g_vram_qr = NULL;

static uint16_t *g_ui_buf = NULL;
static void *g_io_scratch = NULL;

static DcFontHeader g_font_hdr;
static DcGlyph *g_glyphs = NULL;

static int g_loaded_bg_id = -99;
static int g_loaded_char_ids[MNADV_MAX_ACTORS] = { -99, -99, -99 };
static int g_active_actor_count = 0;
static DcActor g_active_actors[MNADV_MAX_ACTORS];

/* ARGB4444 colors matching parchment + cobalt blue aesthetic */
#define C4_TRANSP     0x0000
#define C4_WHITE      0xFFFF
#define C4_BLACK      0xF000
#define C4_PAPER      0xEFFD  /* translucent parchment cream */
#define C4_PAPER_SOL  0xFFFD  /* opaque parchment */
#define C4_BTN_SEL    0xFEFA  /* subtle warm gold tint for active option */
#define C4_BLUE       0xF247  /* #284C7D -> ARGB4444 2,4,7 */
#define C4_INK        0xF124  /* deep ink #182C4C */
#define C4_MUTED      0xF678
#define C4_DIM_SCRIM  0x9000
#define C4_TOAST_BG   0xE124
#define C4_GOLD       0xFCA4

static int load_file_into_vram(const char *path, pvr_ptr_t vram, size_t expected_bytes) {
    FILE *f = fopen(path, "rb");
    if (!f) {
        printf("render: missing %s\n", path);
        return -1;
    }
    size_t rd = fread(g_io_scratch, 1, expected_bytes, f);
    fclose(f);
    if (rd != expected_bytes) {
        printf("render: short read %s (%u != %u)\n", path, (unsigned)rd, (unsigned)expected_bytes);
        return -1;
    }
    pvr_txr_load(g_io_scratch, vram, expected_bytes);
    return 0;
}

static int load_font_bin(const char *path) {
    FILE *f = fopen(path, "rb");
    if (!f) {
        printf("render: missing %s\n", path);
        return -1;
    }
    if (fread(&g_font_hdr, sizeof(g_font_hdr), 1, f) != 1 ||
        memcmp(g_font_hdr.magic, "MC2F", 4) != 0) {
        fclose(f);
        return -1;
    }
    g_glyphs = (DcGlyph *)malloc((size_t)g_font_hdr.glyph_count * sizeof(DcGlyph));
    if (!g_glyphs) {
        fclose(f);
        return -1;
    }
    if (fread(g_glyphs, sizeof(DcGlyph), g_font_hdr.glyph_count, f) != g_font_hdr.glyph_count) {
        free(g_glyphs);
        g_glyphs = NULL;
        fclose(f);
        return -1;
    }
    fclose(f);
    printf("render: loaded %lu glyphs\n", (unsigned long)g_font_hdr.glyph_count);
    return 0;
}

static const DcGlyph *find_glyph(uint32_t cp) {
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

/* Blend an ARGB4444 foreground color over a destination ARGB4444 pixel using alpha4 in 0..15 */
static inline uint16_t blend_4bit(uint16_t dst, uint16_t fg_rgb, uint32_t a4) {
    if (a4 == 0) return dst;
    if (a4 == 15) return (uint16_t)(0xF000 | fg_rgb);
    uint32_t da = (dst >> 12) & 0xF;
    uint32_t dr = (dst >> 8) & 0xF;
    uint32_t dg = (dst >> 4) & 0xF;
    uint32_t db = dst & 0xF;
    uint32_t fr = (fg_rgb >> 8) & 0xF;
    uint32_t fg = (fg_rgb >> 4) & 0xF;
    uint32_t fb = fg_rgb & 0xF;
    uint32_t inv = 15 - a4;
    uint32_t oa = a4 + ((da * inv) / 15);
    uint32_t or_ = (fr * a4 + dr * inv) / 15;
    uint32_t og = (fg * a4 + dg * inv) / 15;
    uint32_t ob = (fb * a4 + db * inv) / 15;
    if (oa > 15) oa = 15;
    if (or_ > 15) or_ = 15;
    if (og > 15) og = 15;
    if (ob > 15) ob = 15;
    return (uint16_t)((oa << 12) | (or_ << 8) | (og << 4) | ob);
}

static void ui_fill_rect(int x, int y, int w, int h, uint16_t color) {
    if (x < 0) { w += x; x = 0; }
    if (y < 0) { h += y; y = 0; }
    if (x + w > 640) w = 640 - x;
    if (y + h > 480) h = 480 - y;
    if (w <= 0 || h <= 0) return;

    for (int py = y; py < y + h; py++) {
        uint16_t *row = g_ui_buf + py * UI_TEX_W + x;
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
    ui_stroke_rect(x, y, w, h, 2, border);
    ui_stroke_rect(x + 4, y + 4, w - 8, h - 8, 1, border);
}

static void ui_draw_glyph(int pen_x, int top_y, const DcGlyph *g, uint16_t rgb12) {
    if (!g) return;
    int gx0 = pen_x + g->bearing_x;
    int gy0 = top_y;
    for (int cy = 0; cy < GLYPH_CELL; cy++) {
        int dy = gy0 + cy;
        if (dy < 0 || dy >= 480) continue;
        uint16_t *row = g_ui_buf + dy * UI_TEX_W;
        const uint8_t *src = g->bitmap + cy * (GLYPH_CELL / 2);
        for (int cx = 0; cx < GLYPH_CELL; cx += 2) {
            uint8_t byte = src[cx >> 1];
            if (!byte) continue;
            uint32_t a0 = (byte >> 4) & 0xF;
            uint32_t a1 = byte & 0xF;
            int dx0 = gx0 + cx;
            if (a0 && dx0 >= 0 && dx0 < 640) row[dx0] = blend_4bit(row[dx0], rgb12, a0);
            int dx1 = dx0 + 1;
            if (a1 && dx1 >= 0 && dx1 < 640) row[dx1] = blend_4bit(row[dx1], rgb12, a1);
        }
    }
}

static int measure_cp_str(const uint32_t *cps, uint32_t len) {
    int w = 0;
    for (uint32_t i = 0; i < len; i++) {
        if (cps[i] == '\n') break;
        const DcGlyph *g = find_glyph(cps[i]);
        w += g ? g->advance : 10;
    }
    return w;
}

static void ui_draw_cp_wrapped(int x, int y, int max_w, int line_h,
                               const uint32_t *cps, uint32_t len, uint16_t rgb12, int max_lines) {
    int cx = x;
    int cy = y;
    int line = 0;
    for (uint32_t i = 0; i < len; i++) {
        uint32_t cp = cps[i];
        if (cp == '\r') continue;
        if (cp == '\n') {
            cx = x;
            cy += line_h;
            line++;
            if (line >= max_lines) break;
            continue;
        }
        const DcGlyph *g = find_glyph(cp);
        int adv = g ? g->advance : 10;
        if (cx > x && cx + adv > x + max_w) {
            cx = x;
            cy += line_h;
            line++;
            if (line >= max_lines) break;
            if (cp == ' ') continue;
        }
        ui_draw_glyph(cx, cy, g, rgb12);
        cx += adv;
    }
}

/* Decode minimal UTF-8 C strings (UI labels baked in C) into UTF-32 on the fly */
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
        const DcGlyph *g = find_glyph(cp);
        w += g ? g->advance : 10;
    }
    return w;
}

static void ui_draw_utf8(int x, int y, const char *str, uint16_t rgb12) {
    int cx = x;
    const char *p = str;
    uint32_t cp;
    while ((cp = next_utf8(&p)) != 0) {
        const DcGlyph *g = find_glyph(cp);
        ui_draw_glyph(cx, y, g, rgb12);
        cx += g ? g->advance : 10;
    }
}

int render_init(void) {
    pvr_init_defaults();
    pvr_set_bg_color(0.05f, 0.05f, 0.06f);

    g_vram_bg = pvr_mem_malloc(BG_TEX_SZ);
    g_vram_logo = pvr_mem_malloc(LOGO_TEX_SZ);
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) {
        g_vram_actors[i] = pvr_mem_malloc(CH_TEX_SZ);
    }
    g_vram_ui = pvr_mem_malloc(UI_TEX_SZ);
    g_vram_qr = pvr_mem_malloc(QR_TEX_SZ);

    g_ui_buf = (uint16_t *)memalign(32, UI_TEX_SZ);
    g_io_scratch = memalign(32, BG_TEX_SZ); /* 1 MiB handles largest texture */

    if (!g_vram_bg || !g_vram_logo || !g_vram_ui || !g_vram_qr || !g_ui_buf || !g_io_scratch) {
        printf("render_init: OOM\n");
        return -1;
    }
    memset(g_ui_buf, 0, UI_TEX_SZ);
    pvr_txr_load(g_ui_buf, g_vram_ui, UI_TEX_SZ);

    if (load_font_bin("/cd/FONT.BIN") != 0) return -1;
    load_file_into_vram("/cd/TITLELG.RAW", g_vram_logo, LOGO_TEX_SZ);
    load_file_into_vram("/cd/STEAMQR.RAW", g_vram_qr, QR_TEX_SZ);
    return 0;
}

void render_shutdown(void) {
    if (g_glyphs) { free(g_glyphs); g_glyphs = NULL; }
    if (g_ui_buf) { free(g_ui_buf); g_ui_buf = NULL; }
    if (g_io_scratch) { free(g_io_scratch); g_io_scratch = NULL; }
}

void render_load_title(void) {
    g_loaded_bg_id = -2;
    g_active_actor_count = 0;
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) g_loaded_char_ids[i] = -99;
    load_file_into_vram("/cd/TITLEBG.RAW", g_vram_bg, BG_TEX_SZ);
}

void render_sync_scene(const DcStory *story, const DcUiState *ui) {
    const DcStoryNode *n = story_node(story, ui->node_id);
    if (!n) return;

    if (n->bg_id >= 0 && n->bg_id != g_loaded_bg_id) {
        char path[64];
        snprintf(path, sizeof(path), "/cd/BG/BG%03d.RAW", n->bg_id);
        if (load_file_into_vram(path, g_vram_bg, BG_TEX_SZ) == 0) {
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
            char path[64];
            snprintf(path, sizeof(path), "/cd/CH/CH%03d.RAW", cid);
            if (load_file_into_vram(path, g_vram_actors[i], CH_TEX_SZ) == 0) {
                g_loaded_char_ids[i] = cid;
            }
        }
    }
}

void render_rebuild_ui(const DcStory *story, const DcUiState *ui) {
    memset(g_ui_buf, 0, UI_TEX_SZ);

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
            int bx = 190;
            int by = 262 + i * 42;
            int bw = 260;
            int bh = 34;
            int selected = (ui->title_cursor == i);
            int disabled = (i == 1 && !ui->has_save);
            uint16_t fill = selected ? C4_BTN_SEL : C4_PAPER;
            uint16_t border = selected ? C4_BLUE : 0xF579;
            uint16_t txt_rgb = disabled ? (C4_MUTED & 0x0FFF) : (C4_INK & 0x0FFF);

            ui_draw_panel(bx, by, bw, bh, fill, border);
            int tw = measure_utf8(items[i]);
            ui_draw_utf8(bx + (bw - tw) / 2, by + 7, items[i], txt_rgb);
        }

        const char *sub = "Dreamcast Free Edition (Ch.1-2)";
        int sw = measure_utf8(sub);
        ui_fill_rect(320 - sw / 2 - 12, 444, sw + 24, 24, 0xA000);
        ui_draw_utf8(320 - sw / 2, 446, sub, 0xFFF);
    } else if (ui->mode == SCREEN_GAMEPLAY) {
        const DcStoryNode *n = story_node(story, ui->node_id);
        if (n && !ui->hide_ui) {
            /* Choice overlay if choices are present */
            if (n->choice_count > 0) {
                int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                int start_y = (cnt == 1) ? 200 : (200 - cnt * 24);
                for (int i = 0; i < cnt; i++) {
                    int bx = 130;
                    int by = start_y + i * 52;
                    int bw = 380;
                    int bh = 40;
                    int sel = (ui->choice_cursor == i);
                    ui_draw_panel(bx, by, bw, bh, sel ? C4_BTN_SEL : C4_PAPER_SOL, C4_BLUE);
                    const uint32_t *cs = story_str(story, n->choice_off[i]);
                    if (cs) {
                        int tw = measure_cp_str(cs, n->choice_len[i]);
                        int tx = bx + (bw - tw) / 2;
                        if (tx < bx + 12) tx = bx + 12;
                        ui_draw_cp_wrapped(tx, by + 10, bw - 24, 22, cs, n->choice_len[i], C4_INK & 0x0FFF, 1);
                    }
                }
            }

            /* Speaker nameplate tab above dialogue box */
            if (n->speaker_len > 0) {
                const uint32_t *spk = story_str(story, n->speaker_off);
                if (spk) {
                    int sw = measure_cp_str(spk, n->speaker_len);
                    int pw = sw + 34;
                    if (pw < 120) pw = 120;
                    if (pw > 280) pw = 280;
                    ui_draw_panel(32, 302, pw, 32, C4_PAPER_SOL, C4_BLUE);
                    ui_draw_cp_wrapped(48, 308, pw - 28, 22, spk, n->speaker_len, C4_BLUE & 0x0FFF, 1);
                }
            }

            /* Main parchment dialogue box */
            ui_draw_panel(32, 336, 576, 136, C4_PAPER, C4_BLUE);
            if (n->text_len > 0) {
                const uint32_t *txt = story_str(story, n->text_off);
                if (txt) {
                    ui_draw_cp_wrapped(52, 345, 536, 24, txt, n->text_len, C4_INK & 0x0FFF, 4);
                }
            }

            /* Bottom prompt hint + advance marker */
            const char *hint = (ui->locale == MNADV_LOCALE_ZH)
                ? "A:确定/推进  B:隐藏框  X:存档  Y:语言  START:菜单"
                : "A:決定  B:非表示  X:セーブ  Y:言語  START:メニュー";
            ui_draw_utf8(52, 446, hint, C4_MUTED & 0x0FFF);
            if (n->choice_count == 0) {
                ui_draw_utf8(580, 445, "▼", C4_BLUE & 0x0FFF);
            }
        }
    } else if (ui->mode == SCREEN_PAUSE) {
        ui_fill_rect(0, 0, 640, 480, C4_DIM_SCRIM);
        ui_draw_panel(150, 76, 340, 328, C4_PAPER_SOL, C4_BLUE);
        const char *hdr = "PAUSE MENU";
        int hw = measure_utf8(hdr);
        ui_draw_utf8(320 - hw / 2, 92, hdr, C4_BLUE & 0x0FFF);

        const char *opts_ja[6] = {
            "ゲームに戻る",
            "VMU にセーブ (/vmu/a1)",
            "VMU からロード",
            "言語切替：日本語 / 简体中文",
            "Steam 製品版 (QR)",
            "タイトルへ戻る"
        };
        const char *opts_zh[6] = {
            "继续游戏（返回剧情）",
            "存档到 VMU (/vmu/a1)",
            "从 VMU 读取存档",
            "切换语言：日本語 / 简体中文",
            "Steam 完整版 (QR)",
            "返回标题界面"
        };
        const char **opts = (ui->locale == MNADV_LOCALE_ZH) ? opts_zh : opts_ja;
        for (int i = 0; i < 6; i++) {
            int bx = 176;
            int by = 128 + i * 40;
            int bw = 288;
            int bh = 32;
            int sel = (ui->pause_cursor == i);
            ui_draw_panel(bx, by, bw, bh, sel ? C4_BTN_SEL : C4_PAPER_SOL, sel ? C4_BLUE : 0xF78A);
            int tw = measure_utf8(opts[i]);
            ui_draw_utf8(bx + (bw - tw) / 2, by + 6, opts[i], C4_INK & 0x0FFF);
        }
    } else if (ui->mode == SCREEN_STEAM_QR) {
        ui_fill_rect(0, 0, 640, 480, C4_DIM_SCRIM);
        ui_draw_panel(36, 38, 568, 404, C4_PAPER_SOL, C4_BLUE);

        if (ui->locale == MNADV_LOCALE_ZH) {
            ui_draw_utf8(58, 60, "Steam 完整版购买指引", C4_BLUE & 0x0FFF);
            ui_fill_rect(58, 90, 290, 2, C4_BLUE);
            ui_draw_utf8(58, 106, "免费体验版（第1–2章）至此结束。", C4_INK & 0x0FFF);
            ui_draw_utf8(58, 142, "第3章起的完整剧情、高清CG、", C4_INK & 0x0FFF);
            ui_draw_utf8(58, 168, "6国语言与 Steam 成就", C4_INK & 0x0FFF);
            ui_draw_utf8(58, 194, "可在 Steam 完整版体验。", C4_INK & 0x0FFF);
            ui_draw_utf8(58, 232, "请使用手机扫描右侧二维码", C4_INK & 0x0FFF);
            ui_draw_utf8(58, 258, "前往 Steam 商店主页。", C4_INK & 0x0FFF);
            ui_draw_panel(58, 328, 524, 34, C4_BTN_SEL, C4_BLUE);
            const char *url = "https://mc2.wawe.jp/";
            int uw = measure_utf8(url);
            ui_draw_utf8(320 - uw / 2, 335, url, C4_BLUE & 0x0FFF);
            ui_draw_utf8(58, 396, "A / B / START：返回   Y：切换语言", C4_MUTED & 0x0FFF);
        } else {
            ui_draw_utf8(58, 60, "Steam 製品版のご案内", C4_BLUE & 0x0FFF);
            ui_fill_rect(58, 90, 290, 2, C4_BLUE);
            ui_draw_utf8(58, 106, "無料体験版（第1・2章）は", C4_INK & 0x0FFF);
            ui_draw_utf8(58, 132, "ここまでです。", C4_INK & 0x0FFF);
            ui_draw_utf8(58, 166, "第3章以降の物語・高画質CG・", C4_INK & 0x0FFF);
            ui_draw_utf8(58, 192, "全6言語・実績は Steam 製品版", C4_INK & 0x0FFF);
            ui_draw_utf8(58, 218, "でお楽しみいただけます。", C4_INK & 0x0FFF);
            ui_draw_utf8(58, 252, "右の QR コードをスマホで", C4_INK & 0x0FFF);
            ui_draw_utf8(58, 278, "読み取りストアページへ。", C4_INK & 0x0FFF);
            ui_draw_panel(58, 328, 524, 34, C4_BTN_SEL, C4_BLUE);
            const char *url = "https://mc2.wawe.jp/";
            int uw = measure_utf8(url);
            ui_draw_utf8(320 - uw / 2, 335, url, C4_BLUE & 0x0FFF);
            ui_draw_utf8(58, 396, "A / B / START：戻る   Y：言語切替", C4_MUTED & 0x0FFF);
        }
    }

    if (ui->toast_timer > 0 && ui->toast_msg) {
        int tw = measure_utf8(ui->toast_msg);
        int bw = tw + 36;
        int bx = 320 - bw / 2;
        ui_draw_panel(bx, 18, bw, 34, C4_TOAST_BG, C4_GOLD);
        ui_draw_utf8(bx + 18, 25, ui->toast_msg, 0xFFF);
    }

    pvr_txr_load(g_ui_buf, g_vram_ui, UI_TEX_SZ);
}

static void submit_quad(pvr_poly_hdr_t *hdr, float x0, float y0, float x1, float y1,
                        float z, float u0, float v0, float u1, float v1, uint32_t argb) {
    pvr_vertex_t vert;
    pvr_prim(hdr, sizeof(pvr_poly_hdr_t));

    vert.flags = PVR_CMD_VERTEX;
    vert.x = x0; vert.y = y0; vert.z = z; vert.u = u0; vert.v = v0;
    vert.argb = argb; vert.oargb = 0;
    pvr_prim(&vert, sizeof(vert));

    vert.x = x1; vert.y = y0; vert.z = z; vert.u = u1; vert.v = v0;
    pvr_prim(&vert, sizeof(vert));

    vert.x = x0; vert.y = y1; vert.z = z; vert.u = u0; vert.v = v1;
    pvr_prim(&vert, sizeof(vert));

    vert.flags = PVR_CMD_VERTEX_EOL;
    vert.x = x1; vert.y = y1; vert.z = z; vert.u = u1; vert.v = v1;
    pvr_prim(&vert, sizeof(vert));
}

void render_frame(const DcStory *story, const DcUiState *ui) {
    (void)story;
    pvr_poly_cxt_t cxt;
    pvr_poly_hdr_t hdr;

    pvr_wait_ready();
    pvr_scene_begin();

    /* 1. Opaque Background (RGB565 1024x512, active 640x480) */
    pvr_list_begin(PVR_LIST_OP_POLY);
    pvr_poly_cxt_txr(&cxt, PVR_LIST_OP_POLY,
                     PVR_TXRFMT_RGB565 | PVR_TXRFMT_NONTWIDDLED,
                     BG_TEX_W, BG_TEX_H, g_vram_bg, PVR_FILTER_NONE);
    pvr_poly_compile(&hdr, &cxt);
    submit_quad(&hdr, 0.0f, 0.0f, 640.0f, 480.0f, 1.0f,
                0.0f, 0.0f, 640.0f / 1024.0f, 480.0f / 512.0f, 0xFFFFFFFFu);
    pvr_list_finish();

    /* 2. Translucent Layer: Logo or Characters + Software UI Overlay */
    pvr_list_begin(PVR_LIST_TR_POLY);

    if (ui->mode == SCREEN_TITLE || ui->mode == SCREEN_STEAM_QR) {
        pvr_poly_cxt_txr(&cxt, PVR_LIST_TR_POLY,
                         PVR_TXRFMT_ARGB4444 | PVR_TXRFMT_NONTWIDDLED,
                         LOGO_TEX_W, LOGO_TEX_H, g_vram_logo, PVR_FILTER_BILINEAR);
        cxt.txr.uv_clamp = PVR_UVCLAMP_UV;
        pvr_poly_compile(&hdr, &cxt);
        submit_quad(&hdr, 64.0f, 20.0f, 64.0f + 512.0f, 20.0f + 256.0f, 2.0f,
                    0.0f, 0.0f, 1.0f, 1.0f, 0xFFFFFFFFu);
    } else {
        for (int i = 0; i < g_active_actor_count; i++) {
            const DcActor *a = &g_active_actors[i];
            if (a->char_id < 0) continue;
            pvr_poly_cxt_txr(&cxt, PVR_LIST_TR_POLY,
                             PVR_TXRFMT_ARGB4444 | PVR_TXRFMT_NONTWIDDLED,
                             CH_TEX_W, CH_TEX_H, g_vram_actors[i], PVR_FILTER_BILINEAR);
            cxt.txr.uv_clamp = PVR_UVCLAMP_UV;
            pvr_poly_compile(&hdr, &cxt);

            float scale = (a->scale_pct > 0) ? ((float)a->scale_pct / 100.0f) : 1.0f;
            float qw = 512.0f * scale;
            float qh = 480.0f * scale;
            float x0 = (float)a->center_x_px - qw * 0.5f;
            float x1 = x0 + qw;
            float y1 = ui->hide_ui ? 480.0f : (float)a->bottom_y_px;
            float y0 = y1 - qh;
            int flip   = (a->flags & DC_ACTOR_FLAG_FLIP) != 0;
            int dimmed = (a->flags & DC_ACTOR_FLAG_DIMMED) != 0;
            int front  = (a->flags & DC_ACTOR_FLAG_FRONT) != 0;
            float u0 = flip ? 1.0f : 0.0f;
            float u1 = flip ? 0.0f : 1.0f;
            float z = (front ? 2.6f : 2.0f) + 0.1f * (float)i;
            uint32_t argb = dimmed ? 0xFFC2C2C2u : 0xFFFFFFFFu;
            submit_quad(&hdr, x0, y0, x1, y1, z,
                        u0, 0.0f, u1, 480.0f / 512.0f, argb);
        }
    }

    pvr_poly_cxt_txr(&cxt, PVR_LIST_TR_POLY,
                     PVR_TXRFMT_ARGB4444 | PVR_TXRFMT_NONTWIDDLED,
                     UI_TEX_W, UI_TEX_H, g_vram_ui, PVR_FILTER_NONE);
    cxt.txr.uv_clamp = PVR_UVCLAMP_UV;
    pvr_poly_compile(&hdr, &cxt);
    submit_quad(&hdr, 0.0f, 0.0f, 640.0f, 480.0f, 5.0f,
                0.0f, 0.0f, 640.0f / 1024.0f, 480.0f / 512.0f, 0xFFFFFFFFu);

    if (ui->mode == SCREEN_STEAM_QR) {
        pvr_poly_cxt_txr(&cxt, PVR_LIST_TR_POLY,
                         PVR_TXRFMT_ARGB4444 | PVR_TXRFMT_NONTWIDDLED,
                         QR_TEX_W, QR_TEX_H, g_vram_qr, PVR_FILTER_NONE);
        cxt.txr.uv_clamp = PVR_UVCLAMP_UV;
        pvr_poly_compile(&hdr, &cxt);
        submit_quad(&hdr, 376.0f, 96.0f, 376.0f + 204.0f, 96.0f + 204.0f, 6.0f,
                    0.0f, 0.0f, 204.0f / 256.0f, 204.0f / 256.0f, 0xFFFFFFFFu);
    }

    pvr_list_finish();
    pvr_scene_finish();
}
