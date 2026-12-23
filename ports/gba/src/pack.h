#ifndef MNADV_GBA_PACK_H
#define MNADV_GBA_PACK_H

#include <stdint.h>
#include "gba_hw.h"

#define PACK_ID_STORY_JA 0x0001u
#define PACK_ID_STORY_ZH 0x0002u
#define PACK_ID_FONT_11  0x0003u
#define PACK_ID_FONT_8   0x0004u
#define PACK_ID_TITLEBG  0x0005u
#define PACK_ID_TITLELG  0x0006u
#define PACK_ID_STEAMQR  0x0007u
#define PACK_ID_BG_BASE  0x0100u
#define PACK_ID_CH_BASE  0x0200u
#define PACK_ID_BGM_BASE 0x0300u
#define PACK_ID_SFX_BASE 0x0400u

typedef struct __attribute__((packed)) {
    char magic[4];
    uint32_t version;
    uint32_t entry_count;
    uint32_t reserved;
} Mc2PackHeader;

typedef struct __attribute__((packed)) {
    uint32_t id;
    uint32_t offset;
    uint32_t size;
} Mc2PackDirEntry;

static inline const void *pack_find(uint32_t id, uint32_t *out_size) {
    const uint8_t *base = __rom_end;
    const Mc2PackHeader *hdr = (const Mc2PackHeader *)base;
    if (hdr->magic[0] != 'M' || hdr->magic[1] != 'C' ||
        hdr->magic[2] != '2' || hdr->magic[3] != 'G') {
        if (out_size) *out_size = 0;
        return 0;
    }
    const Mc2PackDirEntry *dir = (const Mc2PackDirEntry *)(base + sizeof(Mc2PackHeader));
    uint32_t lo = 0, hi = hdr->entry_count;
    while (lo < hi) {
        uint32_t mid = lo + ((hi - lo) >> 1);
        uint32_t mid_id = dir[mid].id;
        if (mid_id == id) {
            if (out_size) *out_size = dir[mid].size;
            return base + dir[mid].offset;
        }
        if (mid_id < id) lo = mid + 1;
        else hi = mid;
    }
    if (out_size) *out_size = 0;
    return 0;
}

#endif
