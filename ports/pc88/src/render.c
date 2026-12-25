#define MNADV_PC88_STORY_IMPL
#include <conio.h>
#include <graphics.h>
#include <stdio.h>
#include "render.h"

static char g_text_buf[PC88_TEXT_BUF];
static char g_line_buf[72];
static char g_meta_buf[28];

static void copy_cstr_u8(const unsigned char *src, char *dst, unsigned int max_len) {
    unsigned int i = 0;
    while (src[i] != 0 && i + 1u < max_len) {
        dst[i] = (char)src[i];
        i++;
    }
    dst[i] = 0;
}

void story_get_node(unsigned int node_id, Pc88Node *out) {
    if (node_id >= PC88_NODE_COUNT) node_id = 0;
    *out = g_pc88_nodes[node_id];
}

void story_unpack_str(unsigned int str_id, char *dst, unsigned int max_len) {
    unsigned int off, i, o = 0;
    unsigned char slen, b;
    if (max_len == 0) return;
    if (str_id >= PC88_STR_COUNT) { dst[0] = 0; return; }
    off = g_pc88_str_offs[str_id];
    slen = g_pc88_str_lens[str_id];
    for (i = 0; i < slen && o + 1u < max_len; i++) {
        b = g_pc88_str_pool[off + i];
        if (b >= 0x80u) {
            unsigned int di = (unsigned int)(b - 0x80u) * 2u;
            dst[o++] = (char)g_pc88_dte[di];
            if (o + 1u < max_len && g_pc88_dte[di + 1u] != 0) dst[o++] = (char)g_pc88_dte[di + 1u];
        } else {
            dst[o++] = (char)b;
        }
    }
    dst[o] = 0;
}

void story_get_speaker(unsigned char sp_id, char *dst, unsigned int max_len) {
    if (sp_id == 0xFFu || sp_id >= PC88_SPEAKER_COUNT) {
        if (max_len > 0) dst[0] = 0;
        return;
    }
    copy_cstr_u8(g_pc88_speakers + (unsigned int)sp_id * PC88_SPEAKER_STRIDE, dst, max_len);
}

void story_get_scene(unsigned char bg_id, char *dst, unsigned int max_len) {
    if (bg_id >= PC88_SCENE_COUNT) {
        if (max_len > 0) dst[0] = 0;
        return;
    }
    copy_cstr_u8(g_pc88_scenes + (unsigned int)bg_id * PC88_SCENE_STRIDE, dst, max_len);
}

void story_get_choice(unsigned char choice_base, unsigned char idx, char *dst, unsigned int max_len) {
    unsigned int pos = (unsigned int)choice_base + idx;
    if (pos >= PC88_CHOICE_COUNT) {
        if (max_len > 0) dst[0] = 0;
        return;
    }
    story_unpack_str(g_pc88_choices[pos], dst, max_len);
}

static unsigned char qr_mod(int r, int c) {
    unsigned int bi;
    if (r < 0 || c < 0 || r >= (int)PC88_QR_SIZE || c >= (int)PC88_QR_SIZE) return 0;
    bi = (unsigned int)r * PC88_QR_SIZE + (unsigned int)c;
    return (unsigned char)((g_pc88_qr_bits[bi >> 3] >> (7u - (bi & 7u))) & 1u);
}

static void pc88_draw_qr(void) {
    int total = (int)PC88_QR_SIZE + 4;
    int scale = 6;
    int ox = (640 - total * scale) / 2;
    int oy = 8;
    int r, c, dy;

    clg();
    if (ox < 0) ox = 0;
    for (r = 0; r < total; r++) {
        for (c = 0; c < total; c++) {
            /* Lit white pixels for quiet zone and 0-bits; leave dark modules black */
            if (!qr_mod(r - 2, c - 2)) {
                int px = ox + c * scale;
                int py = oy + r * scale;
                for (dy = 0; dy < scale; dy++) {
                    draw(px, py + dy, px + scale - 1, py + dy);
                }
            }
        }
    }
}

static void draw_rule(unsigned char y) {
    gotoxy(4, y);
    puts("+----------------------------------------------------------------------+");
}

