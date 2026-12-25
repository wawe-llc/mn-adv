#include "save.h"

/* Reserved battery-backed SRAM slot at $7F00-$7FFF (outside cc65 RAM $6000-$7EFF) */
#define SRAM_SLOT ((volatile unsigned char *)0x7F00)
#define NES_SAVE_MAGIC_LO 0x4Eu
#define NES_SAVE_MAGIC_HI 0x4Du
#define NES_SAVE_VER      1u

static unsigned int calc_sum(unsigned int node_id) {
    return (unsigned int)((0x4D4Eu ^ 0x5A3Cu) + (NES_SAVE_VER * 31u) + (node_id * 17u));
}

unsigned char save_has_data(void) {
    unsigned int nid = 0;
    return save_read(&nid);
}

void save_write(unsigned int node_id) {
    unsigned int sum = calc_sum(node_id);
    SRAM_SLOT[0] = NES_SAVE_MAGIC_LO;
    SRAM_SLOT[1] = NES_SAVE_MAGIC_HI;
    SRAM_SLOT[2] = NES_SAVE_VER;
    SRAM_SLOT[3] = 0;
    SRAM_SLOT[4] = (unsigned char)(node_id & 0xFFu);
    SRAM_SLOT[5] = (unsigned char)((node_id >> 8) & 0xFFu);
    SRAM_SLOT[6] = (unsigned char)(sum & 0xFFu);
    SRAM_SLOT[7] = (unsigned char)((sum >> 8) & 0xFFu);
}

unsigned char save_read(unsigned int *out_node_id) {
    unsigned int nid;
    unsigned int sum;
    if (SRAM_SLOT[0] != NES_SAVE_MAGIC_LO || SRAM_SLOT[1] != NES_SAVE_MAGIC_HI) return 0;
    if (SRAM_SLOT[2] != NES_SAVE_VER) return 0;
    nid = (unsigned int)SRAM_SLOT[4] | ((unsigned int)SRAM_SLOT[5] << 8);
    sum = (unsigned int)SRAM_SLOT[6] | ((unsigned int)SRAM_SLOT[7] << 8);
    if (sum != calc_sum(nid)) return 0;
    if (out_node_id) *out_node_id = nid;
    return 1;
}
