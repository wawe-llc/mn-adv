#include "story.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t version;
    uint32_t node_count;
    uint32_t bg_count;
    uint32_t char_count;
    uint32_t bgm_count;
    uint32_t cp_count;
} NdsStoryHeader;

int story_load(NdsStory *s, int locale) {
    const char *path = (locale == MNADV_LOCALE_ZH)
        ? "nitro:/STORY_ZH.BIN"
        : "nitro:/STORY_JA.BIN";
    FILE *f = fopen(path, "rb");
    if (!f) {
        return -1;
    }

    NdsStoryHeader hdr;
    if (fread(&hdr, sizeof(hdr), 1, f) != 1 ||
        memcmp(hdr.magic, "MC2N", 4) != 0 ||
        hdr.version != 1) {
        fclose(f);
        return -1;
    }

    NdsStoryNode *nodes = (NdsStoryNode *)malloc((size_t)hdr.node_count * sizeof(NdsStoryNode));
    uint32_t *pool = (uint32_t *)malloc((size_t)(hdr.cp_count ? hdr.cp_count : 1) * sizeof(uint32_t));
    if (!nodes || !pool) {
        free(nodes);
        free(pool);
        fclose(f);
        return -1;
    }

    if (fread(nodes, sizeof(NdsStoryNode), hdr.node_count, f) != hdr.node_count ||
        (hdr.cp_count > 0 && fread(pool, sizeof(uint32_t), hdr.cp_count, f) != hdr.cp_count)) {
        free(nodes);
        free(pool);
        fclose(f);
        return -1;
    }
    fclose(f);

    story_free(s);
    s->loaded = 1;
    s->locale = locale;
    s->node_count = hdr.node_count;
    s->bg_count = hdr.bg_count;
    s->char_count = hdr.char_count;
    s->bgm_count = hdr.bgm_count;
    s->cp_count = hdr.cp_count;
    s->nodes = nodes;
    s->cp_pool = pool;
    return 0;
}

void story_free(NdsStory *s) {
    if (s->nodes) free(s->nodes);
    if (s->cp_pool) free(s->cp_pool);
    memset(s, 0, sizeof(*s));
}

const NdsStoryNode *story_node(const NdsStory *s, uint32_t node_id) {
    if (!s->loaded || node_id >= s->node_count) return NULL;
    return &s->nodes[node_id];
}

const uint32_t *story_str(const NdsStory *s, uint32_t off) {
    if (!s->loaded || off >= s->cp_count) return NULL;
    return &s->cp_pool[off];
}

bool story_is_terminal(const NdsStoryNode *n) {
    return n && ((n->flags & 1) != 0);
}
