#ifndef MNADV_PC98_SAVE_H
#define MNADV_PC98_SAVE_H

#include "story.h"

int save_has_data(void);
int save_write(int locale, u32 node_id);
int save_read(int *out_locale, u32 *out_node_id);

#endif
