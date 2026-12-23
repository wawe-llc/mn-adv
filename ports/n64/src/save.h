#ifndef MNADV_N64_SAVE_H
#define MNADV_N64_SAVE_H

#include <stdint.h>
#include <stdbool.h>

void save_init(void);
bool save_has_data(void);
int save_write(uint32_t locale, uint32_t node_id);
int save_read(uint32_t *out_locale, uint32_t *out_node_id);

#endif
