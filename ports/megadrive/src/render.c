#include "render.h"

/*
 * VRAM tile map:
 *   1..224    BG_B active background (40x18 tiles, PAL0)
 *   256..335  BG_A active character bust (8x10 tiles, PAL1)
 *   384..783  BG_A dynamic text/UI canvas (40x10 tiles = 320x80 px, PAL2)
 */
#define VRAM_BG_BASE     1
#define VRAM_CH_BASE     256
#define VRAM_CANVAS_BASE 384

/* PAL2 colors (Genesis 0x0BGR: 3 bits per channel << 1,5,9) */
#define GCOL(r, g, b) ((u16)((((b) & 7) << 9) | (((g) & 7) << 5) | (((r) & 7) << 1)))
#define C_PAPER  0 /* parchment fill */
#define C_INK    1 /* dark ink text */
#define C_BLUE   2 /* indigo border/speaker */
#define C_SEL    3 /* selected highlight fill */

static const u16 g_ui_pal[16] = {
    GCOL(7, 7, 6), /* 0: parchment */
    GCOL(1, 1, 1), /* 1: ink */
    GCOL(1, 2, 4), /* 2: indigo */
    GCOL(5, 6, 7), /* 3: selected highlight */
    GCOL(4, 3, 2), GCOL(7, 7, 7), GCOL(0, 0, 0), GCOL(6, 5, 2),
    GCOL(0, 0, 0), GCOL(0, 0, 0), GCOL(0, 0, 0), GCOL(0, 0, 0),
    GCOL(0, 0, 0), GCOL(0, 0, 0), GCOL(0, 0, 0), GCOL(0, 0, 0),
};

/* 2bpp software canvas: 320x80 px -> 80 bytes/row * 80 rows = 6,400 bytes */
static u8 g_canvas[MD_CANVAS_H][MD_CANVAS_W / 4];
static u32 g_row_tiles[MD_CANVAS_TW * 8]; /* 1,280 bytes upload scratch */

static s16 g_cur_bg = -99;
static s16 g_cur_ch = -99;
static u8  g_cur_flip = 0;

static inline void px_set(s16 x, s16 y, u8 col) {
    if (x < 0 || x >= MD_CANVAS_W || y < 0 || y >= MD_CANVAS_H) return;
    u8 *b = &g_canvas[y][x >> 2];
    u8 sh = (u8)(6 - ((x & 3) << 1));
    *b = (u8)((*b & ~(3u << sh)) | ((col & 3u) << sh));
}

static void canvas_rect(s16 x, s16 y, s16 w, s16 h, u8 col) {
    s16 x1 = x + w;
    s16 y1 = y + h;
    if (x < 0) x = 0;
    if (y < 0) y = 0;
    if (x1 > MD_CANVAS_W) x1 = MD_CANVAS_W;
    if (y1 > MD_CANVAS_H) y1 = MD_CANVAS_H;
    for (s16 yy = y; yy < y1; yy++) {
        for (s16 xx = x; xx < x1; xx++) px_set(xx, yy, col);
    }
}

static void canvas_frame(s16 x, s16 y, s16 w, s16 h, u8 fill, u8 border) {
    canvas_rect(x, y, w, h, fill);
    canvas_rect(x, y, w, 1, border);
    canvas_rect(x, y + h - 1, w, 1, border);
    canvas_rect(x, y, 1, h, border);
    canvas_rect(x + w - 1, y, 1, h, border);
}

static s16 draw_glyph(s16 x, s16 y, u16 gidx, u8 col) {
    if (gidx >= MD_GLYPH_COUNT) return 6;
    const MdGlyph *g = &g_md_glyphs[gidx];
    for (s16 gy = 0; gy < 12; gy++) {
        s16 dy = y + gy;
        if (dy < 0 || dy >= MD_CANVAS_H) continue;
        u8 b0 = g->bits[gy * 2];
        u8 b1 = g->bits[gy * 2 + 1];
        for (s16 gx = 0; gx < 12; gx++) {
            u8 bit = (gx < 8) ? ((b0 >> (7 - gx)) & 1u) : ((b1 >> (15 - gx)) & 1u);
            if (bit) px_set(x + gx, dy, col);
        }
    }
    return (s16)g->adv;
}

