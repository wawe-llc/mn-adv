#include "render.h"
#include "cdio.h"
#include <psxgpu.h>
#include <psxetc.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define SCREEN_W 320
#define SCREEN_H 240

#define BG_W 320
#define BG_H 240
#define CH_W 160
#define CH_H 216
#define LOGO_W 240
#define LOGO_H 120
#define QR_W 120
#define QR_H 120

#define UI_HALF_W 160
#define UI_H      240
#define UI_HALF_BYTES ((UI_HALF_W / 2) * UI_H) /* 19200 bytes */

#define OT_LEN        16
#define PRIM_BUF_SIZE 16384

/* VRAM coordinates (1024x512 halfwords) */
#define VRAM_BG_X    320
#define VRAM_BG_Y    0
#define VRAM_CH0_X   512
#define VRAM_CH1_X   640
#define VRAM_CH2_X   768
#define VRAM_CH_Y    0
#define VRAM_LOGO_X  896
#define VRAM_LOGO_Y  0
#define VRAM_QR_X    896
#define VRAM_QR_Y    128
#define VRAM_UI_L_X  320
#define VRAM_UI_R_X  384
#define VRAM_UI_Y    256

#define CLUT_Y_BG    480
#define CLUT_Y_CH0   481
#define CLUT_Y_CH1   482
#define CLUT_Y_CH2   483
#define CLUT_Y_LOGO  484
#define CLUT_Y_QR    485
#define CLUT_Y_UI    486

#define PS1_RGB(r, g, b) ((uint16_t)((((b) >> 3) << 10) | (((g) >> 3) << 5) | ((r) >> 3)))
#define PS1_RGBA(r, g, b, stp) ((uint16_t)(((stp) << 15) | PS1_RGB((r), (g), (b))))

/* 4-bit UI palette indices */
#define UI_TRANSP     0u
#define UI_PAPER_TR   1u  /* STP=1 translucent parchment */
#define UI_PAPER_SOL  2u  /* opaque parchment */
#define UI_BTN_SEL    3u  /* warm gold selected button */
#define UI_BLUE       4u  /* cobalt #284C7D */
#define UI_INK        5u  /* deep ink #182C4C */
#define UI_MUTED      6u  /* muted gray-blue */
#define UI_SCRIM      7u  /* STP=1 dim dark scrim */
#define UI_WHITE      8u  /* crisp white */
#define UI_GOLD       9u  /* gold toast border */
#define UI_TOAST_BG   10u /* dark navy toast fill */
#define UI_AA_INK2    11u
#define UI_AA_INK1    12u
#define UI_AA_BLUE2   13u
#define UI_AA_W2      14u
#define UI_AA_W1      15u

static const uint16_t g_ui_clut[16] = {
    0x0000,
    PS1_RGBA(246, 238, 220, 1),
    PS1_RGBA(248, 242, 228, 0),
    PS1_RGBA(252, 234, 166, 0),
    PS1_RGBA(40,  76,  125, 0),
    PS1_RGBA(20,  38,  68,  0),
    PS1_RGBA(76,  94,  118, 0),
    PS1_RGBA(14,  14,  22,  1),
    PS1_RGBA(248, 248, 248, 0),
    PS1_RGBA(204, 158, 60,  0),
    PS1_RGBA(18,  36,  68,  0),
    PS1_RGBA(68,  82,  104, 0),
    PS1_RGBA(140, 146, 158, 0),
    PS1_RGBA(96,  122, 154, 0),
    PS1_RGBA(180, 184, 192, 0),
    PS1_RGBA(100, 104, 116, 0),
};

#define GLYPH_CELL 12
#define GLYPH_BYTES 36

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t version;
    uint32_t glyph_count;
    uint32_t cell_size;
} Ps1FontHeader;

typedef struct __attribute__((packed)) {
    uint8_t advance;
    int8_t bearing_x;
    int8_t bearing_y;
    uint8_t pad;
    uint8_t bitmap[GLYPH_BYTES];
} Ps1Glyph;

typedef struct {
    DISPENV disp;
    DRAWENV draw;
    uint32_t ot[OT_LEN];
    uint8_t prim[PRIM_BUF_SIZE];
} RenderBuf;

static RenderBuf g_rb[2];
static int g_db = 0;
static uint8_t *g_next_prim = NULL;

static uint8_t *g_ui_left = NULL;
static uint8_t *g_ui_right = NULL;

static Ps1FontHeader g_font_hdr;
static uint32_t *g_font_cps = NULL;
static Ps1Glyph *g_glyphs = NULL;

