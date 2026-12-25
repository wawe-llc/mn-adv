#include "render.h"
#include <stdio.h>
#include <stdlib.h>

static char g_text_buf[MSX_TEXT_BUF];
static char g_line_buf[40];
static char g_meta_buf[26];
static unsigned char g_qr_sz = 0;
static unsigned char g_qr_bits[MSX_QR_MAX_BYTES];
static unsigned char g_qr_loaded = 0;

/* VT52 / MSX BIOS cursor helpers */
static void cls(void) { putchar(0x0C); }
static void goto_xy(unsigned char x, unsigned char y) {
    putchar(0x1B); putchar('Y');
    putchar((unsigned char)(32 + y));
    putchar((unsigned char)(32 + x));
}

/* Upload 16 2x2 quadrant QR tiles (codes 0x80..0x8F) to MSX Screen 0 pattern table (VRAM 0x0800) */
static void vdp_upload_qr_tiles(void) {
    unsigned int addr = 0x0800u + 0x80u * 8u;
    unsigned char q, r;
    outp(0x99, (unsigned char)(addr & 0xFFu));
    outp(0x99, (unsigned char)(0x40u | ((addr >> 8) & 0x3Fu)));
    for (q = 0; q < 16; q++) {
        /* 0 bit = white (lit pixel), 1 bit = black (dark bg) */
        unsigned char top = 0, bot = 0;
        if (!(q & 1)) top |= 0xF0;
        if (!(q & 2)) top |= 0x0F;
        if (!(q & 4)) bot |= 0xF0;
        if (!(q & 8)) bot |= 0x0F;
        for (r = 0; r < 4; r++) outp(0x98, top);
        for (r = 0; r < 4; r++) outp(0x98, bot);
    }
}

static unsigned char qr_mod(int r, int c) {
    unsigned int bi;
    if (r < 0 || c < 0 || r >= (int)g_qr_sz || c >= (int)g_qr_sz) return 0;
    bi = (unsigned int)r * g_qr_sz + (unsigned int)c;
    return (unsigned char)((g_qr_bits[bi >> 3] >> (7u - (bi & 7u))) & 1u);
}

static void draw_rule(unsigned char y) {
    goto_xy(1, y);
    puts("+------------------------------------+");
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
            if (do_draw && page == page_idx) { g_line_buf[col] = 0; goto_xy(2, start_y + line); printf("%s", g_line_buf); }
            col = 0; line++;
            if (line >= max_lines) { line = 0; page++; }
            i++; continue;
        }
        if (col == 0 && src[i] == ' ') { i++; continue; }
        wlen = 0;
        while (i + wlen < len && src[i + wlen] != ' ' && src[i + wlen] != '\n') wlen++;
        if (wlen > max_col) wlen = max_col;
        if (col > 0 && (unsigned char)(col + wlen) > max_col) {
            if (do_draw && page == page_idx) { g_line_buf[col] = 0; goto_xy(2, start_y + line); printf("%s", g_line_buf); }
            col = 0; line++;
            if (line >= max_lines) { line = 0; page++; }
        }
        for (k = 0; k < wlen; k++) if (col < max_col) g_line_buf[col++] = src[i + k];
        i += wlen;
        if (i < len && src[i] == ' ') { if (col < max_col) g_line_buf[col++] = ' '; i++; }
    }
    if (col > 0) {
        if (do_draw && page == page_idx) { g_line_buf[col] = 0; goto_xy(2, start_y + line); printf("%s", g_line_buf); }
        return page + 1u;
    }
    return (page == 0) ? 1u : page;
}

void render_init(void) {
    vdp_upload_qr_tiles();
    g_qr_loaded = (story_load_qr(&g_qr_sz, g_qr_bits, sizeof(g_qr_bits)) == 0);
    cls();
}

