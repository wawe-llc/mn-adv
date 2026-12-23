#ifndef MNADV_PCFX_BRAM_H
#define MNADV_PCFX_BRAM_H

#include <eris/types.h>

void bram_init(void);
int bram_has_save(void);
int bram_save(uint32_t locale, uint32_t node_id);
int bram_load(uint32_t *out_locale, uint32_t *out_node_id);

#endif