static int g_loaded_bg_id = -99;
static int g_loaded_char_ids[MNADV_MAX_ACTORS] = { -99, -99, -99 };
static int g_active_actor_count = 0;
static Ps1Actor g_active_actors[MNADV_MAX_ACTORS];

static void upload_8bit_asset(const uint8_t *buf, int vx, int vy, int w, int h, int cx, int cy) {
    RECT crect = { (int16_t)cx, (int16_t)cy, 256, 1 };
    LoadImage(&crect, (const uint32_t *)buf);
    DrawSync(0);

    RECT prect = { (int16_t)vx, (int16_t)vy, (int16_t)(w / 2), (int16_t)h };
    LoadImage(&prect, (const uint32_t *)(buf + 512));
    DrawSync(0);
}

static int load_font_bin(const char *path) {
    size_t sz = 0;
    if (cdio_read_file_to_scratch(path, &sz) != 0 || sz < sizeof(g_font_hdr)) {
        printf("render: missing %s\n", path);
        return -1;
    }

    const uint8_t *scratch = cdio_scratch();
    memcpy(&g_font_hdr, scratch, sizeof(g_font_hdr));
    if (memcmp(g_font_hdr.magic, "MC2F", 4) != 0 || g_font_hdr.version != 1) {
        printf("render: bad FONT.BIN header\n");
        return -1;
    }

    size_t cp_sz = (size_t)g_font_hdr.glyph_count * sizeof(uint32_t);
    size_t gl_sz = (size_t)g_font_hdr.glyph_count * sizeof(Ps1Glyph);
    if (sizeof(g_font_hdr) + cp_sz + gl_sz > sz) {
        printf("render: truncated FONT.BIN\n");
        return -1;
    }

    g_font_cps = (uint32_t *)malloc(cp_sz);
    g_glyphs = (Ps1Glyph *)malloc(gl_sz);
    if (!g_font_cps || !g_glyphs) {
        printf("render: FONT.BIN OOM\n");
        return -1;
    }

    memcpy(g_font_cps, scratch + sizeof(g_font_hdr), cp_sz);
    memcpy(g_glyphs, scratch + sizeof(g_font_hdr) + cp_sz, gl_sz);
    printf("render: loaded %lu glyphs\n", (unsigned long)g_font_hdr.glyph_count);
    return 0;
}

static int find_glyph_idx(uint32_t cp) {
    if (!g_font_cps || g_font_hdr.glyph_count == 0) return -1;
    uint32_t lo = 0, hi = g_font_hdr.glyph_count;
    while (lo < hi) {
        uint32_t mid = lo + ((hi - lo) >> 1);
        uint32_t m_cp = g_font_cps[mid];
        if (m_cp == cp) return (int)mid;
        if (m_cp < cp) lo = mid + 1;
        else hi = mid;
    }
    return -1;
}

static inline void ui_put_px(int x, int y, uint8_t col) {
    if ((unsigned)x >= SCREEN_W || (unsigned)y >= SCREEN_H) return;
    uint8_t *buf = (x < UI_HALF_W) ? g_ui_left : g_ui_right;
    int lx = (x < UI_HALF_W) ? x : (x - UI_HALF_W);
    size_t idx = (size_t)y * (UI_HALF_W / 2) + (size_t)(lx >> 1);
    if (lx & 1) {
        buf[idx] = (uint8_t)((buf[idx] & 0x0Fu) | ((col & 0x0Fu) << 4));
    } else {
        buf[idx] = (uint8_t)((buf[idx] & 0xF0u) | (col & 0x0Fu));
    }
}

static void ui_fill_rect(int x, int y, int w, int h, uint8_t col) {
    if (x < 0) { w += x; x = 0; }
    if (y < 0) { h += y; y = 0; }
    if (x + w > SCREEN_W) w = SCREEN_W - x;
    if (y + h > SCREEN_H) h = SCREEN_H - y;
    if (w <= 0 || h <= 0) return;

    for (int py = y; py < y + h; py++) {
        for (int px = x; px < x + w; px++) {
            ui_put_px(px, py, col);
        }
    }
}

static void ui_stroke_rect(int x, int y, int w, int h, int thick, uint8_t col) {
    ui_fill_rect(x, y, w, thick, col);
    ui_fill_rect(x, y + h - thick, w, thick, col);
    ui_fill_rect(x, y, thick, h, col);
    ui_fill_rect(x + w - thick, y, thick, h, col);
}

