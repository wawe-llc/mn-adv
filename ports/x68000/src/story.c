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
    uint32_t idx_count;
} MnadvStoryHeader;

int story_load(MnadvStory *s, int locale) {
    const char *path = (locale == MNADV_LOCALE_ZH)
        ? "DATA\\STORY_ZH.BIN"
        : "DATA\\STORY_JA.BIN";

    FILE *f = fopen(path, "rb");
    if (!f) return -2;

    MnadvStoryHeader hdr;
    if (fread(&hdr, sizeof(hdr), 1, f) != 1 ||
        memcmp(hdr.magic, "MC2S", 4) != 0 ||
        hdr.version != 1) {
        fclose(f);
        return -3;
    }

    uint32_t req_nodes = hdr.node_count ? hdr.node_count : 1u;
    uint32_t req_pool  = hdr.idx_count ? hdr.idx_count : 1u;

    MnadvStoryNode *nodes = s->nodes;
    uint32_t nodes_cap = s->nodes_cap;
    if (!nodes || nodes_cap < req_nodes) {
        if (nodes) { free(nodes); s->nodes = NULL; s->nodes_cap = 0; }
        nodes = (MnadvStoryNode *)malloc((size_t)req_nodes * sizeof(MnadvStoryNode));
        nodes_cap = nodes ? req_nodes : 0;
    }

    uint16_t *pool = s->glyph_pool;
    uint32_t pool_cap = s->pool_cap;
    if (!pool || pool_cap < req_pool) {
        if (pool) { free(pool); s->glyph_pool = NULL; s->pool_cap = 0; }
        pool = (uint16_t *)malloc((size_t)req_pool * sizeof(uint16_t));
        pool_cap = pool ? req_pool : 0;
    }

    if (!nodes || !pool) {
        s->nodes = nodes;
        s->nodes_cap = nodes_cap;
        s->glyph_pool = pool;
        s->pool_cap = pool_cap;
        s->loaded = 0;
        fclose(f);
        return -4;
    }

    if (hdr.node_count > 0 &&
        fread(nodes, sizeof(MnadvStoryNode), hdr.node_count, f) != hdr.node_count) {
        s->nodes = nodes; s->nodes_cap = nodes_cap;
        s->glyph_pool = pool; s->pool_cap = pool_cap;
        s->loaded = 0;
        fclose(f);
        return -5;
    }
    if (hdr.idx_count > 0 &&
        fread(pool, sizeof(uint16_t), hdr.idx_count, f) != hdr.idx_count) {
        s->nodes = nodes; s->nodes_cap = nodes_cap;
        s->glyph_pool = pool; s->pool_cap = pool_cap;
        s->loaded = 0;
        fclose(f);
        return -6;
    }

    fclose(f);
    s->loaded = 1;
    s->locale = locale;
    s->node_count = hdr.node_count;
    s->bg_count = hdr.bg_count;
    s->char_count = hdr.char_count;
    s->bgm_count = hdr.bgm_count;
    s->idx_count = hdr.idx_count;
    s->nodes_cap = nodes_cap;
    s->pool_cap = pool_cap;
    s->nodes = nodes;
    s->glyph_pool = pool;
    return 0;
}

void story_free(MnadvStory *s) {
    if (s->nodes) free(s->nodes);
    if (s->glyph_pool) free(s->glyph_pool);
    memset(s, 0, sizeof(*s));
}

const MnadvStoryNode *story_node(const MnadvStory *s, uint32_t node_id) {
    if (!s->loaded || node_id >= s->node_count) return NULL;
    return &s->nodes[node_id];
}

const uint16_t *story_str(const MnadvStory *s, uint32_t off) {
    if (!s->loaded || off >= s->idx_count) return NULL;
    return &s->glyph_pool[off];
}

bool story_is_terminal(const MnadvStoryNode *n) {
    return n && ((n->flags & 1u) != 0);
}
