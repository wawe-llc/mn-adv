#ifndef MNADV_X68K_SAVE_H
#define MNADV_X68K_SAVE_H

#include <stdint.h>

int save_has_valid(void);
int save_write(uint32_t locale, uint32_t node_id);
int save_read(uint32_t *out_locale, uint32_t *out_node_id);

#endif
