#include "story.h"
#include "gc_dvd.h"
#include <malloc.h>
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
} GcStoryHeader;

int story_load(GcStory *s, int locale) {
    const char *path = (locale == MNADV_LOCALE_ZH) ? "/DATA/STORY_ZH.BIN" : "/DATA/STORY_JA.BIN";
    GcFile f;
    if (gc_dvd_open(&f, path) != 0) {
        return -1;
    }

    GcStoryHeader hdr;
    if (gc_dvd_read(&f, &hdr, sizeof(hdr)) != (int)sizeof(hdr) ||
        memcmp(hdr.magic, "MC2G", 4) != 0 || hdr.version != 1) {
        printf("story_load: invalid header in %s\n", path);
        gc_dvd_close(&f);
        return -1;
    }

    uint32_t nodes_bytes = hdr.node_count * (uint32_t)sizeof(GcStoryNode);
    uint32_t pool_bytes = (hdr.cp_count ? hdr.cp_count : 1u) * (uint32_t)sizeof(uint32_t);
    GcStoryNode *nodes = (GcStoryNode *)memalign(32, (nodes_bytes + 31u) & ~31u);
    uint32_t *pool = (uint32_t *)memalign(32, (pool_bytes + 31u) & ~31u);
    if (!nodes || !pool) {
        free(nodes);
        free(pool);
        gc_dvd_close(&f);
        return -1;
    }

    if (gc_dvd_read(&f, nodes, nodes_bytes) != (int)nodes_bytes ||
        (hdr.cp_count > 0 && gc_dvd_read(&f, pool, hdr.cp_count * 4u) != (int)(hdr.cp_count * 4u))) {
        free(nodes);
        free(pool);
        gc_dvd_close(&f);
        return -1;
    }
    gc_dvd_close(&f);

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
    printf("story_load: loaded %s (%lu nodes, %lu cps)\n",
           path, (unsigned long)s->node_count, (unsigned long)s->cp_count);
    return 0;
}

void story_free(GcStory *s) {
    if (s->nodes) free(s->nodes);
    if (s->cp_pool) free(s->cp_pool);
    memset(s, 0, sizeof(*s));
}

const GcStoryNode *story_node(const GcStory *s, uint32_t node_id) {
    if (!s->loaded || node_id >= s->node_count) return NULL;
    return &s->nodes[node_id];
}

const uint32_t *story_str(const GcStory *s, uint32_t off) {
    if (!s->loaded || off >= s->cp_count) return NULL;
    return &s->cp_pool[off];
}

bool story_is_terminal(const GcStoryNode *n) {
    return n && ((n->flags & 1) != 0);
}
