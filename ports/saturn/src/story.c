#include "story.h"
#include "cdio.h"

#include <string.h>

/* Fixed Low Work RAM arena (1 MiB at 0x00200000..0x002FFFFF).
 * Story data sits at 0x00200000..0x00290FFF (580 KiB). */
#define SAT_STORY_ADDR  ((uint8_t *)0x00200000u)
#define SAT_STORY_BYTES (580u * 1024u)

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t version;
    uint32_t node_count;
    uint32_t bg_count;
    uint32_t char_count;
    uint32_t bgm_count;
    uint32_t idx_count;
} SatStoryHeader;

int story_load(SatStory *s, int locale) {
    const char *name = (locale == MNADV_LOCALE_ZH) ? "STORYZH.BIN" : "STORYJA.BIN";
    uint32_t sz = 0;
    if (sat_cd_read_all(name, SAT_STORY_ADDR, SAT_STORY_BYTES, &sz) != 0) {
        return -1;
    }
    if (sz < sizeof(SatStoryHeader)) {
        return -1;
    }

    SatStoryHeader hdr;
    memcpy(&hdr, SAT_STORY_ADDR, sizeof(hdr));
    if (memcmp(hdr.magic, "MC2S", 4) != 0 || hdr.version != 1) {
        return -1;
    }

    uint32_t nodes_off = (uint32_t)sizeof(SatStoryHeader);
    uint32_t nodes_sz = hdr.node_count * (uint32_t)sizeof(SatStoryNode);
    uint32_t pool_off = nodes_off + nodes_sz;
    uint32_t pool_sz = hdr.idx_count * (uint32_t)sizeof(uint16_t);
    if (pool_off + pool_sz > sz) {
        return -1;
    }

    s->loaded = 1;
    s->locale = locale;
    s->node_count = hdr.node_count;
    s->bg_count = hdr.bg_count;
    s->char_count = hdr.char_count;
    s->bgm_count = hdr.bgm_count;
    s->idx_count = hdr.idx_count;
    s->nodes = (SatStoryNode *)(SAT_STORY_ADDR + nodes_off);
    s->glyph_pool = (uint16_t *)(SAT_STORY_ADDR + pool_off);
    return 0;
}

void story_free(SatStory *s) {
    memset(s, 0, sizeof(*s));
}

const SatStoryNode *story_node(const SatStory *s, uint32_t node_id) {
    if (!s->loaded || node_id >= s->node_count) return NULL;
    return &s->nodes[node_id];
}

const uint16_t *story_str(const SatStory *s, uint32_t off) {
    if (!s->loaded || off >= s->idx_count) return NULL;
    return &s->glyph_pool[off];
}

bool story_is_terminal(const SatStoryNode *n) {
    return n && ((n->flags & 1) != 0);
}