static void ui_draw_panel(int x, int y, int w, int h, uint8_t fill, uint8_t border) {
    ui_fill_rect(x, y, w, h, fill);
    ui_stroke_rect(x, y, w, h, 1, border);
    ui_stroke_rect(x + 2, y + 2, w - 4, h - 4, 1, border);
}

static uint8_t map_aa_color(uint8_t fg_col, uint8_t lvl) {
    if (lvl >= 3) return fg_col;
    if (fg_col == UI_INK)   return (lvl == 2) ? UI_AA_INK2 : UI_AA_INK1;
    if (fg_col == UI_BLUE)  return (lvl == 2) ? UI_AA_BLUE2 : UI_AA_INK1;
    if (fg_col == UI_WHITE) return (lvl == 2) ? UI_AA_W2 : UI_AA_W1;
    if (fg_col == UI_MUTED) return (lvl == 2) ? UI_AA_INK1 : UI_TRANSP;
    return (lvl == 2) ? fg_col : UI_TRANSP;
}

static void ui_draw_glyph_idx(int pen_x, int top_y, int gidx, uint8_t fg_col) {
    if (gidx < 0 || (uint32_t)gidx >= g_font_hdr.glyph_count) return;
    const Ps1Glyph *g = &g_glyphs[gidx];
    int gx0 = pen_x + g->bearing_x;
    int gy0 = top_y + g->bearing_y;

    for (int cy = 0; cy < GLYPH_CELL; cy++) {
        int dy = gy0 + cy;
        if ((unsigned)dy >= SCREEN_H) continue;
        const uint8_t *row = g->bitmap + cy * 3;
        for (int cx = 0; cx < GLYPH_CELL; cx++) {
            uint8_t b = row[cx >> 2];
            uint8_t lvl = (uint8_t)((b >> ((cx & 3) * 2)) & 3u);
            if (!lvl) continue;
            uint8_t c = map_aa_color(fg_col, lvl);
            if (c != UI_TRANSP) {
                ui_put_px(gx0 + cx, dy, c);
            }
        }
    }
}

static int measure_glyph_str(const uint16_t *gids, uint32_t len) {
    int w = 0;
    uint32_t nl_cp = (uint32_t)find_glyph_idx('\n');
    for (uint32_t i = 0; i < len; i++) {
        uint16_t gi = gids[i];
        if (gi == nl_cp) break;
        w += (gi < g_font_hdr.glyph_count) ? g_glyphs[gi].advance : 6;
    }
    return w;
}

static uint32_t next_utf8(const char **p) {
    const uint8_t *s = (const uint8_t *)*p;
    if (*s == 0) return 0;
    uint32_t cp;
    if (s[0] < 0x80) {
        cp = s[0]; *p += 1;
    } else if ((s[0] & 0xE0) == 0xC0 && s[1]) {
        cp = ((s[0] & 0x1Fu) << 6) | (s[1] & 0x3Fu); *p += 2;
    } else if ((s[0] & 0xF0) == 0xE0 && s[1] && s[2]) {
        cp = ((s[0] & 0x0Fu) << 12) | ((s[1] & 0x3Fu) << 6) | (s[2] & 0x3Fu); *p += 3;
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
        int gi = find_glyph_idx(cp);
        w += (gi >= 0) ? g_glyphs[gi].advance : 6;
    }
    return w;
}

static void ui_draw_utf8(int x, int y, const char *str, uint8_t col) {
    int cx = x;
    const char *p = str;
    uint32_t cp;
    while ((cp = next_utf8(&p)) != 0) {
        int gi = find_glyph_idx(cp);
        ui_draw_glyph_idx(cx, y, gi, col);
        cx += (gi >= 0) ? g_glyphs[gi].advance : 6;
    }
}

