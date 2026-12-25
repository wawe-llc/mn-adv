#define MNADV_PCE_QR_IMPL
#include "render.h"
#include <conio.h>

/* HuC6260 VCE palette regs (0000000gggrrrbbb) */
#define VCE_ADDR_LO (*(volatile unsigned char *)0x0402)
#define VCE_ADDR_HI (*(volatile unsigned char *)0x0403)
#define VCE_DATA_LO (*(volatile unsigned char *)0x0404)
#define VCE_DATA_HI (*(volatile unsigned char *)0x0405)

static char g_text_buf[PCE_TEXT_BUF_SIZE];
static char g_line_buf[44];
static char g_meta_buf[28];

static void set_bg_mood(unsigned char mood) {
    /* 4 subtle steppe moods: 0=indigo, 1=prairie blue, 2=warm dusk, 3=night */
    static const unsigned int moods[4] = { 0x0013u, 0x0051u, 0x0059u, 0x0009u };
    unsigned int c = moods[mood & 3u];
    VCE_ADDR_LO = 0;
    VCE_ADDR_HI = 0;
    VCE_DATA_LO = (unsigned char)(c & 0xFFu);
    VCE_DATA_HI = (unsigned char)((c >> 8) & 0x01u);
}

static void draw_rule(unsigned char y) {
    gotoxy(1, y);
    cputs("+----------------------------------+");
}

static unsigned int wrap_page_text(const char *src, unsigned int page_idx,
                                   unsigned char max_lines, unsigned char start_y,
                                   unsigned char do_draw) {
    unsigned int i = 0;
    unsigned int page = 0;
    unsigned char line = 0;
    unsigned char col = 0;
    unsigned char max_col = 32;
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
    set_bg_mood(0);
}

void render_draw(PceUiState *ui, const PceNode *node) {
    static const char *t_items[3] = { "New Game", "Continue", "Full Version" };
    static const char *p_items[5] = { "Resume", "Bookmark Save", "Load Bookmark", "Full Version", "Title" };
    unsigned char i;
    unsigned char cnt;

    if (!ui->dirty) return;
    ui->dirty = 0;
    clrscr();

    if (ui->mode == SCREEN_GAMEPLAY && ui->hide_ui) {
        set_bg_mood(node ? node->bg_id : 0);
        return;
    }

    if (ui->mode == SCREEN_TITLE) {
        set_bg_mood(0);
        draw_rule(2);
        gotoxy(7, 4); cputs("MONGOLIAN WIND (DEMO)");
        gotoxy(6, 6); cputs("PC Engine / HuCard 256K");
        draw_rule(8);
        for (i = 0; i < 3; i++) {
            gotoxy(10, 11 + i * 2);
            cputs((ui->title_cursor == i) ? "> " : "  ");
            cputs(t_items[i]);
        }
        draw_rule(21);
        gotoxy(4, 22); cputs("I:Confirm  Up/Dn:Move");
    } else if (ui->mode == SCREEN_GAMEPLAY && node) {
        set_bg_mood(node->bg_id);
        draw_rule(1);
        story_get_scene(node->bg_id, g_meta_buf, 26);
        gotoxy(3, 2); cputs("Scene: "); cputs(g_meta_buf);
        draw_rule(3);

        story_get_speaker(node->sp_id, g_meta_buf, 26);
        if (g_meta_buf[0] != 0) {
            gotoxy(3, 5); cputs("["); cputs(g_meta_buf); cputs("]");
        }

        story_unpack_str(node->tx_id, g_text_buf, PCE_TEXT_BUF_SIZE);
        ui->page_count = wrap_page_text(g_text_buf, ui->page_idx, 10, 7, 0);

        if (node->choice_count > 0 && ui->page_idx + 1u >= ui->page_count) {
            cnt = node->choice_count > 4 ? 4 : node->choice_count;
            for (i = 0; i < cnt; i++) {
                story_get_choice(node->choice_base, i, g_line_buf, 30);
                gotoxy(2, 8 + i * 2);
                cputs((ui->choice_cursor == i) ? "> " : "  ");
                cputs(g_line_buf);
            }
        } else {
            wrap_page_text(g_text_buf, ui->page_idx, 10, 7, 1);
        }

        draw_rule(19);
        gotoxy(2, 20); cputs("I:Next II:Hide SEL:Save RUN:Menu");
    } else if (ui->mode == SCREEN_PAUSE) {
        draw_rule(3);
        gotoxy(12, 4); cputs("PAUSE MENU");
        draw_rule(5);
        for (i = 0; i < 5; i++) {
            gotoxy(9, 8 + i * 2);
            cputs((ui->pause_cursor == i) ? "> " : "  ");
            cputs(p_items[i]);
        }
        draw_rule(20);
    } else if (ui->mode == SCREEN_INFO) {
        unsigned char r, c, bit;
        unsigned int bi;
        set_bg_mood(0);
        /* Crisp black-on-white QR code using conio reverse-video cells */
        for (r = 0; r < PCE_QR_SIZE + 2u; r++) {
            gotoxy(4, r);
            for (c = 0; c < PCE_QR_SIZE + 2u; c++) {
                bit = 0;
                if (r > 0 && r <= PCE_QR_SIZE && c > 0 && c <= PCE_QR_SIZE) {
                    bi = (unsigned int)(r - 1u) * PCE_QR_SIZE + (unsigned int)(c - 1u);
                    bit = (unsigned char)((g_pce_qr_bits[bi >> 3] >> (7u - (bi & 7u))) & 1u);
                }
                revers(bit ? 0 : 1);
                cputc(' ');
            }
        }
        revers(0);
        gotoxy(2, 27);
        cputs("https://mc2.wawe.jp/ (I/II:Back)");
    }

    if (ui->toast_timer > 0 && ui->toast_msg) {
        gotoxy(22, 2);
        cputs(ui->toast_msg);
    }
}
