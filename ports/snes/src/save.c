#include "save.h"

#define SNES_SAVE_MAGIC 0x4D4Eu
#define SNES_SAVE_VER   1u

typedef struct {
    u16 magic;
    u16 ver;
    u16 node_id;
    u16 checksum;
} SnesSaveData;

static u16 calc_sum(u16 magic, u16 ver, u16 node_id) {
    return (u16)((magic ^ 0x5A3Cu) + (ver * 31u) + (node_id * 17u));
}

u8 save_has_data(void) {
    u16 nid = 0;
    return save_read(&nid);
}

void save_write(u16 node_id) {
    SnesSaveData d;
    d.magic = SNES_SAVE_MAGIC;
    d.ver = SNES_SAVE_VER;
    d.node_id = node_id;
    d.checksum = calc_sum(d.magic, d.ver, d.node_id);
    consoleCopySram((u8 *)&d, (u16)sizeof(d));
}

u8 save_read(u16 *out_node_id) {
    SnesSaveData d;
    d.magic = 0;
    d.ver = 0;
    d.node_id = 0;
    d.checksum = 0;
    consoleLoadSram((u8 *)&d, (u16)sizeof(d));
    if (d.magic != SNES_SAVE_MAGIC || d.ver != SNES_SAVE_VER) return 0;
    if (d.checksum != calc_sum(d.magic, d.ver, d.node_id)) return 0;
    if (out_node_id) *out_node_id = d.node_id;
    return 1;
}