void render_compute_pages(const Ps1Story *story, Ps1UiState *ui) {
    ui->page_idx = 0;
    ui->page_count = 1;
    ui->page_starts[0] = 0;

    const Ps1StoryNode *n = story_node(story, ui->node_id);
    if (!n || n->text_len == 0) {
        ui->page_starts[1] = 0;
        return;
    }

    const uint16_t *gids = story_str(story, n->text_off);
    if (!gids) {
        ui->page_starts[1] = 0;
        return;
    }

    int gi_nl = find_glyph_idx('\n');
    int gi_cr = find_glyph_idx('\r');
    int gi_sp = find_glyph_idx(' ');

    const int max_w = 284;
    const int max_lines = 4;
    int cx = 0;
    int line = 0;
    int pages = 0;
    ui->page_starts[pages++] = 0;

    for (uint16_t i = 0; i < n->text_len; i++) {
        uint16_t gi = gids[i];
        if ((int)gi == gi_cr) continue;
        if ((int)gi == gi_nl) {
            cx = 0;
            line++;
            if (line >= max_lines) {
                if (pages < MNADV_MAX_PAGES && (i + 1) < n->text_len) {
                    ui->page_starts[pages++] = (uint16_t)(i + 1);
                } else {
                    break;
                }
                line = 0;
            }
            continue;
        }
        int adv = (gi < g_font_hdr.glyph_count) ? g_glyphs[gi].advance : 6;
        if (cx > 0 && cx + adv > max_w) {
            cx = 0;
            line++;
            if (line >= max_lines) {
                uint16_t next_start = ((int)gi == gi_sp) ? (uint16_t)(i + 1) : i;
                if (pages < MNADV_MAX_PAGES && next_start < n->text_len) {
                    ui->page_starts[pages++] = next_start;
                } else {
                    break;
                }
                line = 0;
                if ((int)gi == gi_sp) continue;
            } else if ((int)gi == gi_sp) {
                continue;
            }
        }
        cx += adv;
    }
    ui->page_starts[pages] = n->text_len;
    ui->page_count = pages;
}

static void ui_draw_glyph_range(int x, int y, int max_w, int line_h,
                                const uint16_t *gids, uint16_t start, uint16_t end,
                                uint8_t col, int max_lines) {
    int gi_nl = find_glyph_idx('\n');
    int gi_cr = find_glyph_idx('\r');
    int gi_sp = find_glyph_idx(' ');

    int cx = x;
    int cy = y;
    int line = 0;
    for (uint16_t i = start; i < end; i++) {
        uint16_t gi = gids[i];
        if ((int)gi == gi_cr) continue;
        if ((int)gi == gi_nl) {
            cx = x;
            cy += line_h;
            line++;
            if (line >= max_lines) break;
            continue;
        }
        int adv = (gi < g_font_hdr.glyph_count) ? g_glyphs[gi].advance : 6;
        if (cx > x && cx + adv > x + max_w) {
            cx = x;
            cy += line_h;
            line++;
            if (line >= max_lines) break;
            if ((int)gi == gi_sp) continue;
        }
        ui_draw_glyph_idx(cx, cy, (int)gi, col);
        cx += adv;
    }
}

void render_init_gpu(void) {
    ResetGraph(0);
    SetVideoMode(MODE_NTSC);

    SetDefDispEnv(&g_rb[0].disp, 0, 0, SCREEN_W, SCREEN_H);
    SetDefDrawEnv(&g_rb[0].draw, 0, SCREEN_H, SCREEN_W, SCREEN_H);
    setRGB0(&g_rb[0].draw, 12, 12, 16);
    g_rb[0].draw.isbg = 1;
    g_rb[0].draw.dtd = 1;

    SetDefDispEnv(&g_rb[1].disp, 0, SCREEN_H, SCREEN_W, SCREEN_H);
    SetDefDrawEnv(&g_rb[1].draw, 0, 0, SCREEN_W, SCREEN_H);
    setRGB0(&g_rb[1].draw, 12, 12, 16);
    g_rb[1].draw.isbg = 1;
    g_rb[1].draw.dtd = 1;

    g_db = 0;
    g_next_prim = g_rb[0].prim;
    ClearOTagR(g_rb[0].ot, OT_LEN);
    ClearOTagR(g_rb[1].ot, OT_LEN);

    PutDispEnv(&g_rb[0].disp);
    PutDrawEnv(&g_rb[0].draw);
    SetDispMask(1);
}

int render_init(void) {

    g_ui_left = (uint8_t *)malloc(UI_HALF_BYTES);
    g_ui_right = (uint8_t *)malloc(UI_HALF_BYTES);
    if (!g_ui_left || !g_ui_right) {
        printf("render_init: UI OOM\n");
        return -1;
    }
    memset(g_ui_left, 0, UI_HALF_BYTES);
    memset(g_ui_right, 0, UI_HALF_BYTES);

    RECT uic = { 0, CLUT_Y_UI, 16, 1 };
    LoadImage(&uic, (const uint32_t *)g_ui_clut);
    DrawSync(0);

    if (load_font_bin("\\DATA\\FONT.BIN;1") != 0) return -1;

    size_t sz = 0;
    if (cdio_read_file_to_scratch("\\DATA\\TITLELG.PSC;1", &sz) == 0) {
        upload_8bit_asset(cdio_scratch(), VRAM_LOGO_X, VRAM_LOGO_Y, LOGO_W, LOGO_H, 0, CLUT_Y_LOGO);
    }
    if (cdio_read_file_to_scratch("\\DATA\\STEAMQR.PSC;1", &sz) == 0) {
        upload_8bit_asset(cdio_scratch(), VRAM_QR_X, VRAM_QR_Y, QR_W, QR_H, 0, CLUT_Y_QR);
    }

    return 0;
}

