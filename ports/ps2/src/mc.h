#ifndef MNADV_PS2_MC_H
#define MNADV_PS2_MC_H

#include <stdint.h>

typedef struct __attribute__((packed)) {
    char magic[4]; /* "MC2P" */
    uint32_t version;
    uint32_t locale;
    uint32_t node_id;
} Ps2SaveData;

void mc_init_system(void);
int mc_has_save(void);
int mc_save(uint32_t locale, uint32_t node_id);
int mc_load(uint32_t *out_locale, uint32_t *out_node_id);

#endif
