#ifndef MNADV_SATURN_CDIO_H
#define MNADV_SATURN_CDIO_H

#include <stdint.h>
#include <yaul.h>

int sat_cd_init(void);
const cdfs_filelist_entry_t *sat_cd_find(const char *name);
int sat_cd_read_all(const char *name, void *dst, uint32_t max_bytes, uint32_t *out_size);
uint32_t sat_cd_entry_count(void);

#endif