void render_shutdown(void) {
    if (g_font_cps) { free(g_font_cps); g_font_cps = NULL; }
    if (g_glyphs)   { free(g_glyphs);   g_glyphs = NULL; }
    if (g_ui_left)  { free(g_ui_left);  g_ui_left = NULL; }
    if (g_ui_right) { free(g_ui_right); g_ui_right = NULL; }
}

void render_load_title(void) {
    g_loaded_bg_id = -2;
    g_active_actor_count = 0;
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) g_loaded_char_ids[i] = -99;

    size_t sz = 0;
    if (cdio_read_file_to_scratch("\\DATA\\TITLEBG.PSB;1", &sz) == 0) {
        upload_8bit_asset(cdio_scratch(), VRAM_BG_X, VRAM_BG_Y, BG_W, BG_H, 0, CLUT_Y_BG);
    }
}

void render_sync_scene(const Ps1Story *story, const Ps1UiState *ui) {
    const Ps1StoryNode *n = story_node(story, ui->node_id);
    if (!n) return;

    cdio_batch_begin();
    size_t sz = 0;
    if (n->bg_id >= 0 && n->bg_id != g_loaded_bg_id) {
        if (cdio_read_bg_to_scratch(n->bg_id, &sz) == 0) {
            upload_8bit_asset(cdio_scratch(), VRAM_BG_X, VRAM_BG_Y, BG_W, BG_H, 0, CLUT_Y_BG);
            g_loaded_bg_id = n->bg_id;
        }
    }

    int cnt = n->actor_count;
    if (cnt > MNADV_MAX_ACTORS) cnt = MNADV_MAX_ACTORS;
    g_active_actor_count = cnt;

    static const int ch_vx[3] = { VRAM_CH0_X, VRAM_CH1_X, VRAM_CH2_X };
    static const int ch_cy[3] = { CLUT_Y_CH0, CLUT_Y_CH1, CLUT_Y_CH2 };

    for (int i = 0; i < cnt; i++) {
        g_active_actors[i] = n->actors[i];
        int cid = n->actors[i].char_id;
        if (cid >= 0 && cid != g_loaded_char_ids[i]) {
            if (cdio_read_char_to_scratch(cid, &sz) == 0) {
                upload_8bit_asset(cdio_scratch(), ch_vx[i], VRAM_CH_Y, CH_W, CH_H, 0, ch_cy[i]);
                g_loaded_char_ids[i] = cid;
            }
        }
    }
    cdio_batch_end();
}

