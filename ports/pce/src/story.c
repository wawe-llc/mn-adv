#include "story.h"

static unsigned int rd_u16(const unsigned char *p) {
    return (unsigned int)p[0] | ((unsigned int)p[1] << 8);
}

static void copy_cstr(const unsigned char *src, char *dst, unsigned int max_len) {
    unsigned int i = 0;
    while (src[i] != 0 && i + 1u < max_len) {
        dst[i] = (char)src[i];
        i++;
    }
    dst[i] = 0;
}

void story_get_node(unsigned int node_id, PceNode *out) {
    unsigned char bank;
    unsigned int idx;
    const unsigned char *rec;
    unsigned char i;

    if (node_id >= PCE_NODE_COUNT) node_id = 0;
    bank = (unsigned char)(PCE_NODE_BANK_BASE + (node_id / PCE_NODES_PER_BANK));
    idx = node_id % PCE_NODES_PER_BANK;
    pce_set_bank(bank);
    rec = PCE_BANK_WINDOW + (idx * 16u);

    out->bg_id = rec[0];
    out->bgm_id = rec[1];
    out->sp_id = rec[2];
    out->choice_count = rec[3];
    out->flags = rec[4];
    out->choice_base = rec[5];
    out->tx_id = rd_u16(rec + 6);
    for (i = 0; i < 4; i++) {
        out->edges[i] = rd_u16(rec + 8 + i * 2);
    }
}

static unsigned char g_raw_buf[256];
static unsigned char g_dte_buf[256];

void story_unpack_str(unsigned int str_id, char *dst, unsigned int max_len) {
    unsigned char bank;
    unsigned int off;
    unsigned int slen;
    const unsigned char *meta;
    unsigned int i;
    unsigned int o = 0;
    unsigned char b;

    if (max_len == 0) return;
    if (str_id >= PCE_STR_COUNT) { dst[0] = 0; return; }

    /* Meta bank holds DTE table (256 B) at +0, str entries (6 B * N) after header */
    pce_set_bank(PCE_META_BANK);
    for (i = 0; i < 256u; i++) g_dte_buf[i] = PCE_BANK_WINDOW[i];
    meta = PCE_BANK_WINDOW + 256u + (str_id * 6u);
    bank = meta[0];
    off = rd_u16(meta + 2);
    slen = rd_u16(meta + 4);
    if (slen > 255u) slen = 255u;

    pce_set_bank(bank);
    for (i = 0; i < slen; i++) g_raw_buf[i] = PCE_BANK_WINDOW[off + i];

    for (i = 0; i < slen && o + 1u < max_len; i++) {
        b = g_raw_buf[i];
        if (b >= 0x80u) {
            unsigned int di = (unsigned int)(b - 0x80u) * 2u;
            dst[o++] = (char)g_dte_buf[di];
            if (o + 1u < max_len && g_dte_buf[di + 1u] != 0) {
                dst[o++] = (char)g_dte_buf[di + 1u];
            }
        } else {
            dst[o++] = (char)b;
        }
    }
    dst[o] = 0;
}

void story_get_speaker(unsigned char sp_id, char *dst, unsigned int max_len) {
    if (sp_id == 0xFFu || sp_id >= PCE_SPEAKER_COUNT) {
        if (max_len > 0) dst[0] = 0;
        return;
    }
    pce_set_bank(PCE_TEXT_META_BANK);
    copy_cstr(PCE_BANK_WINDOW + (unsigned int)sp_id * PCE_SPEAKER_STRIDE, dst, max_len);
}

void story_get_scene(unsigned char bg_id, char *dst, unsigned int max_len) {
    unsigned int base = (unsigned int)PCE_SPEAKER_COUNT * PCE_SPEAKER_STRIDE;
    if (bg_id >= PCE_SCENE_COUNT) {
        if (max_len > 0) dst[0] = 0;
        return;
    }
    pce_set_bank(PCE_TEXT_META_BANK);
    copy_cstr(PCE_BANK_WINDOW + base + (unsigned int)bg_id * PCE_SCENE_STRIDE, dst, max_len);
}

void story_get_choice(unsigned char choice_base, unsigned char idx, char *dst, unsigned int max_len) {
    unsigned int base = (unsigned int)PCE_SPEAKER_COUNT * PCE_SPEAKER_STRIDE +
                        (unsigned int)PCE_SCENE_COUNT * PCE_SCENE_STRIDE;
    unsigned int pos = (unsigned int)choice_base + idx;
    unsigned int sid;
    if (pos >= PCE_CHOICE_ENTRY_COUNT) {
        if (max_len > 0) dst[0] = 0;
        return;
    }
    pce_set_bank(PCE_TEXT_META_BANK);
    sid = rd_u16(PCE_BANK_WINDOW + base + pos * 2u);
    story_unpack_str(sid, dst, max_len);
}