static s16 measure_glyphs(const u16 *gs, u16 len) {
    s16 w = 0;
    for (u16 i = 0; i < len; i++) {
        u16 g = gs[i];
        if (g < MD_GLYPH_COUNT) w += g_md_glyphs[g].adv;
    }
    return w;
}

static void draw_glyphs_line(s16 x, s16 y, const u16 *gs, u16 len, u8 col) {
    for (u16 i = 0; i < len; i++) {
        u16 g = gs[i];
        if (g == MD_GLYPH_NL) break;
        x += draw_glyph(x, y, g, col);
    }
}

static u16 layout_str_page(u16 str_id, s16 x, s16 y, s16 max_w, s16 line_h,
                           u8 max_lines, u16 target_page, u8 col, bool do_draw) {
    if (str_id >= MD_STR_COUNT) return 1;
    const MdStr *st = &g_md_strs[str_id];
    const u16 *gs = &g_md_pool[st->off];
    u16 len = st->len;

    s16 cx = x;
    u8 line = 0;
    u16 page = 0;
    for (u16 i = 0; i < len; i++) {
        u16 g = gs[i];
        if (g == MD_GLYPH_NL) {
            cx = x;
            line++;
            if (line >= max_lines) { line = 0; page++; }
            continue;
        }
        s16 adv = (g < MD_GLYPH_COUNT) ? (s16)g_md_glyphs[g].adv : 6;
        if (cx > x && cx + adv > x + max_w) {
            cx = x;
            line++;
            if (line >= max_lines) { line = 0; page++; }
        }
        if (do_draw && page == target_page) {
            draw_glyph(cx, y + (s16)line * line_h, g, col);
        }
        cx += adv;
    }
    if (cx == x && line == 0 && page > 0) return page;
    return page + 1u;
}

static void flush_canvas_to_vram(void) {
    for (u16 ty = 0; ty < MD_CANVAS_TH; ty++) {
        for (u16 tx = 0; tx < MD_CANVAS_TW; tx++) {
            u32 *tile = &g_row_tiles[tx * 8];
            for (u16 r = 0; r < 8; r++) {
                u16 py = ty * 8 + r;
                u8 b0 = g_canvas[py][tx * 2];
                u8 b1 = g_canvas[py][tx * 2 + 1];
                u32 row = 0;
                for (u16 p = 0; p < 8; p++) {
                    u8 src = (p < 4) ? b0 : b1;
                    u8 sh = (u8)(6 - ((p & 3) << 1));
                    u32 px = (src >> sh) & 3u;
                    row |= px << (28 - (p << 2));
                }
                tile[r] = row;
            }
        }
        VDP_loadTileData(g_row_tiles, VRAM_CANVAS_BASE + ty * MD_CANVAS_TW, MD_CANVAS_TW, CPU);
    }
}

static void map_canvas_tiles(void) {
    u16 idx = VRAM_CANVAS_BASE;
    for (u16 ty = 0; ty < MD_CANVAS_TH; ty++) {
        for (u16 tx = 0; tx < MD_CANVAS_TW; tx++) {
            VDP_setTileMapXY(BG_A, TILE_ATTR_FULL(PAL2, 1, FALSE, FALSE, idx++), tx, 18 + ty);
        }
    }
}

static void clear_char_area(void) {
    for (u16 ty = 0; ty < MD_CH_TH; ty++) {
        for (u16 tx = 0; tx < MD_CH_TW; tx++) {
            VDP_setTileMapXY(BG_A, 0, 16 + tx, 8 + ty);
        }
    }
}

static void load_bg_slot(s16 bg_id) {
    if (bg_id < 0 || bg_id >= MD_BG_COUNT || bg_id == g_cur_bg) return;
    const MdBg *bg = &g_md_bgs[bg_id];
    VDP_loadTileData(bg->tiles, VRAM_BG_BASE, bg->tile_count, DMA);
    PAL_setColors(0, bg->pal, 16, CPU);
    for (u16 ty = 0; ty < MD_BG_TH; ty++) {
        for (u16 tx = 0; tx < MD_BG_TW; tx++) {
            u16 tile = bg->map[ty * MD_BG_TW + tx];
            VDP_setTileMapXY(BG_B, TILE_ATTR_FULL(PAL0, 0, FALSE, FALSE, VRAM_BG_BASE + tile), tx, ty);
        }
    }
    g_cur_bg = bg_id;
}

