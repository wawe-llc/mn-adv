#ifndef MNADV_DC_VMU_H
#define MNADV_DC_VMU_H

#include <stdint.h>

typedef struct __attribute__((packed)) {
    char magic[4];     /* "MC2V" */
    uint32_t version;  /* 1 */
    uint32_t locale;   /* 0 = JA, 1 = ZH */
    uint32_t node_id;
} DcVmuSave;

void vmu_draw_brand_lcd(void);
int vmu_has_save(void);
int vmu_save(uint32_t locale, uint32_t node_id);
int vmu_load(uint32_t *out_locale, uint32_t *out_node_id);

#endif
