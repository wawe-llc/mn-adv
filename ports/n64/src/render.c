#include "render.h"
#include <libdragon.h>
#include <malloc.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define SCREEN_W 320
#define SCREEN_H 240
#define UI_BUF_BYTES (SCREEN_W * SCREEN_H * 2)

#define GLYPH_CELL 14
#define GLYPH_PACKED_BYTES 98

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t version;
    uint32_t glyph_count;
    uint32_t line_height;
} N64FontHeader;

typedef struct __attribute__((packed)) {
    uint32_t codepoint;
    uint8_t advance;
    int8_t bearing_x;
    int8_t bearing_y;
    uint8_t pad;
    uint8_t bitmap[GLYPH_PACKED_BYTES];
} N64Glyph;

#define RGB5551(r5, g5, b5, a1) \
    ((uint16_t)((((r5) & 0x1F) << 11) | (((g5) & 0x1F) << 6) | (((b5) & 0x1F) << 1) | ((a1) & 1)))

#define C_TRANSP   0x0000u
#define C_WHITE    RGB5551(31, 31, 31, 1)
#define C_BLACK    RGB5551(0, 0, 0, 1)
#define C_PAPER    RGB5551(31, 30, 28, 1)
#define C_BTN_SEL  RGB5551(31, 28, 20, 1)
#define C_BLUE     RGB5551(5, 9, 15, 1)
#define C_INK      RGB5551(3, 5, 9, 1)
#define C_MUTED    RGB5551(12, 14, 16, 1)
#define C_TOAST_BG RGB5551(3, 5, 10, 1)
#define C_GOLD     RGB5551(31, 24, 8, 1)

static sprite_t *g_bg_sprite = NULL;
static sprite_t *g_logo_sprite = NULL;
static sprite_t *g_qr_sprite = NULL;
static sprite_t *g_actor_sprites[MNADV_MAX_ACTORS] = { NULL, NULL, NULL };

static int g_loaded_bg_id = -99;
static int g_loaded_char_ids[MNADV_MAX_ACTORS] = { -99, -99, -99 };
static int g_active_actor_count = 0;
static N64Actor g_active_actors[MNADV_MAX_ACTORS];

static uint16_t *g_ui_buf = NULL;
static surface_t g_ui_surf;

static N64FontHeader g_font_hdr;
static N64Glyph *g_glyphs = NULL;
static uint16_t g_space_glyph_idx = 0;

static const N64Glyph *find_glyph_by_cp(uint32_t cp, uint16_t *out_idx) {
    if (!g_glyphs || g_font_hdr.glyph_count == 0) return NULL;
    uint32_t lo = 0, hi = g_font_hdr.glyph_count;
    while (lo < hi) {
        uint32_t mid = lo + ((hi - lo) >> 1);
        uint32_t m_cp = g_glyphs[mid].codepoint;
        if (m_cp == cp) {
            if (out_idx) *out_idx = (uint16_t)mid;
            return &g_glyphs[mid];
        }
        if (m_cp < cp) lo = mid + 1;
        else hi = mid;
    }
    return NULL;
}

static int load_font_bin(const char *path) {
    FILE *f = fopen(path, "rb");
    if (!f) return -1;
    if (fread(&g_font_hdr, sizeof(g_font_hdr), 1, f) != 1 ||
        memcmp(g_font_hdr.magic, "MC2F", 4) != 0) {
        fclose(f);
        return -1;
    }
    g_glyphs = (N64Glyph *)malloc((size_t)g_font_hdr.glyph_count * sizeof(N64Glyph));
    if (!g_glyphs) {
        fclose(f);
        return -1;
    }
    if (fread(g_glyphs, sizeof(N64Glyph), g_font_hdr.glyph_count, f) != g_font_hdr.glyph_count) {
        free(g_glyphs);
        g_glyphs = NULL;
        fclose(f);
        return -1;
    }
    fclose(f);
    find_glyph_by_cp(' ', &g_space_glyph_idx);
    return 0;
}

