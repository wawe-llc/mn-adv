#include "save.h"

#define MD_SAVE_MAGIC 0x4D4E414Dul /* 'MNAM' */
#define MD_SAVE_VER   1u

static u32 sram_rd32(u32 off) {
    u32 v = ((u32)SRAM_readByte(off + 0) << 24);
    v |= ((u32)SRAM_readByte(off + 1) << 16);
    v |= ((u32)SRAM_readByte(off + 2) << 8);
    v |= (u32)SRAM_readByte(off + 3);
    return v;
}

static void sram_wr32(u32 off, u32 v) {
    SRAM_writeByte(off + 0, (u8)(v >> 24));
    SRAM_writeByte(off + 1, (u8)(v >> 16));
    SRAM_writeByte(off + 2, (u8)(v >> 8));
    SRAM_writeByte(off + 3, (u8)v);
}

static u32 calc_sum(u32 magic, u32 ver, u8 loc, u16 node_id) {
    return (magic ^ 0x5A3C9617ul) + (ver * 31ul) + ((u32)loc * 131ul) + ((u32)node_id * 17ul);
}

void save_init(void) {
    /* Nothing required until read/write */
}

bool save_has_data(void) {
    u8 loc = 0;
    u16 nid = 0;
    return save_read(&loc, &nid);
}

void save_write(u8 locale, u16 node_id) {
    u32 sum = calc_sum(MD_SAVE_MAGIC, MD_SAVE_VER, locale, node_id);
    SRAM_enable();
    sram_wr32(0, MD_SAVE_MAGIC);
    sram_wr32(4, MD_SAVE_VER);
    SRAM_writeByte(8, locale);
    SRAM_writeByte(9, (u8)(node_id >> 8));
    SRAM_writeByte(10, (u8)node_id);
    SRAM_writeByte(11, 0);
    sram_wr32(12, sum);
    SRAM_disable();
}

bool save_read(u8 *out_locale, u16 *out_node_id) {
    SRAM_enableRO();
    u32 magic = sram_rd32(0);
    u32 ver = sram_rd32(4);
    u8 loc = SRAM_readByte(8);
    u16 nid = ((u16)SRAM_readByte(9) << 8) | (u16)SRAM_readByte(10);
    u32 sum = sram_rd32(12);
    SRAM_disable();

    if (magic != MD_SAVE_MAGIC || ver != MD_SAVE_VER) return FALSE;
    if (sum != calc_sum(magic, ver, loc, nid)) return FALSE;
    if (out_locale) *out_locale = loc;
    if (out_node_id) *out_node_id = nid;
    return TRUE;
}
