#include "story.h"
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
} Ps2StoryHeader;

static int g_path_scheme = 0; /* 0=auto, 1=cdfs, 2=cdrom0 */

static void build_cdrom_path(char *dst, size_t dst_sz, const char *rel_path) {
    char tmp[128];
    size_t i = 0;
    while (rel_path[i] && i + 1 < sizeof(tmp)) {
        char c = rel_path[i];
        if (c == '/') c = '\\';
        else if (c >= 'a' && c <= 'z') c = (char)(c - 'a' + 'A');
        tmp[i++] = c;
    }
    tmp[i] = '\0';
    snprintf(dst, dst_sz, "cdrom0:\\%s;1", tmp);
}

FILE *ps2_fopen_data(const char *rel_path, const char *mode) {
    char buf[160];
    if (g_path_scheme != 2) {
        snprintf(buf, sizeof(buf), "cdfs:/%s", rel_path);
        FILE *f = fopen(buf, mode);
        if (f) {
            g_path_scheme = 1;
            return f;
        }
        snprintf(buf, sizeof(buf), "cdfs:%s", rel_path);
        f = fopen(buf, mode);
        if (f) {
            g_path_scheme = 1;
            return f;
        }
    }
    build_cdrom_path(buf, sizeof(buf), rel_path);
    FILE *f = fopen(buf, mode);
    if (f) {
        g_path_scheme = 2;
        return f;
    }
    /* Fallback try host: during dev */
    snprintf(buf, sizeof(buf), "host:%s", rel_path);
    return fopen(buf, mode);
}

int story_load(Ps2Story *s, int locale) {
    const char *rel = (locale == MNADV_LOCALE_ZH) ? "DATA/STORY_ZH.BIN" : "DATA/STORY_JA.BIN";
    FILE *f = ps2_fopen_data(rel, "rb");
    if (!f) {
        printf("story_load: failed to open %s\n", rel);
        return -1;
    }

    Ps2StoryHeader hdr;
    if (fread(&hdr, sizeof(hdr), 1, f) != 1 || memcmp(hdr.magic, "MC2D", 4) != 0 || hdr.version != 1) {
        printf("story_load: invalid header in %s\n", rel);
        fclose(f);
        return -1;
    }

    Ps2StoryNode *nodes = (Ps2StoryNode *)malloc((size_t)hdr.node_count * sizeof(Ps2StoryNode));
    uint32_t *pool = (uint32_t *)malloc((size_t)(hdr.cp_count ? hdr.cp_count : 1) * sizeof(uint32_t));
    if (!nodes || !pool) {
        free(nodes);
        free(pool);
        fclose(f);
        return -1;
    }

    if (fread(nodes, sizeof(Ps2StoryNode), hdr.node_count, f) != hdr.node_count ||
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
    printf("story_load: loaded %s (%u nodes, %u cps)\n",
           rel, (unsigned)s->node_count, (unsigned)s->cp_count);
    return 0;
}

void story_free(Ps2Story *s) {
    if (s->nodes) free(s->nodes);
    if (s->cp_pool) free(s->cp_pool);
    memset(s, 0, sizeof(*s));
}

const Ps2StoryNode *story_node(const Ps2Story *s, uint32_t node_id) {
    if (!s->loaded || node_id >= s->node_count) return NULL;
    return &s->nodes[node_id];
}

const uint32_t *story_str(const Ps2Story *s, uint32_t off) {
    if (!s->loaded || off >= s->cp_count) return NULL;
    return &s->cp_pool[off];
}

bool story_is_terminal(const Ps2StoryNode *n) {
    return n && ((n->flags & 1) != 0);
}