static inline uint16_t blend_4bit(uint16_t dst, uint16_t fg, uint32_t a4) {
    if (a4 == 0) return dst;
    if (a4 >= 15) return fg | 1u;
    if ((dst & 1u) == 0) return (a4 >= 8) ? (fg | 1u) : dst;
    uint32_t dr = (dst >> 11) & 0x1Fu;
    uint32_t dg = (dst >> 6)  & 0x1Fu;
    uint32_t db = (dst >> 1)  & 0x1Fu;
    uint32_t fr = (fg >> 11)  & 0x1Fu;
    uint32_t fg_c = (fg >> 6) & 0x1Fu;
    uint32_t fb = (fg >> 1)   & 0x1Fu;
    uint32_t inv = 15u - a4;
    uint32_t r = (fr * a4 + dr * inv + 7u) / 15u;
    uint32_t g = (fg_c * a4 + dg * inv + 7u) / 15u;
    uint32_t b = (fb * a4 + db * inv + 7u) / 15u;
    return (uint16_t)((r << 11) | (g << 6) | (b << 1) | 1u);
}

static void ui_fill_rect(int x, int y, int w, int h, uint16_t color) {
    if (x < 0) { w += x; x = 0; }
    if (y < 0) { h += y; y = 0; }
    if (x + w > SCREEN_W) w = SCREEN_W - x;
    if (y + h > SCREEN_H) h = SCREEN_H - y;
    if (w <= 0 || h <= 0) return;
    for (int py = y; py < y + h; py++) {
        uint16_t *row = g_ui_buf + py * SCREEN_W + x;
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
    ui_stroke_rect(x + 3, y + 3, w - 6, h - 6, 1, border);
}

static void ui_draw_glyph(int pen_x, int top_y, const N64Glyph *g, uint16_t color) {
    if (!g) return;
    int gx0 = pen_x + g->bearing_x;
    int gy0 = top_y;
    for (int cy = 0; cy < GLYPH_CELL; cy++) {
        int dy = gy0 + cy;
        if (dy < 0 || dy >= SCREEN_H) continue;
        uint16_t *row = g_ui_buf + dy * SCREEN_W;
        const uint8_t *src = g->bitmap + cy * (GLYPH_CELL / 2);
        for (int cx = 0; cx < GLYPH_CELL; cx += 2) {
            uint8_t byte = src[cx >> 1];
            if (!byte) continue;
            uint32_t a0 = (byte >> 4) & 0xFu;
            uint32_t a1 = byte & 0xFu;
            int dx0 = gx0 + cx;
            if (a0 && dx0 >= 0 && dx0 < SCREEN_W) row[dx0] = blend_4bit(row[dx0], color, a0);
            int dx1 = dx0 + 1;
            if (a1 && dx1 >= 0 && dx1 < SCREEN_W) row[dx1] = blend_4bit(row[dx1], color, a1);
        }
    }
}

static const N64Glyph *glyph_at(uint16_t idx) {
    if (!g_glyphs || idx >= g_font_hdr.glyph_count) return NULL;
    return &g_glyphs[idx];
}

static int measure_glyph_str(const uint16_t *gids, uint16_t len) {
    int w = 0;
    for (uint16_t i = 0; i < len; i++) {
        const N64Glyph *g = glyph_at(gids[i]);
        if (g && g->codepoint == '\n') break;
        w += g ? g->advance : 7;
    }
    return w;
}

/* Shared wrap/paginate engine: returns index in [start, len] where next page begins. */
static uint16_t run_wrapped_page(int x, int y, int max_w, int line_h,
                                 const uint16_t *gids, uint16_t start, uint16_t len,
                                 uint16_t color, int max_lines, bool draw) {
    int cx = x;
    int cy = y;
    int line = 0;
    for (uint16_t i = start; i < len; i++) {
        const N64Glyph *g = glyph_at(gids[i]);
        uint32_t cp = g ? g->codepoint : '?';
        if (cp == '\r') continue;
        if (cp == '\n') {
            cx = x;
            cy += line_h;
            line++;
            if (line >= max_lines) return (uint16_t)(i + 1);
            continue;
        }
        int adv = g ? g->advance : 7;
        if (cx > x && cx + adv > x + max_w) {
            cx = x;
            cy += line_h;
            line++;
            if (line >= max_lines) {
                if (cp == ' ') return (uint16_t)(i + 1);
                return i;
            }
            if (cp == ' ') continue;
        }
        if (draw) ui_draw_glyph(cx, cy, g, color);
        cx += adv;
    }
    return len;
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
        const N64Glyph *g = find_glyph_by_cp(cp, NULL);
        w += g ? g->advance : 7;
    }
    return w;
}