static unsigned int wrap_page_text(const char *src, unsigned int page_idx,
                                   unsigned char max_lines, unsigned char start_y,
                                   unsigned char do_draw) {
    unsigned int i = 0, page = 0, len = 0, wlen, k;
    unsigned char line = 0, col = 0, max_col = 66;

    while (src[len] != 0) len++;
    if (len == 0) return 1;

    while (i < len) {
        if (src[i] == '\n') {
            if (do_draw && page == page_idx) { g_line_buf[col] = 0; gotoxy(6, start_y + line); puts(g_line_buf); }
            col = 0; line++;
            if (line >= max_lines) { line = 0; page++; }
            i++; continue;
        }
        if (col == 0 && src[i] == ' ') { i++; continue; }
        wlen = 0;
        while (i + wlen < len && src[i + wlen] != ' ' && src[i + wlen] != '\n') wlen++;
        if (wlen > max_col) wlen = max_col;
        if (col > 0 && (unsigned char)(col + wlen) > max_col) {
            if (do_draw && page == page_idx) { g_line_buf[col] = 0; gotoxy(6, start_y + line); puts(g_line_buf); }
            col = 0; line++;
            if (line >= max_lines) { line = 0; page++; }
        }
        for (k = 0; k < wlen; k++) if (col < max_col) g_line_buf[col++] = src[i + k];
        i += wlen;
        if (i < len && src[i] == ' ') { if (col < max_col) g_line_buf[col++] = ' '; i++; }
    }
    if (col > 0) {
        if (do_draw && page == page_idx) { g_line_buf[col] = 0; gotoxy(6, start_y + line); puts(g_line_buf); }
        return page + 1u;
    }
    return (page == 0) ? 1u : page;
}

void render_init(void) {
    clg();
    clrscr();
}

void render_draw(Pc88UiState *ui, const Pc88Node *node) {
    static const char *t_items[2] = { "New Game", "Full Version (QR)" };
    static const char *p_items[4] = { "Resume", "Restart", "Full Version (QR)", "Title" };
    unsigned char i, cnt;

    if (!ui->dirty) return;
    ui->dirty = 0;

    if (ui->mode == SCREEN_QR) {
        clrscr();
        pc88_draw_qr();
        gotoxy(16, 23); puts("SCAN QR FOR FULL VERSION - https://mc2.wawe.jp/");
        gotoxy(30, 24); puts("Enter / Esc: Back");
        return;
    }

    clg();
    clrscr();

    if (ui->mode == SCREEN_GAMEPLAY && ui->hide_ui) return;

    if (ui->mode == SCREEN_TITLE) {
        draw_rule(3);
        gotoxy(27, 5); puts("MONGOLIAN WIND (DEMO)");
        gotoxy(25, 7); puts("NEC PC-8801 (OPN / 640x200)");
        draw_rule(9);
        for (i = 0; i < 2; i++) {
            gotoxy(28, 13 + i * 2);
            printf("%s%s", (ui->title_cursor == i) ? "> " : "  ", t_items[i]);
        }
        draw_rule(19);
        gotoxy(22, 21); puts("Up/Down or W/S: Move   Enter/Space: OK");
    } else if (ui->mode == SCREEN_GAMEPLAY && node) {
        draw_rule(1);
        story_get_scene(node->bg_id, g_meta_buf, 24);
        gotoxy(6, 2); printf("Scene: %s", g_meta_buf);
        draw_rule(3);

        story_get_speaker(node->sp_id, g_meta_buf, 20);
        if (g_meta_buf[0] != 0) { gotoxy(6, 5); printf("[%s]", g_meta_buf); }

        story_unpack_str(node->tx_id, g_text_buf, PC88_TEXT_BUF);
        ui->page_count = wrap_page_text(g_text_buf, ui->page_idx, 10, 7, 0);

        if (node->choice_count > 0 && ui->page_idx + 1u >= ui->page_count) {
            cnt = node->choice_count > 4 ? 4 : node->choice_count;
            for (i = 0; i < cnt; i++) {
                story_get_choice(node->choice_base, i, g_line_buf, 60);
                gotoxy(6, 8 + i * 2);
                printf("%s%s", (ui->choice_cursor == i) ? "> " : "  ", g_line_buf);
            }
        } else {
            wrap_page_text(g_text_buf, ui->page_idx, 10, 7, 1);
        }
        draw_rule(19);
        gotoxy(18, 21); puts("Enter/Space: Next   H: Hide   Esc/M: Menu");
    } else if (ui->mode == SCREEN_PAUSE) {
        draw_rule(4);
        gotoxy(34, 5); puts("PAUSE MENU");
        draw_rule(6);
        for (i = 0; i < 4; i++) {
            gotoxy(28, 9 + i * 2);
            printf("%s%s", (ui->pause_cursor == i) ? "> " : "  ", p_items[i]);
        }
        draw_rule(19);
    }
}
