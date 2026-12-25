#ifndef MNADV_SNES_SAVE_H
#define MNADV_SNES_SAVE_H

#include <snes.h>

u8 save_has_data(void);
void save_write(u16 node_id);
u8 save_read(u16 *out_node_id);

#endif