void render_rebuild_ui(const Ps1Story *story, const Ps1UiState *ui) {
    memset(g_ui_left, 0, UI_HALF_BYTES);
    memset(g_ui_right, 0, UI_HALF_BYTES);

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
            int bx = 86;
            int by = 128 + i * 21;
            int bw = 148;
            int bh = 18;
            int selected = (ui->title_cursor == i);
            int disabled = (i == 1 && !ui->has_save);
            uint8_t fill = selected ? UI_BTN_SEL : UI_PAPER_SOL;
            uint8_t border = selected ? UI_BLUE : UI_MUTED;
            uint8_t txt_col = disabled ? UI_MUTED : UI_INK;

            ui_draw_panel(bx, by, bw, bh, fill, border);
            int tw = measure_utf8(items[i]);
            ui_draw_utf8(bx + (bw - tw) / 2, by + 3, items[i], txt_col);
        }

        const char *sub = "PS1 Free Edition (Ch.1-2)";
        int sw = measure_utf8(sub);
        ui_fill_rect(160 - sw / 2 - 8, 217, sw + 16, 15, UI_TOAST_BG);
        ui_draw_utf8(160 - sw / 2, 219, sub, UI_WHITE);
    } else if (ui->mode == SCREEN_GAMEPLAY) {
        const Ps1StoryNode *n = story_node(story, ui->node_id);
        if (n && !ui->hide_ui) {
            int on_last_page = (ui->page_idx + 1 >= ui->page_count);
            if (n->choice_count > 0 && on_last_page) {
                int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                int start_y = (cnt == 1) ? 98 : (98 - cnt * 12);
                for (int i = 0; i < cnt; i++) {
                    int bx = 56;
                    int by = start_y + i * 24;
                    int bw = 208;
                    int bh = 20;
                    int sel = (ui->choice_cursor == i);
                    ui_draw_panel(bx, by, bw, bh, sel ? UI_BTN_SEL : UI_PAPER_SOL, UI_BLUE);
                    const uint16_t *cs = story_str(story, n->choice_off[i]);
                    if (cs) {
                        int tw = measure_glyph_str(cs, n->choice_len[i]);
                        int tx = bx + (bw - tw) / 2;
                        if (tx < bx + 6) tx = bx + 6;
                        ui_draw_glyph_range(tx, by + 4, bw - 12, 12, cs, 0, n->choice_len[i], UI_INK, 1);
                    }
                }
            }

            /* Speaker nameplate tab above dialogue box */
            if (n->speaker_len > 0) {
                const uint16_t *spk = story_str(story, n->speaker_off);
                if (spk) {
                    int sw = measure_glyph_str(spk, n->speaker_len);
                    int pw = sw + 16;
                    if (pw < 64) pw = 64;
                    if (pw > 168) pw = 168;
                    ui_draw_panel(12, 146, pw, 17, UI_PAPER_SOL, UI_BLUE);
                    ui_draw_glyph_range(20, 149, pw - 14, 12, spk, 0, n->speaker_len, UI_BLUE, 1);
                }
            }

            /* Main parchment dialogue box */
            ui_draw_panel(12, 164, 296, 70, UI_PAPER_SOL, UI_BLUE);
            if (n->text_len > 0) {
                const uint16_t *txt = story_str(story, n->text_off);
                if (txt) {
                    int p = ui->page_idx;
                    if (p < 0) p = 0;
                    if (p >= ui->page_count) p = ui->page_count - 1;
                    uint16_t s0 = ui->page_starts[p];
                    uint16_t s1 = ui->page_starts[p + 1];
                    ui_draw_glyph_range(18, 169, 284, 13, txt, s0, s1, UI_INK, 4);
                }
            }

            /* Bottom prompt hint + page / advance indicator */
            const char *hint = (ui->locale == MNADV_LOCALE_ZH)
                ? "×:确定  ○:隐藏  □:存档  △:语言  START:菜单"
                : "×:決定  ○:非表示  □:保存  △:言語  START:MENU";
            ui_draw_utf8(18, 220, hint, UI_MUTED);

            if (ui->page_count > 1) {
                char pbuf[16];
                snprintf(pbuf, sizeof(pbuf), "%d/%d %s",
                         ui->page_idx + 1, ui->page_count,
                         on_last_page ? (n->choice_count == 0 ? "▼" : "") : "▶");
                int pw = measure_utf8(pbuf);
                ui_draw_utf8(302 - pw, 220, pbuf, UI_BLUE);
            } else if (n->choice_count == 0) {
                ui_draw_utf8(292, 220, "▼", UI_BLUE);
            }
        }
    } else if (ui->mode == SCREEN_PAUSE) {
        ui_fill_rect(0, 0, SCREEN_W, SCREEN_H, UI_SCRIM);
        ui_draw_panel(52, 24, 216, 192, UI_PAPER_SOL, UI_BLUE);
        const char *hdr = "PAUSE MENU";
        int hw = measure_utf8(hdr);
        ui_draw_utf8(160 - hw / 2, 32, hdr, UI_BLUE);

        const char *opts_ja[6] = {
            "ゲームに戻る",
            "メモリーカードにセーブ (Slot1)",
            "メモリーカードからロード",
            "言語切替：日本語 / 简体中文",
            "Steam 製品版 (QR)",
            "タイトルへ戻る"
        };
        const char *opts_zh[6] = {
            "继续游戏（返回剧情）",
            "存档到记忆卡 (Slot1)",
            "从记忆卡读取存档",
            "切换语言：日本語 / 简体中文",
            "Steam 完整版 (QR)",
            "返回标题界面"
        };
        const char **opts = (ui->locale == MNADV_LOCALE_ZH) ? opts_zh : opts_ja;
        for (int i = 0; i < 6; i++) {
            int bx = 64;
            int by = 52 + i * 25;
            int bw = 192;
            int bh = 20;
            int sel = (ui->pause_cursor == i);
            ui_draw_panel(bx, by, bw, bh, sel ? UI_BTN_SEL : UI_PAPER_SOL, sel ? UI_BLUE : UI_MUTED);
            int tw = measure_utf8(opts[i]);
            ui_draw_utf8(bx + (bw - tw) / 2, by + 4, opts[i], UI_INK);
        }
    } else if (ui->mode == SCREEN_STEAM_QR) {
        ui_fill_rect(0, 0, SCREEN_W, SCREEN_H, UI_SCRIM);
        ui_draw_panel(10, 14, 300, 212, UI_PAPER_SOL, UI_BLUE);

        if (ui->locale == MNADV_LOCALE_ZH) {
            ui_draw_utf8(18, 22, "Steam 完整版购买指引", UI_BLUE);
            ui_fill_rect(18, 36, 152, 2, UI_BLUE);
            ui_draw_utf8(18, 45, "免费体验版（第1–2章）", UI_INK);
            ui_draw_utf8(18, 59, "至此结束。", UI_INK);
            ui_draw_utf8(18, 78, "第3章起的完整剧情、", UI_INK);
            ui_draw_utf8(18, 92, "高清CG、6国语言与成就", UI_INK);
            ui_draw_utf8(18, 106, "可在 Steam 完整版体验。", UI_INK);
            ui_draw_utf8(18, 126, "请用手机扫描右侧二维码", UI_INK);
            ui_draw_utf8(18, 140, "前往 Steam 商店主页。", UI_INK);
            ui_draw_panel(18, 174, 284, 20, UI_BTN_SEL, UI_BLUE);
            const char *url = "https://mc2.wawe.jp/";
            int uw = measure_utf8(url);
            ui_draw_utf8(160 - uw / 2, 178, url, UI_BLUE);
            ui_draw_utf8(18, 204, "× / ○ / START：返回   △：切换语言", UI_MUTED);
        } else {
            ui_draw_utf8(18, 22, "Steam 製品版のご案内", UI_BLUE);
            ui_fill_rect(18, 36, 152, 2, UI_BLUE);
            ui_draw_utf8(18, 45, "無料体験版（第1・2章）は", UI_INK);
            ui_draw_utf8(18, 59, "ここまでです。", UI_INK);
            ui_draw_utf8(18, 78, "第3章以降の物語・高画質CG・", UI_INK);
            ui_draw_utf8(18, 92, "全6言語・実績は Steam 製品版", UI_INK);
            ui_draw_utf8(18, 106, "でお楽しみ頂けます。", UI_INK);
            ui_draw_utf8(18, 126, "右の QR コードをスマホで", UI_INK);
            ui_draw_utf8(18, 140, "読み取りストアページへ。", UI_INK);
            ui_draw_panel(18, 174, 284, 20, UI_BTN_SEL, UI_BLUE);
            const char *url = "https://mc2.wawe.jp/";
            int uw = measure_utf8(url);
            ui_draw_utf8(160 - uw / 2, 178, url, UI_BLUE);
            ui_draw_utf8(18, 204, "× / ○ / START：戻る   △：言語切替", UI_MUTED);
        }
    }

    if (ui->toast_timer > 0 && ui->toast_msg) {
        int tw = measure_utf8(ui->toast_msg);
        int bw = tw + 20;
        int bx = 160 - bw / 2;
        ui_draw_panel(bx, 8, bw, 18, UI_TOAST_BG, UI_GOLD);
        ui_draw_utf8(bx + 10, 11, ui->toast_msg, UI_WHITE);
    }

    RECT rl = { VRAM_UI_L_X, VRAM_UI_Y, UI_HALF_W / 4, UI_H };
    LoadImage(&rl, (const uint32_t *)g_ui_left);
    DrawSync(0);

    RECT rr = { VRAM_UI_R_X, VRAM_UI_Y, UI_HALF_W / 4, UI_H };
    LoadImage(&rr, (const uint32_t *)g_ui_right);
    DrawSync(0);
}

