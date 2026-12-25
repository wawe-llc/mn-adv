#define MNADV_NES_QR_IMPL
#include <conio.h>
#include "render.h"

static char g_text_buf[NES_TEXT_BUF_SIZE];
static char g_line_buf[32];
static char g_meta_buf[26];

static void draw_rule(unsigned char y) {
    gotoxy(1, y);
    cputs("+----------------------------+");
}

static unsigned int wrap_page_text(const char *src, unsigned int page_idx,
                                   unsigned char max_lines, unsigned char start_y,
                                   unsigned char do_draw) {
    unsigned int i = 0;
    unsigned int page = 0;
    unsigned char line = 0;
    unsigned char col = 0;
    unsigned char max_col = 26;
    unsigned int len = 0;
    unsigned int wlen;
    unsigned int k;

    while (src[len] != 0) len++;
    if (len == 0) return 1;

    while (i < len) {
        if (src[i] == '\n') {
            if (do_draw && page == page_idx) {
                g_line_buf[col] = 0;
                gotoxy(3, start_y + line);
                cputs(g_line_buf);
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
        if (col > 0 && (unsigned char)(col + wlen) > max_col) {
            if (do_draw && page == page_idx) {
                g_line_buf[col] = 0;
                gotoxy(3, start_y + line);
                cputs(g_line_buf);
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
            gotoxy(3, start_y + line);
            cputs(g_line_buf);
        }
        return page + 1u;
    }
    return (page == 0) ? 1u : page;
}

void render_init(void) {
    clrscr();
}

void render_draw(NesUiState *ui, const NesNode *node) {
    static const char *t_items[3] = { "New Game", "Continue", "Full Version" };
    static const char *p_items[5] = { "Resume", "Save (SRAM)", "Load (SRAM)", "Full Version", "Title" };
    unsigned char i;
    unsigned char cnt;

    if (!ui->dirty) return;
    ui->dirty = 0;
    clrscr();

    if (ui->mode == SCREEN_GAMEPLAY && ui->hide_ui) {
        return;
    }

    if (ui->mode == SCREEN_TITLE) {
        draw_rule(2);
        gotoxy(6, 4); cputs("MONGOLIAN WIND DEMO");
        gotoxy(7, 6); cputs("NES / Famicom MMC3");
        draw_rule(8);
        for (i = 0; i < 3; i++) {
            gotoxy(8, 12 + i * 2);
            cputs((ui->title_cursor == i) ? "> " : "  ");
            cputs(t_items[i]);
        }
        draw_rule(22);
        gotoxy(4, 24); cputs("A:Confirm  Up/Dn:Move");
    } else if (ui->mode == SCREEN_GAMEPLAY && node) {
        draw_rule(1);
        story_get_scene(node->bg_id, g_meta_buf, 20);
        gotoxy(2, 2); cputs("BG:"); cputs(g_meta_buf);
        draw_rule(3);

        story_get_speaker(node->sp_id, g_meta_buf, 24);
        if (g_meta_buf[0] != 0) {
            gotoxy(2, 5); cputs("["); cputs(g_meta_buf); cputs("]");
        }

        story_unpack_str(node->tx_id, g_text_buf, NES_TEXT_BUF_SIZE);
        ui->page_count = wrap_page_text(g_text_buf, ui->page_idx, 12, 7, 0);

        if (node->choice_count > 0 && ui->page_idx + 1u >= ui->page_count) {
            cnt = node->choice_count > 4 ? 4 : node->choice_count;
            for (i = 0; i < cnt; i++) {
                story_get_choice(node->choice_base, i, g_line_buf, 24);
                gotoxy(2, 9 + i * 2);
                cputs((ui->choice_cursor == i) ? ">" : " ");
                cputs(g_line_buf);
            }
        } else {
            wrap_page_text(g_text_buf, ui->page_idx, 12, 7, 1);
        }

        draw_rule(21);
        gotoxy(2, 23); cputs("A:Next B:Hide SEL:Save");
        gotoxy(2, 24); cputs("START:Menu");
    } else if (ui->mode == SCREEN_PAUSE) {
        draw_rule(3);
        gotoxy(10, 4); cputs("PAUSE MENU");
        draw_rule(5);
        for (i = 0; i < 5; i++) {
            gotoxy(8, 9 + i * 2);
            cputs((ui->pause_cursor == i) ? "> " : "  ");
            cputs(p_items[i]);
        }
        draw_rule(21);
    } else if (ui->mode == SCREEN_INFO) {
        unsigned char r, c, bit;
        unsigned int bi;
        for (r = 0; r < NES_QR_SIZE + 2u; r++) {
            gotoxy(2, r);
            for (c = 0; c < NES_QR_SIZE + 2u; c++) {
                bit = 0;
                if (r > 0 && r <= NES_QR_SIZE && c > 0 && c <= NES_QR_SIZE) {
                    bi = (unsigned int)(r - 1u) * NES_QR_SIZE + (unsigned int)(c - 1u);
                    bit = (unsigned char)((g_nes_qr_bits[bi >> 3] >> (7u - (bi & 7u))) & 1u);
                }
                revers(bit ? 0 : 1);
                cputc(' ');
            }
        }
        revers(0);
        gotoxy(5, 27);
        cputs("https://mc2.wawe.jp/");
    }

    if (ui->toast_timer > 0 && ui->toast_msg) {
        gotoxy(20, 2);
        cputs(ui->toast_msg);
    }
}
