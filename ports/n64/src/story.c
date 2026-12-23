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
    uint32_t glyph_count;
} N64StoryHeader;

int story_load(N64Story *s, int locale) {
    const char *path = (locale == MNADV_LOCALE_ZH) ? "rom:/story_zh.bin" : "rom:/story_ja.bin";
    FILE *f = fopen(path, "rb");
    if (!f) return -1;

    N64StoryHeader hdr;
    if (fread(&hdr, sizeof(hdr), 1, f) != 1 || memcmp(hdr.magic, "MC2N", 4) != 0 || hdr.version != 1) {
        fclose(f);
        return -1;
    }

    /* Free previous locale before allocating new one to stay strictly within 4 MiB RDRAM. */
    story_free(s);

    N64StoryNode *nodes = (N64StoryNode *)malloc((size_t)hdr.node_count * sizeof(N64StoryNode));
    uint16_t *pool = (uint16_t *)malloc((size_t)(hdr.glyph_count ? hdr.glyph_count : 1) * sizeof(uint16_t));
    if (!nodes || !pool) {
        free(nodes);
        free(pool);
        fclose(f);
        return -1;
    }

    if (fread(nodes, sizeof(N64StoryNode), hdr.node_count, f) != hdr.node_count ||
        (hdr.glyph_count > 0 && fread(pool, sizeof(uint16_t), hdr.glyph_count, f) != hdr.glyph_count)) {
        free(nodes);
        free(pool);
        fclose(f);
        return -1;
    }
    fclose(f);

    s->loaded = 1;
    s->locale = locale;
    s->node_count = hdr.node_count;
    s->bg_count = hdr.bg_count;
    s->char_count = hdr.char_count;
    s->bgm_count = hdr.bgm_count;
    s->glyph_count = hdr.glyph_count;
    s->nodes = nodes;
    s->glyph_pool = pool;
    return 0;
}

void story_free(N64Story *s) {
    if (s->nodes) free(s->nodes);
    if (s->glyph_pool) free(s->glyph_pool);
    memset(s, 0, sizeof(*s));
}

const N64StoryNode *story_node(const N64Story *s, uint32_t node_id) {
    if (!s->loaded || node_id >= s->node_count) return NULL;
    return &s->nodes[node_id];
}

const uint16_t *story_str(const N64Story *s, uint32_t off) {
    if (!s->loaded || off >= s->glyph_count) return NULL;
    return &s->glyph_pool[off];
}

bool story_is_terminal(const N64StoryNode *n) {
    return n && ((n->flags & 1u) != 0);
}
