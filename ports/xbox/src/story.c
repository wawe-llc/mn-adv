#include "story.h"

#include <stdlib.h>
#include <string.h>

static uint16_t rd_le16(const uint8_t *p) {
    return (uint16_t)p[0] | ((uint16_t)p[1] << 8);
}

static uint32_t rd_le32(const uint8_t *p) {
    return (uint32_t)p[0] | ((uint32_t)p[1] << 8) |
           ((uint32_t)p[2] << 16) | ((uint32_t)p[3] << 24);
}

FILE *xbox_open_data(const char *rel_path) {
    char path[160];
    char norm[128];
    size_t i = 0;
    while (rel_path[i] && i + 1 < sizeof(norm)) {
        norm[i] = (rel_path[i] == '/') ? '\\' : rel_path[i];
        i++;
    }
    norm[i] = '\0';

    snprintf(path, sizeof(path), "D:\\DATA\\%s", norm);
    FILE *fp = fopen(path, "rb");
    if (fp) return fp;
    snprintf(path, sizeof(path), "DATA\\%s", norm);
    return fopen(path, "rb");
}

int story_load(XboxStory *s, int locale) {
    const char *rel = (locale == MNADV_LOCALE_ZH) ? "STORY_ZH.BIN" : "STORY_JA.BIN";
    FILE *fp = xbox_open_data(rel);
    if (!fp) return -1;

    uint8_t hdr[28];
    if (fread(hdr, 1, sizeof(hdr), fp) != sizeof(hdr) ||
        memcmp(hdr, "MNAV", 4) != 0 || rd_le32(hdr + 4) != 1u) {
        fclose(fp);
        return -1;
    }

    uint32_t node_count = rd_le32(hdr + 8);
    uint32_t bg_count = rd_le32(hdr + 12);
    uint32_t char_count = rd_le32(hdr + 16);
    uint32_t bgm_count = rd_le32(hdr + 20);
    uint32_t cp_count = rd_le32(hdr + 24);

    XboxStoryNode *nodes = (XboxStoryNode *)calloc(node_count ? node_count : 1u, sizeof(XboxStoryNode));
    uint32_t *pool = (uint32_t *)calloc(cp_count ? cp_count : 1u, sizeof(uint32_t));
    if (!nodes || !pool) {
        free(nodes);
        free(pool);
        fclose(fp);
        return -1;
    }

    uint8_t rec[88];
    for (uint32_t i = 0; i < node_count; i++) {
        if (fread(rec, 1, sizeof(rec), fp) != sizeof(rec)) {
            free(nodes);
            free(pool);
            fclose(fp);
            return -1;
        }
        XboxStoryNode *n = &nodes[i];
        n->bg_id = (int16_t)rd_le16(rec + 0);
        n->bgm_id = (int16_t)rd_le16(rec + 2);
        n->actor_count = rec[4];
        n->choice_count = rec[5];
        n->flags = rec[6];
        n->reserved = rec[7];
        for (int a = 0; a < MNADV_MAX_ACTORS; a++) {
            const uint8_t *ap = rec + 8 + a * 8;
            n->actors[a].char_id = (int16_t)rd_le16(ap + 0);
            n->actors[a].center_x_px = (int16_t)rd_le16(ap + 2);
            n->actors[a].bottom_y_px = (int16_t)rd_le16(ap + 4);
            n->actors[a].flags = ap[6];
            n->actors[a].scale_pct = ap[7];
        }
        for (int c = 0; c < MNADV_MAX_CHOICES; c++) {
            n->edges[c] = rd_le16(rec + 32 + c * 2);
        }
        n->speaker_off = rd_le32(rec + 40);
        n->speaker_len = rd_le32(rec + 44);
        n->text_off = rd_le32(rec + 48);
        n->text_len = rd_le32(rec + 52);
        for (int c = 0; c < MNADV_MAX_CHOICES; c++) {
            n->choice_off[c] = rd_le32(rec + 56 + c * 4);
            n->choice_len[c] = rd_le32(rec + 72 + c * 4);
        }
    }

    if (cp_count > 0) {
        if (fread(pool, sizeof(uint32_t), cp_count, fp) != cp_count) {
            free(nodes);
            free(pool);
            fclose(fp);
            return -1;
        }
    }
    fclose(fp);

    story_free(s);
    s->loaded = 1;
    s->locale = locale;
    s->node_count = node_count;
    s->bg_count = bg_count;
    s->char_count = char_count;
    s->bgm_count = bgm_count;
    s->cp_count = cp_count;
    s->nodes = nodes;
    s->cp_pool = pool;
    return 0;
}

void story_free(XboxStory *s) {
    if (s->nodes) free(s->nodes);
    if (s->cp_pool) free(s->cp_pool);
    memset(s, 0, sizeof(*s));
}

const XboxStoryNode *story_node(const XboxStory *s, uint32_t node_id) {
    if (!s->loaded || node_id >= s->node_count) return NULL;
    return &s->nodes[node_id];
}

const uint32_t *story_str(const XboxStory *s, uint32_t off) {
    if (!s->loaded || off >= s->cp_count) return NULL;
    return &s->cp_pool[off];
}

bool story_is_terminal(const XboxStoryNode *n) {
    return n && ((n->flags & 1u) != 0);
}
