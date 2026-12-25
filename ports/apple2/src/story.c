#include <stdio.h>
#include <string.h>
#include "story.h"

static FILE *g_fp = NULL;
static A2StoryMeta g_meta;
static unsigned char g_dte[256];
static unsigned char g_raw[200];

static unsigned int rd_u16(const unsigned char *p) {
    return (unsigned int)p[0] | ((unsigned int)p[1] << 8);
}

static unsigned long rd_u32(const unsigned char *p) {
    return (unsigned long)p[0] | ((unsigned long)p[1] << 8) |
           ((unsigned long)p[2] << 16) | ((unsigned long)p[3] << 24);
}

int story_open(void) {
    unsigned char hdr[36];
    g_fp = fopen("STORY.BIN", "rb");
    if (!g_fp) g_fp = fopen("DATA/STORY.BIN", "rb");
    if (!g_fp) return -1;
    if (fread(hdr, 1, 36, g_fp) != 36 || memcmp(hdr, "MNAV", 4) != 0) {
        fclose(g_fp); g_fp = NULL; return -1;
    }
    g_meta.node_count = rd_u16(hdr + 4);
    g_meta.str_count = rd_u16(hdr + 6);
    g_meta.speaker_count = hdr[8];
    g_meta.scene_count = hdr[9];
    g_meta.choice_count = rd_u16(hdr + 10);
    g_meta.dte_off = rd_u32(hdr + 12);
    g_meta.sp_off = rd_u32(hdr + 16);
    g_meta.scene_off = rd_u32(hdr + 20);
    g_meta.choice_off = rd_u32(hdr + 24);
    g_meta.nodes_off = rd_u32(hdr + 28);
    g_meta.strtab_off = rd_u32(hdr + 32);
    g_meta.pool_off = g_meta.strtab_off + (unsigned long)g_meta.str_count * 6UL;

    fseek(g_fp, (long)g_meta.dte_off, SEEK_SET);
    if (fread(g_dte, 1, 256, g_fp) != 256) {
        fclose(g_fp); g_fp = NULL; return -1;
    }
    return 0;
}

void story_close(void) {
    if (g_fp) { fclose(g_fp); g_fp = NULL; }
}

const A2StoryMeta *story_meta(void) { return &g_meta; }

int story_get_node(unsigned int node_id, A2Node *out) {
    unsigned char rec[16];
    unsigned char i;
    if (!g_fp) return -1;
    if (node_id >= g_meta.node_count) node_id = 0;
    fseek(g_fp, (long)(g_meta.nodes_off + (unsigned long)node_id * 16UL), SEEK_SET);
    if (fread(rec, 1, 16, g_fp) != 16) return -1;
    out->bg_id = rec[0];
    out->bgm_id = rec[1];
    out->sp_id = rec[2];
    out->choice_count = rec[3];
    out->flags = rec[4];
    out->choice_base = rec[5];
    out->tx_id = rd_u16(rec + 6);
    for (i = 0; i < 4; i++) out->edges[i] = rd_u16(rec + 8 + i * 2);
    return 0;
}

void story_unpack_str(unsigned int str_id, char *dst, unsigned int max_len) {
    unsigned char ent[6];
    unsigned long off;
    unsigned int slen, i, o = 0;
    unsigned char b;
    if (max_len == 0) return;
    if (!g_fp || str_id >= g_meta.str_count) { dst[0] = 0; return; }
    fseek(g_fp, (long)(g_meta.strtab_off + (unsigned long)str_id * 6UL), SEEK_SET);
    if (fread(ent, 1, 6, g_fp) != 6) { dst[0] = 0; return; }
    off = rd_u32(ent);
    slen = rd_u16(ent + 4);
    if (slen > sizeof(g_raw)) slen = sizeof(g_raw);
    fseek(g_fp, (long)(g_meta.pool_off + off), SEEK_SET);
    if (fread(g_raw, 1, slen, g_fp) != slen) { dst[0] = 0; return; }
    for (i = 0; i < slen && o + 1u < max_len; i++) {
        b = g_raw[i];
        if (b >= 0x80u) {
            unsigned int di = (unsigned int)(b - 0x80u) * 2u;
            dst[o++] = (char)g_dte[di];
            if (o + 1u < max_len && g_dte[di + 1u] != 0) dst[o++] = (char)g_dte[di + 1u];
        } else {
            dst[o++] = (char)b;
        }
    }
    dst[o] = 0;
}

void story_get_speaker(unsigned char sp_id, char *dst, unsigned int max_len) {
    unsigned char buf[24];
    unsigned int i = 0;
    if (!g_fp || sp_id == 0xFFu || sp_id >= g_meta.speaker_count) {
        if (max_len > 0) dst[0] = 0;
        return;
    }
    fseek(g_fp, (long)(g_meta.sp_off + (unsigned long)sp_id * 24UL), SEEK_SET);
    if (fread(buf, 1, 24, g_fp) != 24) { dst[0] = 0; return; }
    while (i < 23u && buf[i] != 0 && i + 1u < max_len) { dst[i] = (char)buf[i]; i++; }
    dst[i] = 0;
}

void story_get_scene(unsigned char bg_id, char *dst, unsigned int max_len) {
    unsigned char buf[24];
    unsigned int i = 0;
    if (!g_fp || bg_id >= g_meta.scene_count) {
        if (max_len > 0) dst[0] = 0;
        return;
    }
    fseek(g_fp, (long)(g_meta.scene_off + (unsigned long)bg_id * 24UL), SEEK_SET);
    if (fread(buf, 1, 24, g_fp) != 24) { dst[0] = 0; return; }
    while (i < 23u && buf[i] != 0 && i + 1u < max_len) { dst[i] = (char)buf[i]; i++; }
    dst[i] = 0;
}

void story_get_choice(unsigned char choice_base, unsigned char idx, char *dst, unsigned int max_len) {
    unsigned char b[2];
    unsigned int pos = (unsigned int)choice_base + idx;
    if (!g_fp || pos >= g_meta.choice_count) {
        if (max_len > 0) dst[0] = 0;
        return;
    }
    fseek(g_fp, (long)(g_meta.choice_off + (unsigned long)pos * 2UL), SEEK_SET);
    if (fread(b, 1, 2, g_fp) != 2) { dst[0] = 0; return; }
    story_unpack_str(rd_u16(b), dst, max_len);
}
