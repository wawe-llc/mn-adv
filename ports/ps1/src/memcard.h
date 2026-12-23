#ifndef MNADV_PS1_MEMCARD_H
#define MNADV_PS1_MEMCARD_H

#include <stdint.h>

void memcard_init(void);
int memcard_has_save(void);
int memcard_save(uint32_t locale, uint32_t node_id);
int memcard_load(uint32_t *out_locale, uint32_t *out_node_id);
const char *memcard_last_err(void);

#endif