void render_draw(MsxUiState *ui, const MsxNode *node) {
    static const char *t_items[3] = { "New Game", "Continue", "Full Version (QR)" };
    static const char *p_items[5] = { "Resume", "Save", "Load", "Full Version (QR)", "Title" };
    unsigned char i, cnt;

    if (!ui->dirty) return;
    ui->dirty = 0;
    cls();

    if (ui->mode == SCREEN_GAMEPLAY && ui->hide_ui) return;

    if (ui->mode == SCREEN_TITLE) {
        draw_rule(2);
        goto_xy(9, 4); puts("MONGOLIAN WIND (DEMO)");
        goto_xy(10, 6); puts("MSX / MSX2 (MSX-DOS)");
        draw_rule(8);
        for (i = 0; i < 3; i++) {
            goto_xy(9, 11 + i * 2);
            printf("%s%s", (ui->title_cursor == i) ? "> " : "  ", t_items[i]);
        }
        draw_rule(19);
        goto_xy(4, 21); puts("Enter:OK Up/Dn:Move Q:Quit");
    } else if (ui->mode == SCREEN_GAMEPLAY && node) {
        draw_rule(1);
        story_get_scene(node->bg_id, g_meta_buf, 24);
        goto_xy(3, 2); printf("Scene: %s", g_meta_buf);
        draw_rule(3);

        story_get_speaker(node->sp_id, g_meta_buf, 24);
        if (g_meta_buf[0] != 0) { goto_xy(3, 4); printf("[%s]", g_meta_buf); }

        story_unpack_str(node->tx_id, g_text_buf, MSX_TEXT_BUF);
        ui->page_count = wrap_page_text(g_text_buf, ui->page_idx, 10, 6, 0);

        if (node->choice_count > 0 && ui->page_idx + 1u >= ui->page_count) {
            cnt = node->choice_count > 4 ? 4 : node->choice_count;
            for (i = 0; i < cnt; i++) {
                story_get_choice(node->choice_base, i, g_line_buf, 32);
                goto_xy(2, 7 + i * 2);
                printf("%s%s", (ui->choice_cursor == i) ? "> " : "  ", g_line_buf);
            }
        } else {
            wrap_page_text(g_text_buf, ui->page_idx, 10, 6, 1);
        }
        draw_rule(18);
        goto_xy(2, 20); puts("Enter:Next H:Hide S:Save Esc:Menu");
    } else if (ui->mode == SCREEN_PAUSE) {
        draw_rule(3);
        goto_xy(14, 4); puts("PAUSE MENU");
        draw_rule(5);
        for (i = 0; i < 5; i++) {
            goto_xy(10, 7 + i * 2);
            printf("%s%s", (ui->pause_cursor == i) ? "> " : "  ", p_items[i]);
        }
        draw_rule(19);
    } else if (ui->mode == SCREEN_QR) {
        if (g_qr_loaded) {
            int total = (int)g_qr_sz + 2;
            int rows = (total + 1) / 2;
            int ry, cx;
            for (ry = 0; ry < rows && ry < 18; ry++) {
                goto_xy(12, 2 + ry);
                for (cx = 0; cx < total; cx += 2) {
                    int r0 = ry * 2 - 1, c0 = cx - 1;
                    unsigned char q = 0;
                    if (qr_mod(r0, c0)) q |= 1;
                    if (qr_mod(r0, c0 + 1)) q |= 2;
                    if (qr_mod(r0 + 1, c0)) q |= 4;
                    if (qr_mod(r0 + 1, c0 + 1)) q |= 8;
                    putchar((char)(0x80u + q));
                }
            }
        }
        goto_xy(6, 19); puts("SCAN QR FOR FULL VERSION");
        goto_xy(8, 21); puts("https://mc2.wawe.jp/");
        goto_xy(9, 22); puts("Press Enter / Esc");
    }

    if (ui->toast_timer > 0 && ui->toast_msg) {
        goto_xy(28, 2); printf("%s", ui->toast_msg);
    }
}
