#define MNADV_SNES_META_IMPL
#include "story.h"

static u16 rd_u16_le(const u8 *p) {
    return (u16)p[0] | ((u16)p[1] << 8);
}

static void copy_cstr_limit(const u8 *src, char *dst, u16 max_len) {
    u16 i = 0;
    while (src[i] != 0 && i + 1 < max_len) {
        dst[i] = (char)src[i];
        i++;
    }
    dst[i] = 0;
}

void story_get_node(u16 node_id, SnesNode *out) {
    u8 chunk;
    u16 idx;
    const u8 *base;
    const u8 *rec;
    u8 i;

    if (node_id >= SNES_NODE_COUNT) node_id = 0;
    chunk = (u8)(node_id / SNES_NODES_PER_CHUNK);
    idx = (u16)(node_id % SNES_NODES_PER_CHUNK);
    base = snes_node_chunk(chunk);
    rec = base + (u16)(idx * 16u);

    out->bg_id = rec[0];
    out->bgm_id = rec[1];
    out->sp_id = rec[2];
    out->choice_count = rec[3];
    out->flags = rec[4];
    out->choice_base = rec[5];
    out->tx_id = rd_u16_le(rec + 6);
    for (i = 0; i < 4; i++) {
        out->edges[i] = rd_u16_le(rec + 8 + (u16)(i * 2u));
    }
}

void story_unpack_str(u16 str_id, char *dst, u16 max_len) {
    const u8 *tab;
    const u8 *src;
    const u8 *dte;
    u8 chunk;
    u16 off;
    u16 slen;
    u16 i;
    u16 o = 0;
    u8 b;

    if (max_len == 0) return;
    if (str_id >= SNES_STR_COUNT) { dst[0] = 0; return; }

    tab = snes_str_table_ptr() + (u16)(str_id * 6u);
    chunk = tab[0];
    off = rd_u16_le(tab + 2);
    slen = rd_u16_le(tab + 4);
    src = snes_str_chunk(chunk) + off;
    dte = snes_dte_table_ptr();

    for (i = 0; i < slen && o + 1 < max_len; i++) {
        b = src[i];
        if (b >= 0x80u) {
            u16 di = (u16)((b - 0x80u) * 2u);
            dst[o++] = (char)dte[di];
            if (o + 1 < max_len && dte[di + 1] != 0) {
                dst[o++] = (char)dte[di + 1];
            }
        } else {
            dst[o++] = (char)b;
        }
    }
    dst[o] = 0;
}

void story_get_speaker(u8 sp_id, char *dst, u16 max_len) {
    if (sp_id == 0xFFu || sp_id >= SNES_SPEAKER_COUNT) {
        if (max_len > 0) dst[0] = 0;
        return;
    }
    copy_cstr_limit(snes_speakers_ptr() + (u16)(sp_id * SNES_SPEAKER_STRIDE), dst, max_len);
}

void story_get_choice(u8 choice_base, u8 idx, char *dst, u16 max_len) {
    const u8 *ctab = snes_choice_table_ptr();
    u16 pos = (u16)(choice_base + idx);
    u16 sid;
    if (pos >= SNES_CHOICE_ENTRY_COUNT) {
        if (max_len > 0) dst[0] = 0;
        return;
    }
    sid = rd_u16_le(ctab + (u16)(pos * 2u));
    story_unpack_str(sid, dst, max_len);
}
