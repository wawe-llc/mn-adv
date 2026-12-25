#define MNADV_A2_QR_IMPL
#include <conio.h>
#include <string.h>
#include "apple2_qr.h"
#include "render.h"

static char g_text_buf[A2_TEXT_BUF];
static char g_line_buf[40];
static char g_meta_buf[26];

static void set_text_mode(void) {
    *(volatile unsigned char *)0xC051u = 0; /* TEXT */
    *(volatile unsigned char *)0xC054u = 0; /* PAGE1 */
}

static void set_hgr_mixed(void) {
    *(volatile unsigned char *)0xC050u = 0; /* GRAPHICS */
    *(volatile unsigned char *)0xC057u = 0; /* HIRES */
    *(volatile unsigned char *)0xC053u = 0; /* MIXED (4 text rows at bottom) */
    *(volatile unsigned char *)0xC054u = 0; /* PAGE1 */
}

static void hgr_plot_white(unsigned int x, unsigned char y) {
    unsigned int addr;
    unsigned char col;
    unsigned char bit;
    if (x >= 280u || y >= 160u) return;
    addr = 0x2000u + (((unsigned int)(y & 7u)) << 10) +
           (((unsigned int)((y >> 3) & 7u)) << 7) +
           ((unsigned int)(y >> 6) * 40u);
    col = (unsigned char)(x / 7u);
    bit = (unsigned char)(1u << (x % 7u));
    *(volatile unsigned char *)(addr + col) |= bit;
}

static unsigned char qr_mod(int r, int c) {
    unsigned int bi;
    if (r < 0 || c < 0 || r >= (int)A2_QR_SIZE || c >= (int)A2_QR_SIZE) return 0;
    bi = (unsigned int)r * A2_QR_SIZE + (unsigned int)c;
    return (unsigned char)((g_a2_qr_bits[bi >> 3] >> (7u - (bi & 7u))) & 1u);
}

static void hgr_draw_qr(void) {
    int total = (int)A2_QR_SIZE + 4;
    int scale = 5;
    int ox = (280 - total * scale) / 2;
    int oy = (160 - total * scale) / 2;
    int r, c, dy, dx;

    memset((void *)0x2000u, 0x00, 0x2000u);
    if (ox < 0) ox = 0;
    if (oy < 0) oy = 0;

    for (r = 0; r < total; r++) {
        for (c = 0; c < total; c++) {
            /* Draw white pixels for quiet zone and 0-bits; leave dark modules black */
            if (!qr_mod(r - 2, c - 2)) {
                unsigned int px = (unsigned int)(ox + c * scale);
                unsigned char py = (unsigned char)(oy + r * scale);
                for (dy = 0; dy < scale; dy++) {
                    for (dx = 0; dx < scale; dx++) {
                        hgr_plot_white(px + (unsigned int)dx, (unsigned char)(py + dy));
                    }
                }
            }
        }
    }
}

static void draw_rule(unsigned char y) {
    gotoxy(1, y);
    cputs("+------------------------------------+");
}

static unsigned int wrap_page_text(const char *src, unsigned int page_idx,
                                   unsigned char max_lines, unsigned char start_y,
                                   unsigned char do_draw) {
    unsigned int i = 0, page = 0, len = 0, wlen, k;
    unsigned char line = 0, col = 0, max_col = 34;

    while (src[len] != 0) len++;
    if (len == 0) return 1;

    while (i < len) {
        if (src[i] == '\n') {
            if (do_draw && page == page_idx) {
                g_line_buf[col] = 0;
                gotoxy(3, start_y + line);
                cputs(g_line_buf);
            }
            col = 0; line++;
            if (line >= max_lines) { line = 0; page++; }
            i++; continue;
        }
        if (col == 0 && src[i] == ' ') { i++; continue; }
        wlen = 0;
        while (i + wlen < len && src[i + wlen] != ' ' && src[i + wlen] != '\n') wlen++;
        if (wlen > max_col) wlen = max_col;
        if (col > 0 && (unsigned char)(col + wlen) > max_col) {
            if (do_draw && page == page_idx) {
                g_line_buf[col] = 0;
                gotoxy(3, start_y + line);
                cputs(g_line_buf);
            }
            col = 0; line++;
            if (line >= max_lines) { line = 0; page++; }
        }
        for (k = 0; k < wlen; k++) if (col < max_col) g_line_buf[col++] = src[i + k];
        i += wlen;
        if (i < len && src[i] == ' ') { if (col < max_col) g_line_buf[col++] = ' '; i++; }
    }
    if (col > 0) {
        if (do_draw && page == page_idx) {
            g_line_buf[col] = 0;
            gotoxy(3, start_y + line);
            cputs(g_line_buf);
        }
        return page + 1u;
    }
    return (page == 0) ? 1u : page;
}