static void ui_draw_utf8(int x, int y, const char *str, uint16_t color) {
    int cx = x;
    const char *p = str;
    uint32_t cp;
    while ((cp = next_utf8(&p)) != 0) {
        const N64Glyph *g = find_glyph_by_cp(cp, NULL);
        ui_draw_glyph(cx, y, g, color);
        cx += g ? g->advance : 7;
    }
}

static void ui_draw_utf8_centered(int box_x, int box_w, int y, const char *str, uint16_t color) {
    int w = measure_utf8(str);
    ui_draw_utf8(box_x + (box_w - w) / 2, y, str, color);
}

static void ui_draw_utf8_wrapped(int x, int y, int max_w, int line_h, const char *str, uint16_t color) {
    int cx = x;
    int cy = y;
    const char *p = str;
    uint32_t cp;
    while ((cp = next_utf8(&p)) != 0) {
        if (cp == '\r') continue;
        if (cp == '\n') {
            cx = x;
            cy += line_h;
            continue;
        }
        const N64Glyph *g = find_glyph_by_cp(cp, NULL);
        int adv = g ? g->advance : 7;
        if (cx > x && cx + adv > x + max_w) {
            cx = x;
            cy += line_h;
            if (cp == ' ') continue;
        }
        ui_draw_glyph(cx, cy, g, color);
        cx += adv;
    }
}

static void free_actor_sprites(void) {
    for (int i = 0; i < MNADV_MAX_ACTORS; i++) {
        if (g_actor_sprites[i]) {
            sprite_free(g_actor_sprites[i]);
            g_actor_sprites[i] = NULL;
        }
        g_loaded_char_ids[i] = -99;
    }
    g_active_actor_count = 0;
}

int render_init(void) {
    g_ui_buf = (uint16_t *)memalign(16, UI_BUF_BYTES);
    if (!g_ui_buf) return -1;
    memset(g_ui_buf, 0, UI_BUF_BYTES);
    data_cache_hit_writeback(g_ui_buf, UI_BUF_BYTES);
    g_ui_surf = surface_make(g_ui_buf, FMT_RGBA16, SCREEN_W, SCREEN_H, SCREEN_W * 2);

    if (load_font_bin("rom:/font.bin") != 0) return -1;
    g_qr_sprite = sprite_load("rom:/steamqr.sprite");
    return 0;
}

void render_shutdown(void) {
    rspq_wait();
    free_actor_sprites();
    if (g_bg_sprite) { sprite_free(g_bg_sprite); g_bg_sprite = NULL; }
    if (g_logo_sprite) { sprite_free(g_logo_sprite); g_logo_sprite = NULL; }
    if (g_qr_sprite) { sprite_free(g_qr_sprite); g_qr_sprite = NULL; }
    if (g_glyphs) { free(g_glyphs); g_glyphs = NULL; }
    if (g_ui_buf) { free(g_ui_buf); g_ui_buf = NULL; }
}

