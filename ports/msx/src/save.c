#include "save.h"
#include <stdio.h>

#define MSX_SAVE_MAGIC 0x4D4Eu
#define MSX_SAVE_VER   1u

static unsigned int calc_sum(unsigned int nid) {
    return (MSX_SAVE_MAGIC ^ 0x5A3Cu) + (MSX_SAVE_VER * 31u) + (nid * 17u);
}

int save_write(unsigned int node_id) {
    unsigned char buf[8];
    unsigned int sum = calc_sum(node_id);
    FILE *f;
    buf[0] = (unsigned char)(MSX_SAVE_MAGIC & 0xFF);
    buf[1] = (unsigned char)(MSX_SAVE_MAGIC >> 8);
    buf[2] = MSX_SAVE_VER;
    buf[3] = 0;
    buf[4] = (unsigned char)(node_id & 0xFF);
    buf[5] = (unsigned char)(node_id >> 8);
    buf[6] = (unsigned char)(sum & 0xFF);
    buf[7] = (unsigned char)(sum >> 8);
    f = fopen("SAVE.BIN", "wb");
    if (!f) return -1;
    fwrite(buf, 1, 8, f);
    fclose(f);
    return 0;
}

int save_read(unsigned int *out_node_id) {
    unsigned char buf[8];
    unsigned int magic, nid, sum;
    FILE *f = fopen("SAVE.BIN", "rb");
    if (!f) return -1;
    if (fread(buf, 1, 8, f) != 8) { fclose(f); return -1; }
    fclose(f);
    magic = (unsigned int)buf[0] | ((unsigned int)buf[1] << 8);
    if (magic != MSX_SAVE_MAGIC || buf[2] != MSX_SAVE_VER) return -1;
    nid = (unsigned int)buf[4] | ((unsigned int)buf[5] << 8);
    sum = (unsigned int)buf[6] | ((unsigned int)buf[7] << 8);
    if (sum != calc_sum(nid)) return -1;
    *out_node_id = nid;
    return 0;
}
