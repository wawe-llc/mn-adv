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
} Ds3StoryHeader;

int story_load(Ds3Story *s, int locale) {
    const char *path = (locale == MNADV_LOCALE_ZH)
        ? "romfs:/DATA/STORY_ZH.BIN"
        : "romfs:/DATA/STORY_JA.BIN";
    FILE *fp = fopen(path, "rb");
    if (!fp) return -1;

    Ds3StoryHeader hdr;
    if (fread(&hdr, 1, sizeof(hdr), fp) != sizeof(hdr) ||
        memcmp(hdr.magic, "MC23", 4) != 0 || hdr.version != 1) {
        fclose(fp);
        return -1;
    }

    size_t nodes_sz = (size_t)hdr.node_count * sizeof(Ds3StoryNode);
    size_t pool_sz = (size_t)(hdr.cp_count ? hdr.cp_count : 1u) * sizeof(uint32_t);
    Ds3StoryNode *nodes = (Ds3StoryNode *)malloc(nodes_sz);
    uint32_t *pool = (uint32_t *)malloc(pool_sz);
    if (!nodes || !pool) {
        free(nodes);
        free(pool);
        fclose(fp);
        return -1;
    }
    if (fread(nodes, 1, nodes_sz, fp) != nodes_sz ||
        (hdr.cp_count > 0 && fread(pool, 1, hdr.cp_count * 4u, fp) != hdr.cp_count * 4u)) {
        free(nodes);
        free(pool);
        fclose(fp);
        return -1;
    }
    fclose(fp);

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

void story_free(Ds3Story *s) {
    if (s->nodes) free(s->nodes);
    if (s->cp_pool) free(s->cp_pool);
    memset(s, 0, sizeof(*s));
}

const Ds3StoryNode *story_node(const Ds3Story *s, uint32_t node_id) {
    if (!s->loaded || node_id >= s->node_count) return NULL;
    return &s->nodes[node_id];
}

const uint32_t *story_str(const Ds3Story *s, uint32_t off) {
    if (!s->loaded || off >= s->cp_count) return NULL;
    return &s->cp_pool[off];
}

bool story_is_terminal(const Ds3StoryNode *n) {
    return n && ((n->flags & 1) != 0);
}
