#define MNADV_ZX_STORY_IMPL
#include <conio.h>
#include <stdio.h>
#include <string.h>
#include "render.h"

static char g_text_buf[ZX_TEXT_BUF];
static char g_line_buf[36];
static char g_meta_buf[24];

static void copy_cstr_u8(const unsigned char *src, char *dst, unsigned int max_len) {
    unsigned int i = 0;
    while (src[i] != 0 && i + 1u < max_len) {
        dst[i] = (char)src[i];
        i++;
    }
    dst[i] = 0;
}

void story_get_node(unsigned int node_id, ZxNode *out) {
    if (node_id >= ZX_NODE_COUNT) node_id = 0;
    *out = g_zx_nodes[node_id];
}

void story_unpack_str(unsigned int str_id, char *dst, unsigned int max_len) {
    unsigned int off, i, o = 0;
    unsigned char slen, b;
    if (max_len == 0) return;
    if (str_id >= ZX_STR_COUNT) { dst[0] = 0; return; }
    off = g_zx_str_offs[str_id];
    slen = g_zx_str_lens[str_id];
    for (i = 0; i < slen && o + 1u < max_len; i++) {
        b = g_zx_str_pool[off + i];
        if (b >= 0x80u) {
            unsigned int di = (unsigned int)(b - 0x80u) * 2u;
            dst[o++] = (char)g_zx_dte[di];
            if (o + 1u < max_len && g_zx_dte[di + 1u] != 0) dst[o++] = (char)g_zx_dte[di + 1u];
        } else {
            dst[o++] = (char)b;
        }
    }
    dst[o] = 0;
}

void story_get_speaker(unsigned char sp_id, char *dst, unsigned int max_len) {
    if (sp_id == 0xFFu || sp_id >= ZX_SPEAKER_COUNT) {
        if (max_len > 0) dst[0] = 0;
        return;
    }
    copy_cstr_u8(g_zx_speakers + (unsigned int)sp_id * ZX_SPEAKER_STRIDE, dst, max_len);
}

void story_get_scene(unsigned char bg_id, char *dst, unsigned int max_len) {
    if (bg_id >= ZX_SCENE_COUNT) {
        if (max_len > 0) dst[0] = 0;
        return;
    }
    copy_cstr_u8(g_zx_scenes + (unsigned int)bg_id * ZX_SCENE_STRIDE, dst, max_len);
}

void story_get_choice(unsigned char choice_base, unsigned char idx, char *dst, unsigned int max_len) {
    unsigned int pos = (unsigned int)choice_base + idx;
    if (pos >= ZX_CHOICE_COUNT) {
        if (max_len > 0) dst[0] = 0;
        return;
    }
    story_unpack_str(g_zx_choices[pos], dst, max_len);
}

static unsigned char qr_mod(int r, int c) {
    unsigned int bi;
    if (r < 0 || c < 0 || r >= (int)ZX_QR_SIZE || c >= (int)ZX_QR_SIZE) return 0;
    bi = (unsigned int)r * ZX_QR_SIZE + (unsigned int)c;
    return (unsigned char)((g_zx_qr_bits[bi >> 3] >> (7u - (bi & 7u))) & 1u);
}

static void zx_draw_qr(void) {
    unsigned char *vram = (unsigned char *)0x4000u;
    unsigned char *attr = (unsigned char *)0x5800u;
    int scale = 4;
    int px_w = (int)ZX_QR_SIZE * scale;
    int ox = (256 - px_w) / 2;
    int oy = 12;
    int r, c, dy, dx, x, y;
    unsigned int addr;

    memset(vram, 0x00, 0x1800u);
    memset(attr, 0x07, 0x0300u); /* white ink on black paper for text rows */

    /* White paper + black ink (0x38) over QR area gives automatic generous white quiet zone */
    for (r = 0; r < 16; r++) {
        for (c = 8; c < 24; c++) {
            attr[(unsigned int)r * 32u + (unsigned int)c] = 0x38;
        }
    }

    for (r = 0; r < (int)ZX_QR_SIZE; r++) {
        for (c = 0; c < (int)ZX_QR_SIZE; c++) {
            if (!qr_mod(r, c)) continue;
            for (dy = 0; dy < scale; dy++) {
                y = oy + r * scale + dy;
                for (dx = 0; dx < scale; dx++) {
                    x = ox + c * scale + dx;
                    addr = 0x4000u |
                           (((unsigned int)y & 0xC0u) << 5) |
                           (((unsigned int)y & 0x07u) << 8) |
                           (((unsigned int)y & 0x38u) << 2) |
                           ((unsigned int)x >> 3);
                    *(unsigned char *)addr |= (unsigned char)(0x80u >> (x & 7));
                }
            }
        }
    }
}

static void draw_rule(unsigned char y) {
    gotoxy(0, y);
    puts("+------------------------------+");
}

