#ifndef MNADV_AMIGA_SAVE_H
#define MNADV_AMIGA_SAVE_H

#include <stdint.h>

int save_has_data(void);
int save_write(int locale, uint32_t node_id);
int save_read(int *out_locale, uint32_t *out_node_id);

#endif