static void load_char_slot(s16 char_id, u8 flip) {
    if (char_id == g_cur_ch && flip == g_cur_flip) return;
    if (char_id < 0 || char_id >= MD_CHAR_COUNT) {
        clear_char_area();
        g_cur_ch = -1;
        return;
    }
    const MdChar *ch = &g_md_chars[char_id];
    VDP_loadTileData(ch->tiles, VRAM_CH_BASE, MD_CH_TW * MD_CH_TH, DMA);
    PAL_setColors(16, ch->pal, 16, CPU);
    for (u16 ty = 0; ty < MD_CH_TH; ty++) {
        for (u16 tx = 0; tx < MD_CH_TW; tx++) {
            u16 sx = flip ? (MD_CH_TW - 1 - tx) : tx;
            u16 idx = VRAM_CH_BASE + ty * MD_CH_TW + sx;
            VDP_setTileMapXY(BG_A, TILE_ATTR_FULL(PAL1, 0, FALSE, flip != 0, idx), 16 + tx, 8 + ty);
        }
    }
    g_cur_ch = char_id;
    g_cur_flip = flip;
}

const MdStoryNode *md_get_node(u8 locale, u16 node_id) {
    if (locale == MD_LOCALE_ZH) {
        if (node_id >= MD_ZH_NODE_COUNT) return NULL;
        return &g_md_zh_nodes[node_id];
    }
    if (node_id >= MD_JA_NODE_COUNT) return NULL;
    return &g_md_ja_nodes[node_id];
}

u16 md_node_count(u8 locale) {
    return (locale == MD_LOCALE_ZH) ? MD_ZH_NODE_COUNT : MD_JA_NODE_COUNT;
}

void render_init(void) {
    VDP_setScreenWidth320();
    VDP_setPlaneSize(64, 32, TRUE);
    VDP_clearPlane(BG_A, TRUE);
    VDP_clearPlane(BG_B, TRUE);
    PAL_setColors(32, g_ui_pal, 16, CPU);
    map_canvas_tiles();
    g_cur_bg = -99;
    g_cur_ch = -99;
}

void render_load_title(void) {
    load_bg_slot(MD_TITLE_BG_ID);
    clear_char_area();
    g_cur_ch = -1;
}

void render_sync_scene(const MdUiState *ui) {
    const MdStoryNode *n = md_get_node(ui->locale, ui->node_id);
    if (!n) return;
    load_bg_slot(n->bg_id);
    load_char_slot(n->char_id, n->char_flip);
}

u16 render_count_pages(u8 locale, u16 node_id) {
    const MdStoryNode *n = md_get_node(locale, node_id);
    if (!n) return 1;
    return layout_str_page(n->tx_id, 8, 22, 304, 14, 3, 0, C_INK, FALSE);
}

static void draw_qr_matrix(s16 x0, s16 y0) {
    u8 sz = MD_QR_SIZE;
    u8 sc = (sz <= 25) ? 2 : 2;
    s16 box = sz * sc + 8;
    canvas_frame(x0, y0, box, box, C_PAPER, C_BLUE);
    for (u8 r = 0; r < sz; r++) {
        for (u8 c = 0; c < sz; c++) {
            u16 bit_i = (u16)r * sz + c;
            if ((g_md_qr_bits[bit_i >> 3] >> (7 - (bit_i & 7))) & 1u) {
                canvas_rect(x0 + 4 + c * sc, y0 + 4 + r * sc, sc, sc, C_INK);
            }
        }
    }
}

static void draw_ui_str(u16 idx, s16 x, s16 y, u8 col) {
    if (idx >= MD_UI_COUNT) return;
    const MdStr *st = &g_md_ui_strs[idx];
    draw_glyphs_line(x, y, &g_md_pool[st->off], st->len, col);
}

static s16 ui_str_w(u16 idx) {
    if (idx >= MD_UI_COUNT) return 0;
    const MdStr *st = &g_md_ui_strs[idx];
    return measure_glyphs(&g_md_pool[st->off], st->len);
}

