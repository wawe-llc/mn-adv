#include "story.h"

#include <psp2/io/fcntl.h>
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
} VitaStoryHeader;

int story_load(VitaStory *s, int locale) {
    const char *path = (locale == MNADV_LOCALE_ZH)
        ? "app0:/DATA/STORY_ZH.BIN"
        : "app0:/DATA/STORY_JA.BIN";
    SceUID fd = sceIoOpen(path, SCE_O_RDONLY, 0);
    if (fd < 0) return -1;

    VitaStoryHeader hdr;
    if (sceIoRead(fd, &hdr, sizeof(hdr)) != (int)sizeof(hdr) ||
        memcmp(hdr.magic, "MC2V", 4) != 0 || hdr.version != 1) {
        sceIoClose(fd);
        return -1;
    }

    size_t nodes_sz = (size_t)hdr.node_count * sizeof(VitaStoryNode);
    size_t pool_sz = (size_t)(hdr.cp_count ? hdr.cp_count : 1u) * sizeof(uint32_t);
    VitaStoryNode *nodes = (VitaStoryNode *)malloc(nodes_sz);
    uint32_t *pool = (uint32_t *)malloc(pool_sz);
    if (!nodes || !pool) {
        free(nodes);
        free(pool);
        sceIoClose(fd);
        return -1;
    }

    if (sceIoRead(fd, nodes, nodes_sz) != (int)nodes_sz ||
        (hdr.cp_count > 0 && sceIoRead(fd, pool, hdr.cp_count * 4u) != (int)(hdr.cp_count * 4u))) {
        free(nodes);
        free(pool);
        sceIoClose(fd);
        return -1;
    }
    sceIoClose(fd);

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

void story_free(VitaStory *s) {
    if (s->nodes) free(s->nodes);
    if (s->cp_pool) free(s->cp_pool);
    memset(s, 0, sizeof(*s));
}

const VitaStoryNode *story_node(const VitaStory *s, uint32_t node_id) {
    if (!s->loaded || node_id >= s->node_count) return NULL;
    return &s->nodes[node_id];
}

const uint32_t *story_str(const VitaStory *s, uint32_t off) {
    if (!s->loaded || off >= s->cp_count) return NULL;
    return &s->cp_pool[off];
}

bool story_is_terminal(const VitaStoryNode *n) {
    return n && ((n->flags & 1) != 0);
}
