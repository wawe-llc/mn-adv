#ifndef MNADV_GBA_SRAM_H
#define MNADV_GBA_SRAM_H

#include <stdint.h>

int sram_has_save(void);
int sram_save(uint32_t locale, uint32_t node_id);
int sram_load(uint32_t *out_locale, uint32_t *out_node_id);

#endif
