#include "story.h"
#include "pack.h"

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t version;
    uint32_t node_count;
    uint32_t bg_count;
    uint32_t char_count;
    uint32_t bgm_count;
    uint32_t cp_count;
} GbaStoryHeader;

int story_load(GbaStory *s, int locale) {
    uint32_t id = (locale == MNADV_LOCALE_ZH) ? PACK_ID_STORY_ZH : PACK_ID_STORY_JA;
    uint32_t sz = 0;
    const uint8_t *blob = (const uint8_t *)pack_find(id, &sz);
    if (!blob || sz < sizeof(GbaStoryHeader)) return -1;

    const GbaStoryHeader *hdr = (const GbaStoryHeader *)blob;
    if (hdr->magic[0] != 'M' || hdr->magic[1] != 'C' ||
        hdr->magic[2] != '2' || hdr->magic[3] != 'S' || hdr->version != 1) {
        return -1;
    }

    const uint8_t *nodes_ptr = blob + sizeof(GbaStoryHeader);
    const uint8_t *pool_ptr = nodes_ptr + hdr->node_count * sizeof(GbaStoryNode);

    s->loaded = 1;
    s->locale = locale;
    s->node_count = hdr->node_count;
    s->bg_count = hdr->bg_count;
    s->char_count = hdr->char_count;
    s->bgm_count = hdr->bgm_count;
    s->cp_count = hdr->cp_count;
    s->nodes = (const GbaStoryNode *)nodes_ptr;
    s->cp_pool = (const uint16_t *)pool_ptr;
    return 0;
}

const GbaStoryNode *story_node(const GbaStory *s, uint32_t node_id) {
    if (!s->loaded || node_id >= s->node_count) return 0;
    return &s->nodes[node_id];
}

const uint16_t *story_str(const GbaStory *s, uint32_t off) {
    if (!s->loaded || off >= s->cp_count) return 0;
    return &s->cp_pool[off];
}

bool story_is_terminal(const GbaStoryNode *n) {
    return n && ((n->flags & 1u) != 0);
}
