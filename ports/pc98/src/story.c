#include "story.h"

#include <string.h>

static u16 rd_le16(const u8 *p) {
    return (u16)p[0] | ((u16)p[1] << 8);
}

static u32 rd_le32(const u8 *p) {
    return (u32)p[0] | ((u32)p[1] << 8) | ((u32)p[2] << 16) | ((u32)p[3] << 24);
}

FILE *pc98_open_data(const char *rel_path) {
    char path[96];
    char norm[64];
    unsigned int i = 0;
    while (rel_path[i] && i + 1 < sizeof(norm)) {
        norm[i] = (rel_path[i] == '/') ? '\\' : rel_path[i];
        i++;
    }
    norm[i] = 0;
    sprintf(path, "DATA\\%s", norm);
    return fopen(path, "rb");
}

void story_close(Pc98Story *s) {
    if (s->fp) fclose(s->fp);
    memset(s, 0, sizeof(*s));
}

int story_load(Pc98Story *s, int locale) {
    const char *rel = (locale == MNADV_LOCALE_ZH) ? "STORY_ZH.BIN" : "STORY_JA.BIN";
    FILE *fp = pc98_open_data(rel);
    u8 hdr[28];
    if (!fp) return -1;
    if (fread(hdr, 1, sizeof(hdr), fp) != sizeof(hdr) ||
        memcmp(hdr, "MNAV", 4) != 0 || rd_le32(hdr + 4) != 1UL) {
        fclose(fp);
        return -1;
    }
    story_close(s);
    s->loaded = 1;
    s->locale = locale;
    s->fp = fp;
    s->node_count = rd_le32(hdr + 8);
    s->cp_count = rd_le32(hdr + 24);
    s->pool_base_off = 28UL + s->node_count * 88UL;
    return 0;
}

int story_read_node(Pc98Story *s, u32 node_id, Pc98StoryNode *out) {
    u8 rec[88];
    int c;
    if (!s->loaded || !s->fp || node_id >= s->node_count) return -1;
    if (fseek(s->fp, (long)(28UL + node_id * 88UL), SEEK_SET) != 0) return -1;
    if (fread(rec, 1, sizeof(rec), s->fp) != sizeof(rec)) return -1;

    out->bg_id = (s16)rd_le16(rec + 0);
    out->bgm_id = (s16)rd_le16(rec + 2);
    out->actor_count = rec[4];
    out->choice_count = rec[5];
    out->flags = rec[6];
    for (c = 0; c < MNADV_MAX_CHOICES; c++) {
        out->edges[c] = rd_le16(rec + 32 + c * 2);
    }
    out->speaker_off = rd_le32(rec + 40);
    out->speaker_len = rd_le32(rec + 44);
    out->text_off = rd_le32(rec + 48);
    out->text_len = rd_le32(rec + 52);
    for (c = 0; c < MNADV_MAX_CHOICES; c++) {
        out->choice_off[c] = rd_le32(rec + 56 + c * 4);
        out->choice_len[c] = rd_le32(rec + 72 + c * 4);
    }
    return 0;
}

u32 story_read_str(Pc98Story *s, u32 off, u32 len, u32 *dst, u32 max_len) {
    u32 n = len;
    u32 i;
    u8 b[4];
    if (!s->loaded || !s->fp || max_len == 0) return 0;
    if (n > max_len) n = max_len;
    if (off + n > s->cp_count) n = (off < s->cp_count) ? (s->cp_count - off) : 0;
    if (n == 0) return 0;
    if (fseek(s->fp, (long)(s->pool_base_off + off * 4UL), SEEK_SET) != 0) return 0;
    for (i = 0; i < n; i++) {
        if (fread(b, 1, 4, s->fp) != 4) return i;
        dst[i] = rd_le32(b);
    }
    return n;
}
