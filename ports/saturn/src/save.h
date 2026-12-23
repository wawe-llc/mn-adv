#ifndef MNADV_SATURN_SAVE_H
#define MNADV_SATURN_SAVE_H

#include <stdint.h>

int save_init(void);
int save_has_data(void);
int save_write(int locale, uint32_t node_id);
int save_read(int *out_locale, uint32_t *out_node_id);

#endif
