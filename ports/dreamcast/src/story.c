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
} DcStoryHeader;

int story_load(DcStory *s, int locale) {
    const char *path = (locale == MNADV_LOCALE_ZH) ? "/cd/STORY_ZH.BIN" : "/cd/STORY_JA.BIN";
    FILE *f = fopen(path, "rb");
    if (!f) {
        printf("story_load: failed to open %s\n", path);
        return -1;
    }

    DcStoryHeader hdr;
    if (fread(&hdr, sizeof(hdr), 1, f) != 1 || memcmp(hdr.magic, "MC2D", 4) != 0 || hdr.version != 1) {
        printf("story_load: invalid header in %s\n", path);
        fclose(f);
        return -1;
    }

    DcStoryNode *nodes = (DcStoryNode *)malloc((size_t)hdr.node_count * sizeof(DcStoryNode));
    uint32_t *pool = (uint32_t *)malloc((size_t)(hdr.cp_count ? hdr.cp_count : 1) * sizeof(uint32_t));
    if (!nodes || !pool) {
        free(nodes);
        free(pool);
        fclose(f);
        return -1;
    }

    if (fread(nodes, sizeof(DcStoryNode), hdr.node_count, f) != hdr.node_count ||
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
    printf("story_load: loaded %s (%lu nodes, %lu cps)\n",
           path, (unsigned long)s->node_count, (unsigned long)s->cp_count);
    return 0;
}

void story_free(DcStory *s) {
    if (s->nodes) free(s->nodes);
    if (s->cp_pool) free(s->cp_pool);
    memset(s, 0, sizeof(*s));
}

const DcStoryNode *story_node(const DcStory *s, uint32_t node_id) {
    if (!s->loaded || node_id >= s->node_count) return NULL;
    return &s->nodes[node_id];
}

const uint32_t *story_str(const DcStory *s, uint32_t off) {
    if (!s->loaded || off >= s->cp_count) return NULL;
    return &s->cp_pool[off];
}

bool story_is_terminal(const DcStoryNode *n) {
    return n && ((n->flags & 1) != 0);
}
