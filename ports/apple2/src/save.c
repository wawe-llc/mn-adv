#include <stdio.h>
#include <string.h>
#include "save.h"

int save_write(unsigned int node_id) {
    FILE *f = fopen("SAVE.BIN", "wb");
    unsigned char buf[6];
    if (!f) return -1;
    memcpy(buf, "MNAS", 4);
    buf[4] = (unsigned char)(node_id & 0xFFu);
    buf[5] = (unsigned char)(node_id >> 8);
    fwrite(buf, 1, 6, f);
    fclose(f);
    return 0;
}

int save_read(unsigned int *node_id) {
    FILE *f = fopen("SAVE.BIN", "rb");
    unsigned char buf[6];
    if (!f) return -1;
    if (fread(buf, 1, 6, f) != 6 || memcmp(buf, "MNAS", 4) != 0) {
        fclose(f);
        return -1;
    }
    fclose(f);
    *node_id = (unsigned int)buf[4] | ((unsigned int)buf[5] << 8);
    return 0;
}
