#ifndef MNADV_PSP_SAVE_H
#define MNADV_PSP_SAVE_H

#include <stdint.h>

int psp_save_exists(void);
int psp_save_write(uint32_t locale, uint32_t node_id);
int psp_save_read(uint32_t *out_locale, uint32_t *out_node_id);

#endif
