#include "render.h"

static u8 g_cur_bg = 0xFEu;
static char g_text_buf[SNES_TEXT_BUF_SIZE];
static char g_sp_buf[32];
static char g_line_buf[34];

static void clear_text_rows(u16 y0, u16 y1) {
    u16 y;
    for (y = y0; y <= y1; y++) {
        consoleDrawText(0, y, "                                ");
    }
}

static void draw_rule(u16 y) {
    consoleDrawText(0, y, "+------------------------------+");
}

static u16 wrap_page_text(const char *src, u16 page_idx, u8 max_lines, u16 start_y, u8 do_draw) {
    u16 i = 0;
    u16 page = 0;
    u8 line = 0;
    u8 col = 0;
    u8 max_col = 28;
    u16 len;
    u16 wlen;
    u16 k;

    for (len = 0; src[len] != 0; len++) {}
    if (len == 0) return 1;

    while (i < len) {
        if (src[i] == '\n') {
            if (do_draw && page == page_idx) {
                g_line_buf[col] = 0;
                consoleDrawText(2, start_y + line, g_line_buf);
            }
            col = 0;
            line++;
            if (line >= max_lines) { line = 0; page++; }
            i++;
            continue;
        }
        if (col == 0 && src[i] == ' ') { i++; continue; }

        wlen = 0;
        while (i + wlen < len && src[i + wlen] != ' ' && src[i + wlen] != '\n') wlen++;
        if (wlen > max_col) wlen = max_col;

        if (col > 0 && (u8)(col + wlen) > max_col) {
            if (do_draw && page == page_idx) {
                g_line_buf[col] = 0;
                consoleDrawText(2, start_y + line, g_line_buf);
            }
            col = 0;
            line++;
            if (line >= max_lines) { line = 0; page++; }
        }
        for (k = 0; k < wlen; k++) {
            if (col < max_col) g_line_buf[col++] = src[i + k];
        }
        i += wlen;
        if (i < len && src[i] == ' ') {
            if (col < max_col) g_line_buf[col++] = ' ';
            i++;
        }
    }
    if (col > 0) {
        if (do_draw && page == page_idx) {
            g_line_buf[col] = 0;
            consoleDrawText(2, start_y + line, g_line_buf);
        }
        return (u16)(page + 1u);
    }
    return (page == 0) ? 1u : page;
}

void render_init(void) {
    consoleInit();
    consoleInitText(0, 0, &snesfont);
    consoleSetTextCol(RGB5(31, 30, 26), RGB5(2, 4, 8));
    setMode(BG_MODE1, 0);
    bgSetDisable(2);
    bgSetEnable(0);
    bgSetEnable(1);
    g_cur_bg = 0xFEu;
    setScreenOn();
}

void render_load_bg(u8 bg_id) {
    u8 *tiles;
    u8 *map;
    u8 *pal;
    u16 tsz;

    if (bg_id >= SNES_BG_COUNT || bg_id == g_cur_bg) return;
    tiles = snes_bg_tiles(bg_id);
    map = snes_bg_map(bg_id);
    pal = snes_bg_pal(bg_id);
    tsz = snes_bg_tile_bytes(bg_id);

    setBrightness(0);
    bgInitTileSet(1, tiles, pal, 1, tsz, 32, BG_16COLORS, 0x2000);
    bgInitMapSet(1, map, 1024, SC_32x32, 0x1000);
    bgSetScroll(1, 0, 0);
    g_cur_bg = bg_id;
    setScreenOn();
}

void render_draw(SnesUiState *ui, const SnesNode *node) {
    u8 i;
    u8 cnt;
    const char *t_items[4];
    const char *p_items[5];

    if (!ui->dirty) return;
    ui->dirty = 0;

    if (ui->mode == SCREEN_GAMEPLAY && ui->hide_ui) {
        clear_text_rows(0, 27);
        consoleUpdate();
        return;
    }

    clear_text_rows(15, 27);
    if (ui->mode == SCREEN_TITLE) {
        t_items[0] = "New Game";
        t_items[1] = "Continue";
        t_items[2] = "Full Version";
        t_items[3] = "Controls";
        clear_text_rows(0, 14);
        render_load_bg(SNES_TITLE_BG_ID);
        draw_rule(16);
        consoleDrawText(4, 17, "MONGOLIAN WIND (DEMO)");
        for (i = 0; i < 4; i++) {
            consoleDrawText(5, 19 + i, (ui->title_cursor == i) ? "> " : "  ");
            consoleDrawText(7, 19 + i, (char *)t_items[i]);
        }
        consoleDrawText(2, 24, "A:Confirm Up/Dn:Move");
        draw_rule(26);
    } else if (ui->mode == SCREEN_GAMEPLAY && node) {
        clear_text_rows(0, 14);
        render_load_bg(node->bg_id);
        story_unpack_str(node->tx_id, g_text_buf, SNES_TEXT_BUF_SIZE);
        ui->page_count = wrap_page_text(g_text_buf, ui->page_idx, 6, 18, 0);

        draw_rule(16);
        story_get_speaker(node->sp_id, g_sp_buf, 30);
        if (g_sp_buf[0] != 0) {
            u16 slen = 0;
            while (g_sp_buf[slen] != 0) slen++;
            consoleDrawText(2, 16, "[");
            consoleDrawText(3, 16, g_sp_buf);
            consoleDrawText(3 + slen, 16, "]");
        }
        if (node->choice_count > 0 && ui->page_idx + 1u >= ui->page_count) {
            cnt = node->choice_count > 4 ? 4 : node->choice_count;
            for (i = 0; i < cnt; i++) {
                story_get_choice(node->choice_base, i, g_line_buf, 28);
                consoleDrawText(1, 18 + i * 2, (ui->choice_cursor == i) ? ">" : " ");
                consoleDrawText(3, 18 + i * 2, g_line_buf);
            }
        } else {
            wrap_page_text(g_text_buf, ui->page_idx, 6, 18, 1);
        }
        consoleDrawText(1, 25, "A:Next B:Hide X:Save START:Menu");
        draw_rule(26);
    } else if (ui->mode == SCREEN_PAUSE) {
        p_items[0] = "Resume";
        p_items[1] = "Save (SRAM)";
        p_items[2] = "Load (SRAM)";
        p_items[3] = "Full Version";
        p_items[4] = "Title";
        draw_rule(16);
        consoleDrawText(11, 17, "PAUSE MENU");
        for (i = 0; i < 5; i++) {
            consoleDrawText(6, 19 + i, (ui->pause_cursor == i) ? "> " : "  ");
            consoleDrawText(8, 19 + i, (char *)p_items[i]);
        }
        draw_rule(26);
    } else if (ui->mode == SCREEN_INFO) {
        clear_text_rows(0, 14);
        render_load_bg(SNES_QR_BG_ID);
        draw_rule(16);
        consoleDrawText(4, 18, "SCAN QR FOR FULL VERSION");
        consoleDrawText(4, 20, "Free demo (Ch.1-2) complete");
        consoleDrawText(4, 22, "https://mc2.wawe.jp/");
        consoleDrawText(4, 24, "Press A / B to return");
        draw_rule(26);
    }

    if (ui->toast_timer > 0 && ui->toast_msg) {
        consoleDrawText(18, 17, (char *)ui->toast_msg);
    }
    consoleUpdate();
}
