#ifndef MNADV_PCFX_CDIO_H
#define MNADV_PCFX_CDIO_H

#include <eris/types.h>
#include <stddef.h>

typedef struct __attribute__((packed)) {
    uint32_t rel_lba;
    uint32_t byte_size;
} PcfxDataEntry;

enum {
    PCFX_ENTRY_FONT      = 0,
    PCFX_ENTRY_STORY_JA  = 1,
    PCFX_ENTRY_STORY_ZH  = 2,
    PCFX_ENTRY_TITLE_BG  = 3,
    PCFX_ENTRY_TITLE_LG  = 4,
    PCFX_ENTRY_STEAM_QR  = 5,
    PCFX_ENTRY_BG_BASE   = 6
};

int cdio_init(uint32_t data_base_lba);
uint32_t cdio_bg_count(void);
uint32_t cdio_entry_size(uint32_t idx);
int cdio_entry_loc(uint32_t idx, uint32_t *out_abs_lba, uint32_t *out_bytes);
int cdio_read_sectors(uint32_t abs_lba, uint8_t *dst, uint32_t sectors);
int cdio_read_entry(uint32_t idx, uint8_t *dst, uint32_t max_bytes, uint32_t *out_bytes);
uint8_t *cdio_scratch(void);

int cdio_cdda_play(uint32_t start_lba, uint32_t frame_count);
void cdio_cdda_stop(void);
int cdio_cdda_is_playing(void);

#endif