void render_draw(MdUiState *ui) {
    if (!ui->dirty) return;
    ui->dirty = 0;

    if (ui->mode == SCREEN_GAMEPLAY && ui->hide_ui) {
        for (u16 ty = 0; ty < MD_CANVAS_TH; ty++) {
            for (u16 tx = 0; tx < MD_CANVAS_TW; tx++) {
                VDP_setTileMapXY(BG_A, 0, tx, 18 + ty);
            }
        }
        return;
    }
    map_canvas_tiles();
    canvas_frame(0, 0, MD_CANVAS_W, MD_CANVAS_H, C_PAPER, C_BLUE);
    canvas_frame(2, 2, MD_CANVAS_W - 4, MD_CANVAS_H - 4, C_PAPER, C_BLUE);

    u16 loc_off = (ui->locale == MD_LOCALE_ZH) ? MD_UI_ZH_OFFSET : MD_UI_JA_OFFSET;

    if (ui->mode == SCREEN_TITLE) {
        /* 2x2 grid of 4 options inside 320x80 */
        for (u8 i = 0; i < 4; i++) {
            s16 bx = (i & 1) ? 164 : 8;
            s16 by = (i & 2) ? 44 : 10;
            bool sel = (ui->title_cursor == i);
            canvas_frame(bx, by, 148, 28, sel ? C_SEL : C_PAPER, sel ? C_BLUE : C_INK);
            u16 sid = loc_off + i;
            s16 w = ui_str_w(sid);
            draw_ui_str(sid, bx + (148 - w) / 2, by + 8, sel ? C_BLUE : C_INK);
        }
    } else if (ui->mode == SCREEN_GAMEPLAY) {
        const MdStoryNode *n = md_get_node(ui->locale, ui->node_id);
        if (n) {
            if (n->choice_count > 0 && ui->text_page + 1u >= ui->text_pages_total) {
                u8 cnt = (n->choice_count > MD_MAX_CHOICES) ? MD_MAX_CHOICES : n->choice_count;
                for (u8 i = 0; i < cnt; i++) {
                    s16 by = 6 + i * 17;
                    bool sel = (ui->choice_cursor == i);
                    canvas_frame(8, by, 304, 16, sel ? C_SEL : C_PAPER, sel ? C_BLUE : C_INK);
                    layout_str_page(n->ch_id[i], 14, by + 2, 292, 13, 1, 0, sel ? C_BLUE : C_INK, TRUE);
                }
            } else {
                if (n->sp_id != 0xFFFFu) {
                    canvas_rect(6, 5, 118, 14, C_BLUE);
                    layout_str_page(n->sp_id, 10, 6, 112, 13, 1, 0, C_PAPER, TRUE);
                }
                ui->text_pages_total = layout_str_page(
                    n->tx_id, 8, 22, 304, 14, 3, ui->text_page, C_INK, TRUE);
                draw_ui_str(loc_off + MD_UI_HINT, 8, 65, C_BLUE);
            }
        }
    } else if (ui->mode == SCREEN_PAUSE) {
        /* 2x3 grid of 6 options */
        for (u8 i = 0; i < 6; i++) {
            s16 bx = (i & 1) ? 164 : 8;
            s16 by = 8 + (i >> 1) * 22;
            bool sel = (ui->pause_cursor == i);
            canvas_frame(bx, by, 148, 19, sel ? C_SEL : C_PAPER, sel ? C_BLUE : C_INK);
            u16 sid = loc_off + MD_UI_PAUSE_0 + i;
            s16 w = ui_str_w(sid);
            draw_ui_str(sid, bx + (148 - w) / 2, by + 4, sel ? C_BLUE : C_INK);
        }
    } else if (ui->mode == SCREEN_QR) {
        draw_ui_str(loc_off + MD_UI_QR_TITLE, 10, 8, C_BLUE);
        draw_ui_str(loc_off + MD_UI_QR_DESC, 10, 26, C_INK);
        draw_ui_str(MD_UI_URL, 10, 50, C_BLUE);
        draw_qr_matrix(242, 6);
    }

    if (ui->toast_timer > 0 && ui->toast_glyphs && ui->toast_len > 0) {
        s16 w = measure_glyphs(ui->toast_glyphs, ui->toast_len) + 12;
        s16 tx = MD_CANVAS_W - w - 6;
        canvas_frame(tx, 4, w, 16, C_SEL, C_BLUE);
        draw_glyphs_line(tx + 6, 6, ui->toast_glyphs, ui->toast_len, C_INK);
    }

    flush_canvas_to_vram();
}