void render_load_title(void) {
    rspq_wait();
    free_actor_sprites();
    if (g_bg_sprite) {
        sprite_free(g_bg_sprite);
        g_bg_sprite = NULL;
    }
    g_loaded_bg_id = -2;
    g_bg_sprite = sprite_load("rom:/titlebg.sprite");
    if (!g_logo_sprite) {
        g_logo_sprite = sprite_load("rom:/titlelg.sprite");
    }
}

void render_update_pagination(const N64Story *story, N64UiState *ui) {
    const N64StoryNode *n = story_node(story, ui->node_id);
    ui->page_count = 1;
    ui->page_starts[0] = 0;
    if (!n || n->text_len == 0) {
        ui->page_index = 0;
        return;
    }
    const uint16_t *txt = story_str(story, n->text_off);
    if (!txt) {
        ui->page_index = 0;
        return;
    }
    uint16_t pos = 0;
    int pages = 0;
    while (pos < n->text_len && pages < MNADV_MAX_PAGES) {
        ui->page_starts[pages++] = pos;
        uint16_t next_pos = run_wrapped_page(16, 170, 288, 13, txt, pos, n->text_len, C_INK, 4, false);
        if (next_pos <= pos) break;
        pos = next_pos;
    }
    if (pages == 0) pages = 1;
    ui->page_count = pages;
    if (ui->page_index >= pages) ui->page_index = 0;
}

void render_sync_scene(const N64Story *story, N64UiState *ui) {
    const N64StoryNode *n = story_node(story, ui->node_id);
    if (!n) return;

    rspq_wait();
    if (g_logo_sprite) {
        sprite_free(g_logo_sprite);
        g_logo_sprite = NULL;
    }

    if (n->bg_id >= 0 && n->bg_id != g_loaded_bg_id) {
        if (g_bg_sprite) {
            sprite_free(g_bg_sprite);
            g_bg_sprite = NULL;
        }
        char path[48];
        snprintf(path, sizeof(path), "rom:/bg/bg%03d.sprite", n->bg_id);
        g_bg_sprite = sprite_load(path);
        g_loaded_bg_id = n->bg_id;
    }

    int count = n->actor_count;
    if (count > MNADV_MAX_ACTORS) count = MNADV_MAX_ACTORS;
    g_active_actor_count = count;

    for (int i = 0; i < count; i++) {
        g_active_actors[i] = n->actors[i];
        int cid = n->actors[i].char_id;
        if (cid >= 0 && cid != g_loaded_char_ids[i]) {
            if (g_actor_sprites[i]) {
                sprite_free(g_actor_sprites[i]);
                g_actor_sprites[i] = NULL;
            }
            char path[48];
            snprintf(path, sizeof(path), "rom:/ch/ch%03d.sprite", cid);
            g_actor_sprites[i] = sprite_load(path);
            g_loaded_char_ids[i] = cid;
        } else if (cid < 0 && g_actor_sprites[i]) {
            sprite_free(g_actor_sprites[i]);
            g_actor_sprites[i] = NULL;
            g_loaded_char_ids[i] = -99;
        }
    }
    for (int i = count; i < MNADV_MAX_ACTORS; i++) {
        if (g_actor_sprites[i]) {
            sprite_free(g_actor_sprites[i]);
            g_actor_sprites[i] = NULL;
        }
        g_loaded_char_ids[i] = -99;
    }

    ui->page_index = 0;
    render_update_pagination(story, ui);
}

