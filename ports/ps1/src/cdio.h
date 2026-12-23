#ifndef MNADV_PS1_CDIO_H
#define MNADV_PS1_CDIO_H

#include <stddef.h>
#include <stdint.h>
#include <psxcd.h>

#define CDIO_SCRATCH_BYTES (128u * 1024u)
#define CDIO_MAX_BGS       24
#define CDIO_MAX_CHARS     64

void cdio_init(void);
uint8_t *cdio_scratch(void);

void cdio_batch_begin(void);
void cdio_batch_end(void);

int cdio_find_file(CdlFILE *out, const char *path);
int cdio_read_sectors(const CdlLOC *loc, uint32_t sector_count, void *dst);
int cdio_read_file_to_scratch(const char *path, size_t *out_size);
int cdio_read_bg_to_scratch(int bg_id, size_t *out_size);
int cdio_read_char_to_scratch(int char_id, size_t *out_size);
void cdio_cache_assets(int bg_count, int char_count);

#endif
