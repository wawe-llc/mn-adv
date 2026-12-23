#include "story.h"
#include "cdio.h"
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
} Ps1StoryHeader;

int story_load(Ps1Story *s, int locale) {
    const char *path = (locale == MNADV_LOCALE_ZH)
        ? "\\DATA\\STORY_ZH.BIN;1"
        : "\\DATA\\STORY_JA.BIN;1";

    cdio_batch_begin();

    CdlFILE file;
    if (!cdio_find_file(&file, path)) {
        printf("story_load: missing %s\n", path);
        cdio_batch_end();
        return -1;
    }

    uint8_t *scratch = cdio_scratch();
    if (cdio_read_sectors(&file.pos, 1, scratch) != 0) {
        printf("story_load: header read failed\n");
        cdio_batch_end();
        return -1;
    }

    Ps1StoryHeader hdr;
    memcpy(&hdr, scratch, sizeof(hdr));
    if (memcmp(hdr.magic, "MC2S", 4) != 0 || hdr.version != 1) {
        printf("story_load: bad header in %s\n", path);
        cdio_batch_end();
        return -1;
    }

    uint32_t req_nodes = hdr.node_count ? hdr.node_count : 1u;
    uint32_t req_pool  = hdr.idx_count ? hdr.idx_count : 1u;
    size_t nodes_sz = (size_t)hdr.node_count * sizeof(Ps1StoryNode);
    size_t pool_sz  = (size_t)req_pool * sizeof(uint16_t);
    size_t total_sz = sizeof(hdr) + nodes_sz + (size_t)hdr.idx_count * sizeof(uint16_t);
    uint32_t total_secs = (uint32_t)((total_sz + 2047u) / 2048u);

    /* Reuse existing heap buffers across locale switches to avoid PSn00bSDK free/sbrk fragmentation */
    Ps1StoryNode *nodes = s->nodes;
    uint32_t nodes_cap = s->nodes_cap;
    if (!nodes || nodes_cap < req_nodes) {
        if (nodes) { free(nodes); s->nodes = NULL; s->nodes_cap = 0; }
        nodes = (Ps1StoryNode *)malloc((size_t)req_nodes * sizeof(Ps1StoryNode));
        nodes_cap = nodes ? req_nodes : 0;
    }

    uint16_t *pool = s->glyph_pool;
    uint32_t pool_cap = s->pool_cap;
    if (!pool || pool_cap < req_pool) {
        if (pool) { free(pool); s->glyph_pool = NULL; s->pool_cap = 0; }
        pool = (uint16_t *)malloc(pool_sz);
        pool_cap = pool ? req_pool : 0;
    }

    if (!nodes || !pool) {
        s->nodes = nodes;
        s->nodes_cap = nodes_cap;
        s->glyph_pool = pool;
        s->pool_cap = pool_cap;
        s->loaded = 0;
        cdio_batch_end();
        printf("story_load: OOM\n");
        return -1;
    }

    /* Stream directly in 128 KiB (64-sector) chunks using the 128 KiB scratch buffer */
    uint32_t base_lba = CdPosToInt(&file.pos);
    uint32_t secs_done = 0;
    size_t byte_cursor = 0;
    while (secs_done < total_secs) {
        uint32_t chunk_secs = total_secs - secs_done;
        if (chunk_secs > 64u) chunk_secs = 64u;
        CdlLOC pos;
        CdIntToPos(base_lba + (int)secs_done, &pos);
        if (cdio_read_sectors(&pos, chunk_secs, scratch) != 0) {
            s->nodes = nodes;
            s->nodes_cap = nodes_cap;
            s->glyph_pool = pool;
            s->pool_cap = pool_cap;
            s->loaded = 0;
            cdio_batch_end();
            return -1;
        }
        size_t chunk_bytes = (size_t)chunk_secs * 2048u;
        for (size_t i = 0; i < chunk_bytes; i++) {
            size_t gpos = byte_cursor + i;
            if (gpos >= sizeof(hdr) && gpos < sizeof(hdr) + nodes_sz) {
                ((uint8_t *)nodes)[gpos - sizeof(hdr)] = scratch[i];
            } else if (gpos >= sizeof(hdr) + nodes_sz && gpos < total_sz) {
                ((uint8_t *)pool)[gpos - sizeof(hdr) - nodes_sz] = scratch[i];
            }
        }
        byte_cursor += chunk_bytes;
        secs_done += chunk_secs;
    }
    cdio_batch_end();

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
    printf("story_load: %s (%lu nodes, %lu indices)\n",
           path, (unsigned long)s->node_count, (unsigned long)s->idx_count);
    return 0;
}

void story_free(Ps1Story *s) {
    if (s->nodes) free(s->nodes);
    if (s->glyph_pool) free(s->glyph_pool);
    memset(s, 0, sizeof(*s));
}

const Ps1StoryNode *story_node(const Ps1Story *s, uint32_t node_id) {
    if (!s->loaded || node_id >= s->node_count) return NULL;
    return &s->nodes[node_id];
}

const uint16_t *story_str(const Ps1Story *s, uint32_t off) {
    if (!s->loaded || off >= s->idx_count) return NULL;
    return &s->glyph_pool[off];
}

bool story_is_terminal(const Ps1StoryNode *n) {
    return n && ((n->flags & 1) != 0);
}