static unsigned int wrap_page_text(const char *src, unsigned int page_idx,
                                   unsigned char max_lines, unsigned char start_y,
                                   unsigned char do_draw) {
    unsigned int i = 0, page = 0, len = 0, wlen, k;
    unsigned char line = 0, col = 0, max_col = 28;

    while (src[len] != 0) len++;
    if (len == 0) return 1;

    while (i < len) {
        if (src[i] == '\n') {
            if (do_draw && page == page_idx) { g_line_buf[col] = 0; gotoxy(2, start_y + line); puts(g_line_buf); }
            col = 0; line++;
            if (line >= max_lines) { line = 0; page++; }
            i++; continue;
        }
        if (col == 0 && src[i] == ' ') { i++; continue; }
        wlen = 0;
        while (i + wlen < len && src[i + wlen] != ' ' && src[i + wlen] != '\n') wlen++;
        if (wlen > max_col) wlen = max_col;
        if (col > 0 && (unsigned char)(col + wlen) > max_col) {
            if (do_draw && page == page_idx) { g_line_buf[col] = 0; gotoxy(2, start_y + line); puts(g_line_buf); }
            col = 0; line++;
            if (line >= max_lines) { line = 0; page++; }
        }
        for (k = 0; k < wlen; k++) if (col < max_col) g_line_buf[col++] = src[i + k];
        i += wlen;
        if (i < len && src[i] == ' ') { if (col < max_col) g_line_buf[col++] = ' '; i++; }
    }
    if (col > 0) {
        if (do_draw && page == page_idx) { g_line_buf[col] = 0; gotoxy(2, start_y + line); puts(g_line_buf); }
        return page + 1u;
    }
    return (page == 0) ? 1u : page;
}

void render_init(void) {
    memset((void *)0x5800u, 0x07, 0x0300u);
    clrscr();
}

void render_draw(ZxUiState *ui, const ZxNode *node) {
    static const char *t_items[2] = { "New Game", "Full Version (QR)" };
    static const char *p_items[4] = { "Resume", "Restart", "Full Version (QR)", "Title" };
    unsigned char i, cnt;

    if (!ui->dirty) return;
    ui->dirty = 0;

    if (ui->mode == SCREEN_QR) {
        zx_draw_qr();
        gotoxy(4, 18); puts("SCAN QR FOR FULL VERSION");
        gotoxy(6, 20); puts("https://mc2.wawe.jp/");
        gotoxy(7, 22); puts("Enter/Space: Back");
        return;
    }

    memset((void *)0x5800u, 0x07, 0x0300u);
    clrscr();

    if (ui->mode == SCREEN_GAMEPLAY && ui->hide_ui) return;

    if (ui->mode == SCREEN_TITLE) {
        draw_rule(2);
        gotoxy(6, 4); puts("MONGOLIAN WIND DEMO");
        gotoxy(7, 6); puts("ZX Spectrum 48K/128K");
        draw_rule(8);
        for (i = 0; i < 2; i++) {
            gotoxy(6, 12 + i * 2);
            printf("%s%s", (ui->title_cursor == i) ? "> " : "  ", t_items[i]);
        }
        draw_rule(19);
        gotoxy(3, 21); puts("QAOP/WASD Enter:OK M:Menu");
    } else if (ui->mode == SCREEN_GAMEPLAY && node) {
        draw_rule(0);
        story_get_scene(node->bg_id, g_meta_buf, 20);
        gotoxy(1, 1); printf("BG:%s", g_meta_buf);
        draw_rule(2);

        story_get_speaker(node->sp_id, g_meta_buf, 18);
        if (g_meta_buf[0] != 0) { gotoxy(1, 4); printf("[%s]", g_meta_buf); }

        story_unpack_str(node->tx_id, g_text_buf, ZX_TEXT_BUF);
        ui->page_count = wrap_page_text(g_text_buf, ui->page_idx, 11, 6, 0);

        if (node->choice_count > 0 && ui->page_idx + 1u >= ui->page_count) {
            cnt = node->choice_count > 4 ? 4 : node->choice_count;
            for (i = 0; i < cnt; i++) {
                story_get_choice(node->choice_base, i, g_line_buf, 26);
                gotoxy(1, 7 + i * 2);
                printf("%s%s", (ui->choice_cursor == i) ? ">" : " ", g_line_buf);
            }
        } else {
            wrap_page_text(g_text_buf, ui->page_idx, 11, 6, 1);
        }
        draw_rule(19);
        gotoxy(1, 21); puts("Enter:Next H:Hide M:Menu");
    } else if (ui->mode == SCREEN_PAUSE) {
        draw_rule(3);
        gotoxy(11, 4); puts("PAUSE MENU");
        draw_rule(5);
        for (i = 0; i < 4; i++) {
            gotoxy(6, 9 + i * 2);
            printf("%s%s", (ui->pause_cursor == i) ? "> " : "  ", p_items[i]);
        }
        draw_rule(19);
    }
}