static void add_ft4(RenderBuf *rb, int z, int x, int y, int w, int h,
                    int tp, int abr, int vx, int vy, int cx, int cy,
                    uint8_t u0, uint8_t v0, uint8_t u1, uint8_t v1,
                    uint8_t r, uint8_t g, uint8_t b, int semi_trans) {
    POLY_FT4 *p = (POLY_FT4 *)g_next_prim;
    g_next_prim += sizeof(POLY_FT4);
    setPolyFT4(p);
    setSemiTrans(p, semi_trans ? 1 : 0);
    setShadeTex(p, 0);
    setRGB0(p, r, g, b);
    setXY4(p, x, y, x + w, y, x, y + h, x + w, y + h);
    setUV4(p, u0, v0, u1, v0, u0, v1, u1, v1);
    setTPage(p, tp, abr, vx, vy);
    setClut(p, cx, cy);
    addPrim(&rb->ot[z], p);
}

void render_frame(const Ps1Story *story, const Ps1UiState *ui) {
    (void)story;
    RenderBuf *rb = &g_rb[g_db];
    ClearOTagR(rb->ot, OT_LEN);
    g_next_prim = rb->prim;

    /* 1. Opaque 320x240 Background CG (split into 128 + 192 so u <= 192 < 255) */
    add_ft4(rb, 15, 0, 0, 128, SCREEN_H,
            1, 0, VRAM_BG_X, VRAM_BG_Y, 0, CLUT_Y_BG,
            0, 0, 128, SCREEN_H, 0x80, 0x80, 0x80, 0);
    add_ft4(rb, 15, 128, 0, 192, SCREEN_H,
            1, 0, VRAM_BG_X + 64, VRAM_BG_Y, 0, CLUT_Y_BG,
            0, 0, 192, SCREEN_H, 0x80, 0x80, 0x80, 0);

    /* 2. Title Logo or Standing Actors */
    if (ui->mode == SCREEN_TITLE || ui->mode == SCREEN_STEAM_QR) {
        add_ft4(rb, 11, 40, 4, LOGO_W, LOGO_H,
                1, 0, VRAM_LOGO_X, VRAM_LOGO_Y, 0, CLUT_Y_LOGO,
                0, 0, LOGO_W, LOGO_H, 0x80, 0x80, 0x80, 0);
    } else {
        static const int ch_vx[3] = { VRAM_CH0_X, VRAM_CH1_X, VRAM_CH2_X };
        static const int ch_cy[3] = { CLUT_Y_CH0, CLUT_Y_CH1, CLUT_Y_CH2 };

        for (int i = 0; i < g_active_actor_count; i++) {
            const Ps1Actor *a = &g_active_actors[i];
            if (a->char_id < 0) continue;

            int sc = (a->scale_pct > 0) ? a->scale_pct : 100;
            int qw = (CH_W * sc) / 100;
            int qh = (CH_H * sc) / 100;
            int x0 = (int)a->center_x_px - (qw / 2);
            int y1 = ui->hide_ui ? SCREEN_H : (int)a->bottom_y_px;
            int y0 = y1 - qh;

            int flip   = (a->flags & PS1_ACTOR_FLAG_FLIP) != 0;
            int dimmed = (a->flags & PS1_ACTOR_FLAG_DIMMED) != 0;
            int front  = (a->flags & PS1_ACTOR_FLAG_FRONT) != 0;

            uint8_t u_l = flip ? (CH_W - 1) : 0;
            uint8_t u_r = flip ? 0 : CH_W;
            uint8_t col = dimmed ? 0x5Cu : 0x80u;
            int z = front ? (9 - i) : (13 - i);

            add_ft4(rb, z, x0, y0, qw, qh,
                    1, 0, ch_vx[i], VRAM_CH_Y, 0, ch_cy[i],
                    u_l, 0, u_r, CH_H, col, col, col, 0);
        }
    }

    /* 3. 4-bit Semi-Transparent UI Overlay (160x240 left + 160x240 right) */
    add_ft4(rb, 5, 0, 0, UI_HALF_W, UI_H,
            0, 0, VRAM_UI_L_X, VRAM_UI_Y, 0, CLUT_Y_UI,
            0, 0, UI_HALF_W, UI_H, 0x80, 0x80, 0x80, 1);
    add_ft4(rb, 5, UI_HALF_W, 0, UI_HALF_W, UI_H,
            0, 0, VRAM_UI_R_X, VRAM_UI_Y, 0, CLUT_Y_UI,
            0, 0, UI_HALF_W, UI_H, 0x80, 0x80, 0x80, 1);

    /* 4. Steam QR Card (120x120 1:1 sharp pixels on top of parchment modal) */
    if (ui->mode == SCREEN_STEAM_QR) {
        add_ft4(rb, 2, 184, 44, QR_W, QR_H,
                1, 0, VRAM_QR_X, 0, 0, CLUT_Y_QR,
                0, 128, QR_W, 128 + QR_H, 0x80, 0x80, 0x80, 0);
    }

    DrawSync(0);
    VSync(0);
    PutDispEnv(&rb->disp);
    PutDrawEnv(&rb->draw);
    DrawOTag(&rb->ot[OT_LEN - 1]);
    g_db ^= 1;
}
