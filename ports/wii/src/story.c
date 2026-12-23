#include "story.h"
#include "wii_fs.h"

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
} WiiStoryHeader;

int story_load(WiiStory *s, int locale) {
    const char *path = (locale == MNADV_LOCALE_ZH) ? "/DATA/STORY_ZH.BIN" : "/DATA/STORY_JA.BIN";
    WiiFile f;
    if (wii_fs_open(&f, path) != 0) {
        return -1;
    }

    WiiStoryHeader hdr;
    if (wii_fs_read(&f, &hdr, sizeof(hdr)) != (int)sizeof(hdr) ||
        memcmp(hdr.magic, "MC2G", 4) != 0 || hdr.version != 1) {
        wii_fs_close(&f);
        return -1;
    }

    uint32_t nodes_bytes = hdr.node_count * (uint32_t)sizeof(WiiStoryNode);
    uint32_t pool_bytes = (hdr.cp_count ? hdr.cp_count : 1u) * (uint32_t)sizeof(uint32_t);
    WiiStoryNode *nodes = (WiiStoryNode *)memalign(32, (nodes_bytes + 31u) & ~31u);
    uint32_t *pool = (uint32_t *)memalign(32, (pool_bytes + 31u) & ~31u);
    if (!nodes || !pool) {
        free(nodes);
        free(pool);
        wii_fs_close(&f);
        return -1;
    }

    if (wii_fs_read(&f, nodes, nodes_bytes) != (int)nodes_bytes ||
        (hdr.cp_count > 0 && wii_fs_read(&f, pool, hdr.cp_count * 4u) != (int)(hdr.cp_count * 4u))) {
        free(nodes);
        free(pool);
        wii_fs_close(&f);
        return -1;
    }
    wii_fs_close(&f);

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

void story_free(WiiStory *s) {
    if (s->nodes) free(s->nodes);
    if (s->cp_pool) free(s->cp_pool);
    memset(s, 0, sizeof(*s));
}

const WiiStoryNode *story_node(const WiiStory *s, uint32_t node_id) {
    if (!s->loaded || node_id >= s->node_count) return NULL;
    return &s->nodes[node_id];
}

const uint32_t *story_str(const WiiStory *s, uint32_t off) {
    if (!s->loaded || off >= s->cp_count) return NULL;
    return &s->cp_pool[off];
}

bool story_is_terminal(const WiiStoryNode *n) {
    return n && ((n->flags & 1) != 0);
}