void render_init(void) {
    set_text_mode();
    clrscr();
}

void render_draw(A2UiState *ui, const A2Node *node) {
    static const char *t_items[3] = { "New Game", "Continue", "Full Version (QR)" };
    static const char *p_items[5] = { "Resume", "Save", "Load", "Full Version (QR)", "Title" };
    unsigned char i, cnt;

    if (!ui->dirty) return;
    ui->dirty = 0;

    if (ui->mode == SCREEN_QR) {
        clrscr();
        hgr_draw_qr();
        set_hgr_mixed();
        gotoxy(8, 20); cputs("SCAN QR FOR FULL VERSION");
        gotoxy(10, 21); cputs("https://mc2.wawe.jp/");
        gotoxy(11, 23); cputs("Return / Esc: Back");
        return;
    }

    set_text_mode();
    clrscr();

    if (ui->mode == SCREEN_GAMEPLAY && ui->hide_ui) return;

    if (ui->mode == SCREEN_TITLE) {
        draw_rule(2);
        gotoxy(10, 4); cputs("MONGOLIAN WIND (DEMO)");
        gotoxy(10, 6); cputs("Apple IIe (ProDOS/HGR)");
        draw_rule(8);
        for (i = 0; i < 3; i++) {
            gotoxy(9, 11 + i * 2);
            cputs((ui->title_cursor == i) ? "> " : "  ");
            cputs(t_items[i]);
        }
        draw_rule(19);
        gotoxy(5, 21); cputs("Return:OK  Up/Dn or W/S  Q:QR");
    } else if (ui->mode == SCREEN_GAMEPLAY && node) {
        draw_rule(1);
        story_get_scene(node->bg_id, g_meta_buf, 24);
        gotoxy(3, 2); cputs("Scene: "); cputs(g_meta_buf);
        draw_rule(3);

        story_get_speaker(node->sp_id, g_meta_buf, 24);
        if (g_meta_buf[0] != 0) {
            gotoxy(3, 4); cputs("["); cputs(g_meta_buf); cputs("]");
        }

        story_unpack_str(node->tx_id, g_text_buf, A2_TEXT_BUF);
        ui->page_count = wrap_page_text(g_text_buf, ui->page_idx, 10, 6, 0);

        if (node->choice_count > 0 && ui->page_idx + 1u >= ui->page_count) {
            cnt = node->choice_count > 4 ? 4 : node->choice_count;
            for (i = 0; i < cnt; i++) {
                story_get_choice(node->choice_base, i, g_line_buf, 32);
                gotoxy(3, 7 + i * 2);
                cputs((ui->choice_cursor == i) ? "> " : "  ");
                cputs(g_line_buf);
            }
        } else {
            wrap_page_text(g_text_buf, ui->page_idx, 10, 6, 1);
        }

        draw_rule(18);
        gotoxy(2, 20); cputs("Return:Next H:Hide S:Save Esc:Menu");
    } else if (ui->mode == SCREEN_PAUSE) {
        draw_rule(3);
        gotoxy(15, 4); cputs("PAUSE MENU");
        draw_rule(5);
        for (i = 0; i < 5; i++) {
            gotoxy(10, 7 + i * 2);
            cputs((ui->pause_cursor == i) ? "> " : "  ");
            cputs(p_items[i]);
        }
        draw_rule(19);
    }

    if (ui->toast_timer > 0 && ui->toast_msg) {
        gotoxy(30, 2); cputs(ui->toast_msg);
    }
}
