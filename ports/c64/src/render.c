#define MNADV_C64_QR_IMPL
#include <conio.h>
#include <c64.h>
#include "render.h"

#define VIC_SCREEN ((volatile unsigned char *)0x0400u)
#define VIC_COLOR  ((volatile unsigned char *)0xD800u)

/* PETSCII 2x2 quadrant screen codes (bit0=TL, bit1=TR, bit2=BL, bit3=BR) */
static const unsigned char g_quad_code[16] = {
    0x20, 0x7E, 0x7C, 0xE2, 0x7B, 0x61, 0xFF, 0xEC,
    0x6C, 0x7F, 0xE1, 0xFB, 0x62, 0xFC, 0xFE, 0xA0
};

static char g_text_buf[C64_TEXT_BUF_SIZE];
static char g_line_buf[40];
static char g_meta_buf[26];

static unsigned char qr_mod(int r, int c) {
    unsigned int bi;
    if (r < 0 || c < 0 || r >= (int)C64_QR_SIZE || c >= (int)C64_QR_SIZE) return 0;
    bi = (unsigned int)r * C64_QR_SIZE + (unsigned int)c;
    return (unsigned char)((g_c64_qr_bits[bi >> 3] >> (7u - (bi & 7u))) & 1u);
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
    bgcolor(COLOR_BLUE);
    bordercolor(COLOR_LIGHTBLUE);
    textcolor(COLOR_WHITE);
    clrscr();
}

void render_draw(C64UiState *ui, const C64Node *node) {
    static const char *t_items[3] = { "New Game", "Continue (Restart)", "Full Version (QR)" };
    static const char *p_items[4] = { "Resume", "Restart", "Full Version (QR)", "Title" };
    unsigned char i, cnt;

    if (!ui->dirty) return;
    ui->dirty = 0;

    if (ui->mode == SCREEN_QR) {
        /* Black background gives crisp dark-on-white QR modules for mobile scanners */
        bgcolor(COLOR_BLACK);
        bordercolor(COLOR_BLACK);
        textcolor(COLOR_WHITE);
    } else {
        bgcolor(COLOR_BLUE);
        bordercolor(COLOR_LIGHTBLUE);
        textcolor(COLOR_WHITE);
    }
    clrscr();

    if (ui->mode == SCREEN_GAMEPLAY && ui->hide_ui) return;

    if (ui->mode == SCREEN_TITLE) {
        draw_rule(2);
        gotoxy(10, 4); cputs("MONGOLIAN WIND (DEMO)");
        gotoxy(8, 6); cputs("Commodore 64 (Magic Desk)");
        draw_rule(8);
        for (i = 0; i < 3; i++) {
            gotoxy(9, 12 + i * 2);
            cputs((ui->title_cursor == i) ? "> " : "  ");
            cputs(t_items[i]);
        }
        draw_rule(20);
        gotoxy(5, 22); cputs("Return:OK  W/S or Up/Dn  Q:Info");
    } else if (ui->mode == SCREEN_GAMEPLAY && node) {
        draw_rule(1);
        story_get_scene(node->bg_id, g_meta_buf, 24);
        gotoxy(3, 2); cputs("Scene: "); cputs(g_meta_buf);
        draw_rule(3);

        story_get_speaker(node->sp_id, g_meta_buf, 24);
        if (g_meta_buf[0] != 0) {
            gotoxy(3, 5); cputs("["); cputs(g_meta_buf); cputs("]");
        }

        story_unpack_str(node->tx_id, g_text_buf, C64_TEXT_BUF_SIZE);
        ui->page_count = wrap_page_text(g_text_buf, ui->page_idx, 11, 7, 0);

        if (node->choice_count > 0 && ui->page_idx + 1u >= ui->page_count) {
            cnt = node->choice_count > 4 ? 4 : node->choice_count;
            for (i = 0; i < cnt; i++) {
                story_get_choice(node->choice_base, i, g_line_buf, 32);
                gotoxy(3, 8 + i * 2);
                cputs((ui->choice_cursor == i) ? "> " : "  ");
                cputs(g_line_buf);
            }
        } else {
            wrap_page_text(g_text_buf, ui->page_idx, 11, 7, 1);
        }

        draw_rule(20);
        gotoxy(3, 22); cputs("Return:Next  H:Hide  M:Menu");
    } else if (ui->mode == SCREEN_PAUSE) {
        draw_rule(3);
        gotoxy(15, 4); cputs("PAUSE MENU");
        draw_rule(5);
        for (i = 0; i < 4; i++) {
            gotoxy(10, 9 + i * 2);
            cputs((ui->pause_cursor == i) ? "> " : "  ");
            cputs(p_items[i]);
        }
        draw_rule(20);
    } else if (ui->mode == SCREEN_QR) {
        /* Center 2x2 PETSCII QR code (2-module white quiet zone, dark modules) on 40x25 VIC-II screen */
        int total = (int)C64_QR_SIZE + 4;
        int rows = (total + 1) / 2;
        int cols = (total + 1) / 2;
        int ox = (40 - cols) / 2;
        int oy = 2;
        int ry, cx;
        for (ry = 0; ry < rows && oy + ry < 19; ry++) {
            unsigned int row_off = (unsigned int)(oy + ry) * 40u + (unsigned int)ox;
            for (cx = 0; cx < cols; cx++) {
                int r0 = ry * 2 - 2;
                int c0 = cx * 2 - 2;
                unsigned char q = 0;
                /* Set white quadrant bits (0 = quiet/white, 1 = dark module) */
                if (!qr_mod(r0, c0)) q |= 1;
                if (!qr_mod(r0, c0 + 1)) q |= 2;
                if (!qr_mod(r0 + 1, c0)) q |= 4;
                if (!qr_mod(r0 + 1, c0 + 1)) q |= 8;
                VIC_SCREEN[row_off + (unsigned int)cx] = g_quad_code[q];
                VIC_COLOR[row_off + (unsigned int)cx] = COLOR_WHITE;
            }
        }
        gotoxy(8, 19); cputs("SCAN QR FOR FULL VERSION");
        gotoxy(10, 21); cputs("https://mc2.wawe.jp/");
        gotoxy(11, 23); cputs("Return / M to Back");
    }

    if (ui->toast_timer > 0 && ui->toast_msg) {
        gotoxy(30, 2); cputs(ui->toast_msg);
    }
}