void render_rebuild_ui(const N64Story *story, const N64UiState *ui) {
    memset(g_ui_buf, 0, UI_BUF_BYTES);
    int zh = (ui->locale == MNADV_LOCALE_ZH);

    if (ui->mode == SCREEN_TITLE) {
        const char *sub = zh ? "蒙古志Ⅱ：崇正学堂篇" : "モンゴルの風 ― 崇正学堂編 ―";
        const char *items_ja[4] = { "はじめから", "つづきから", "言語：日本語", "Steam 製品版 (QR)" };
        const char *items_zh[4] = { "开始游戏", "继续游戏", "语言：简体中文", "Steam 完整版 (QR)" };

        ui_draw_panel(44, 108, 232, 22, C_PAPER, C_BLUE);
        ui_draw_utf8_centered(44, 232, 113, sub, C_INK);

        for (int i = 0; i < 4; i++) {
            int y = 135 + i * 21;
            int sel = (ui->title_cursor == i);
            uint16_t fill = sel ? C_BTN_SEL : C_PAPER;
            uint16_t fg = C_INK;
            if (i == 1 && !ui->has_save) fg = C_MUTED;
            ui_fill_rect(64, y, 192, 18, fill);
            ui_stroke_rect(64, y, 192, 18, sel ? 2 : 1, sel ? C_GOLD : C_BLUE);
            const char *lbl = zh ? items_zh[i] : items_ja[i];
            ui_draw_utf8_centered(64, 192, y + 3, lbl, fg);
        }

        ui_fill_rect(12, 221, 296, 15, C_TOAST_BG);
        ui_draw_utf8_centered(12, 296, 222, "N64 Free Edition (Ch.1-2)", C_WHITE);
    } else if (ui->mode == SCREEN_GAMEPLAY) {
        const N64StoryNode *n = story_node(story, ui->node_id);
        if (n && !ui->hide_ui) {
            if (n->choice_count > 0) {
                int cnt = n->choice_count > MNADV_MAX_CHOICES ? MNADV_MAX_CHOICES : n->choice_count;
                int top_y = 142 - cnt * 24;
                for (int i = 0; i < cnt; i++) {
                    int y = top_y + i * 24;
                    int sel = (ui->choice_cursor == i);
                    ui_fill_rect(24, y, 272, 20, sel ? C_BTN_SEL : C_PAPER);
                    ui_stroke_rect(24, y, 272, 20, sel ? 2 : 1, sel ? C_GOLD : C_BLUE);
                    const uint16_t *ch_gids = story_str(story, n->choice_off[i]);
                    if (ch_gids && n->choice_len[i] > 0) {
                        int cw = measure_glyph_str(ch_gids, n->choice_len[i]);
                        int tx = 24 + (272 - cw) / 2;
                        if (tx < 30) tx = 30;
                        run_wrapped_page(tx, y + 3, 260, 13, ch_gids, 0, n->choice_len[i], C_INK, 1, true);
                    }
                }
            }

            if (n->speaker_len > 0) {
                const uint16_t *spk_gids = story_str(story, n->speaker_off);
                int sw = spk_gids ? measure_glyph_str(spk_gids, n->speaker_len) : 0;
                int tab_w = sw + 20;
                if (tab_w < 68) tab_w = 68;
                if (tab_w > 220) tab_w = 220;
                ui_fill_rect(12, 148, tab_w, 18, C_BLUE);
                ui_stroke_rect(12, 148, tab_w, 18, 1, C_GOLD);
                if (spk_gids) {
                    run_wrapped_page(22, 150, tab_w - 16, 13, spk_gids, 0, n->speaker_len, C_WHITE, 1, true);
                }
            }

            ui_draw_panel(8, 166, 304, 68, C_PAPER, C_BLUE);
            if (n->text_len > 0) {
                const uint16_t *txt_gids = story_str(story, n->text_off);
                if (txt_gids) {
                    uint16_t start = ui->page_starts[ui->page_index];
                    run_wrapped_page(16, 170, 288, 13, txt_gids, start, n->text_len, C_INK, 4, true);
                }
            }

            const char *hint = zh ? "A:确定 B:隐藏 Z:存档 R:语言 START:菜单" : "A:決定 B:非表示 Z:セーブ R:言語 START:設定";
            ui_draw_utf8(14, 218, hint, C_MUTED);

            char pg[32];
            if (ui->page_count > 1) {
                snprintf(pg, sizeof(pg), "%d/%d", ui->page_index + 1, ui->page_count);
                ui_draw_utf8(274, 218, pg, C_BLUE);
            }
            ui_draw_utf8(298, 218, "▼", C_BLUE);
        }
    } else if (ui->mode == SCREEN_PAUSE) {
        ui_draw_panel(40, 32, 240, 176, C_PAPER, C_BLUE);
        ui_fill_rect(42, 34, 236, 22, C_BLUE);
        ui_draw_utf8_centered(40, 240, 38, "PAUSE MENU", C_WHITE);

        const char *opts_ja[6] = {
            "ゲームに戻る",
            "SRAM にセーブ",
            "SRAM からロード",
            "言語切替：日本語 / 简体中文",
            "Steam 製品版 (QR)",
            "タイトルへ戻る",
        };
        const char *opts_zh[6] = {
            "继续游戏（返回剧情）",
            "存档到 SRAM",
            "从 SRAM 读取存档",
            "切换语言：日本語 / 简体中文",
            "Steam 完整版 (QR)",
            "返回标题界面",
        };
        for (int i = 0; i < 6; i++) {
            int y = 62 + i * 22;
            int sel = (ui->pause_cursor == i);
            ui_fill_rect(54, y, 212, 18, sel ? C_BTN_SEL : C_WHITE);
            ui_stroke_rect(54, y, 212, 18, sel ? 2 : 1, sel ? C_GOLD : C_BLUE);
            const char *lbl = zh ? opts_zh[i] : opts_ja[i];
            uint16_t fg = (i == 2 && !ui->has_save) ? C_MUTED : C_INK;
            ui_draw_utf8_centered(54, 212, y + 3, lbl, fg);
        }
    } else if (ui->mode == SCREEN_STEAM_QR) {
        /* Left info card */
        ui_draw_panel(8, 14, 172, 152, C_PAPER, C_BLUE);
        ui_fill_rect(10, 16, 168, 20, C_BLUE);
        ui_draw_utf8_centered(8, 172, 19, zh ? "Steam 完整版购买指引" : "Steam 製品版のご案内", C_WHITE);

        const char *body_ja =
            "無料体験版（第1・2章）は\n"
            "ここまでです。\n"
            "第3章以降の物語・高画質\n"
            "CG・全6言語・実績は\n"
            "Steam 製品版でお楽しみ\n"
            "いただけます。\n"
            "右の QR コードをスマホで\n"
            "読み取りストアページへ。";
        const char *body_zh =
            "免费体验版（第1–2章）\n"
            "至此结束。\n"
            "第3章起的完整剧情、高清\n"
            "CG、6国语言与 Steam 成就\n"
            "可在 Steam 完整版体验。\n"
            "请使用手机扫描右侧二维码\n"
            "前往 Steam 商店主页。";
        ui_draw_utf8_wrapped(15, 42, 158, 14, zh ? body_zh : body_ja, C_INK);

        /* Bottom bar with exact single-line Steam URL underneath QR */
        ui_draw_panel(8, 172, 304, 56, C_PAPER, C_BLUE);
        ui_draw_utf8_centered(8, 304, 179, "https://mc2.wawe.jp/", C_BLUE);
        ui_draw_utf8_centered(8, 304, 200, zh ? "A/B/START:返回  R:切换语言" : "A/B/START:戻る  R:言語切替", C_MUTED);
    }

    if (ui->toast_msg && ui->toast_timer > 0) {
        int tw = measure_utf8(ui->toast_msg) + 20;
        if (tw < 120) tw = 120;
        if (tw > 280) tw = 280;
        int tx = (SCREEN_W - tw) / 2;
        ui_fill_rect(tx, 10, tw, 20, C_TOAST_BG);
        ui_stroke_rect(tx, 10, tw, 20, 1, C_GOLD);
        ui_draw_utf8_centered(tx, tw, 13, ui->toast_msg, C_WHITE);
    }

    data_cache_hit_writeback(g_ui_buf, UI_BUF_BYTES);
}

