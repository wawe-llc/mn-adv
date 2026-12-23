#ifndef MNADV_PCFX_DATA_TOC_H
#define MNADV_PCFX_DATA_TOC_H

#include <eris/types.h>

#define PCFX_DATA_BASE_LBA 12u
#define PCFX_CDDA_COUNT    6

typedef struct {
    uint32_t start_lba;
    uint32_t frame_count;
} PcfxCddaTrackInfo;

static const PcfxCddaTrackInfo g_cdda_tracks[PCFX_CDDA_COUNT] = {
    { 3886u, 23644u },
    { 27530u, 5201u },
    { 32731u, 10186u },
    { 42917u, 4560u },
    { 47477u, 8583u },
    { 56060u, 15363u }
};

#endif