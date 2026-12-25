#ifndef MNADV_MD_SAVE_H
#define MNADV_MD_SAVE_H

#include <genesis.h>

void save_init(void);
bool save_has_data(void);
void save_write(u8 locale, u16 node_id);
bool save_read(u8 *out_locale, u16 *out_node_id);

#endif