static void draw_actors_pass(bool front_pass) {
    for (int i = 0; i < g_active_actor_count; i++) {
        const N64Actor *a = &g_active_actors[i];
        bool is_front = (a->flags & N64_ACTOR_FLAG_FRONT) != 0;
        if (is_front != front_pass) continue;
        sprite_t *sp = g_actor_sprites[i];
        if (!sp) continue;

        float sc = (a->scale_pct && a->scale_pct != 100) ? ((float)a->scale_pct / 100.0f) : 1.0f;
        rdpq_set_prim_color((a->flags & N64_ACTOR_FLAG_DIMMED)
            ? RGBA32(190, 190, 190, 255)
            : RGBA32(255, 255, 255, 255));
        rdpq_sprite_blit(sp, a->center_x_px, a->bottom_y_px, &(rdpq_blitparms_t){
            .cx = sp->width / 2,
            .cy = sp->height,
            .scale_x = sc,
            .scale_y = sc,
            .flip_x = (a->flags & N64_ACTOR_FLAG_FLIP) != 0,
        });
    }
}

void render_frame(const N64UiState *ui) {
    surface_t *disp = display_get();
    rdpq_attach(disp, NULL);

    if (g_bg_sprite) {
        rdpq_set_mode_copy(false);
        rdpq_sprite_blit(g_bg_sprite, 0, 0, NULL);
    } else {
        rdpq_set_mode_fill(RGBA32(14, 14, 18, 255));
        rdpq_fill_rectangle(0, 0, SCREEN_W, SCREEN_H);
    }

    if ((ui->mode == SCREEN_GAMEPLAY || ui->mode == SCREEN_PAUSE) && g_active_actor_count > 0) {
        rdpq_set_mode_standard();
        rdpq_mode_filter(FILTER_BILINEAR);
        rdpq_mode_combiner(RDPQ_COMBINER_TEX_FLAT);
        rdpq_mode_alphacompare(1);
        draw_actors_pass(false);
        draw_actors_pass(true);
    }

    if (ui->mode == SCREEN_PAUSE || ui->mode == SCREEN_STEAM_QR) {
        rdpq_set_mode_standard();
        rdpq_mode_combiner(RDPQ_COMBINER_FLAT);
        rdpq_mode_blender(RDPQ_BLENDER_MULTIPLY);
        rdpq_set_prim_color(RGBA32(0, 0, 0, 140));
        rdpq_fill_rectangle(0, 0, SCREEN_W, SCREEN_H);
    }

    if (!(ui->mode == SCREEN_GAMEPLAY && ui->hide_ui)) {
        rdpq_set_mode_standard();
        rdpq_mode_filter(FILTER_POINT);
        rdpq_mode_combiner(RDPQ_COMBINER_TEX);
        rdpq_mode_alphacompare(1);
        rdpq_tex_blit(&g_ui_surf, 0, 0, NULL);
    }

    if (ui->mode == SCREEN_TITLE && g_logo_sprite) {
        rdpq_set_mode_standard();
        rdpq_mode_filter(FILTER_BILINEAR);
        rdpq_mode_combiner(RDPQ_COMBINER_TEX);
        rdpq_mode_alphacompare(1);
        rdpq_sprite_blit(g_logo_sprite, SCREEN_W / 2, 10, &(rdpq_blitparms_t){
            .cx = g_logo_sprite->width / 2,
            .cy = 0,
        });
    }

    if (ui->mode == SCREEN_STEAM_QR && g_qr_sprite) {
        rdpq_set_mode_standard();
        rdpq_mode_filter(FILTER_POINT);
        rdpq_mode_combiner(RDPQ_COMBINER_TEX);
        rdpq_sprite_blit(g_qr_sprite, 186, 26, NULL);
    }

    rdpq_detach_show();
}
