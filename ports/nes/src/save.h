#ifndef MNADV_NES_SAVE_H
#define MNADV_NES_SAVE_H

unsigned char save_has_data(void);
void save_write(unsigned int node_id);
unsigned char save_read(unsigned int *out_node_id);

#endif
