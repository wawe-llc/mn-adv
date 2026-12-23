#include "story.h"
#include "cdio.h"
#include <string.h>

#define MAX_STORY_NODES  3600u
#define MAX_GLYPH_POOL   155000u

static PcfxStoryNode g_nodes[MAX_STORY_NODES];
static uint16_t g_glyph_pool[MAX_GLYPH_POOL];

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t version;
    uint32_t node_count;
    uint32_t bg_count;
    uint32_t char_count;
    uint32_t bgm_count;
    uint32_t idx_count;
} PcfxStoryHeader;

int story_load(PcfxStory *s, int locale) {
    uint32_t entry = (locale == MNADV_LOCALE_ZH) ? PCFX_ENTRY_STORY_ZH : PCFX_ENTRY_STORY_JA;
    uint32_t base_lba = 0, byte_size = 0;
    if (cdio_entry_loc(entry, &base_lba, &byte_size) != 0) {
        return -1;
    }
    if (byte_size < sizeof(PcfxStoryHeader)) {
        return -1;
    }

    uint8_t *scratch = cdio_scratch();
    if (cdio_read_sectors(base_lba, scratch, 1) != 0) {
        return -1;
    }

    PcfxStoryHeader hdr;
    memcpy(&hdr, scratch, sizeof(hdr));
    if (memcmp(hdr.magic, "MC2S", 4) != 0 || hdr.version != 1) {
        return -1;
    }
    if (hdr.node_count > MAX_STORY_NODES || hdr.idx_count > MAX_GLYPH_POOL) {
        return -1;
    }

    uint32_t nodes_sz = hdr.node_count * (uint32_t)sizeof(PcfxStoryNode);
    uint32_t pool_sz = hdr.idx_count * (uint32_t)sizeof(uint16_t);
    uint32_t total_sz = (uint32_t)sizeof(hdr) + nodes_sz + pool_sz;
    if (total_sz > byte_size) {
        return -1;
    }

    uint32_t total_secs = (total_sz + 2047u) / 2048u;
    uint32_t secs_done = 0;
    uint32_t byte_cursor = 0;
    uint8_t *dst_nodes = (uint8_t *)g_nodes;
    uint8_t *dst_pool = (uint8_t *)g_glyph_pool;

    while (secs_done < total_secs) {
        uint32_t chunk = total_secs - secs_done;
        if (chunk > 64u) chunk = 64u;
        if (cdio_read_sectors(base_lba + secs_done, scratch, chunk) != 0) {
            s->loaded = 0;
            return -1;
        }
        uint32_t chunk_bytes = chunk * 2048u;
        for (uint32_t i = 0; i < chunk_bytes; i++) {
            uint32_t gpos = byte_cursor + i;
            if (gpos >= sizeof(hdr) && gpos < sizeof(hdr) + nodes_sz) {
                dst_nodes[gpos - sizeof(hdr)] = scratch[i];
            } else if (gpos >= sizeof(hdr) + nodes_sz && gpos < total_sz) {
                dst_pool[gpos - sizeof(hdr) - nodes_sz] = scratch[i];
            }
        }
        byte_cursor += chunk_bytes;
        secs_done += chunk;
    }

    s->loaded = 1;
    s->locale = locale;
    s->node_count = hdr.node_count;
    s->bg_count = hdr.bg_count;
    s->char_count = hdr.char_count;
    s->bgm_count = hdr.bgm_count;
    s->idx_count = hdr.idx_count;
    s->nodes = g_nodes;
    s->glyph_pool = g_glyph_pool;
    return 0;
}

const PcfxStoryNode *story_node(const PcfxStory *s, uint32_t node_id) {
    if (!s->loaded || node_id >= s->node_count) return NULL;
    return &s->nodes[node_id];
}

const uint16_t *story_str(const PcfxStory *s, uint32_t off) {
    if (!s->loaded || off >= s->idx_count) return NULL;
    return &s->glyph_pool[off];
}

bool story_is_terminal(const PcfxStoryNode *n) {
    return n && ((n->flags & 1u) != 0);
}
