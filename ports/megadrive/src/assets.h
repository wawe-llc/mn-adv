#ifndef MNADV_MD_ASSETS_H
#define MNADV_MD_ASSETS_H

#include <genesis.h>

#define MD_LOCALE_JA 0
#define MD_LOCALE_ZH 1

#define MD_BG_W      320
#define MD_BG_H      144
#define MD_BG_TW     40
#define MD_BG_TH     18
#define MD_CH_W      64
#define MD_CH_H      80
#define MD_CH_TW     8
#define MD_CH_TH     10
#define MD_CANVAS_TW 40
#define MD_CANVAS_TH 10
#define MD_CANVAS_W  (MD_CANVAS_TW * 8)
#define MD_CANVAS_H  (MD_CANVAS_TH * 8)

#define MD_MAX_CHOICES 4
#define MD_GLYPH_NL    0xFFFFu

typedef struct {
    u16 tile_count;
    const u32 *tiles;
    const u16 *map;
    const u16 *pal;
} MdBg;

typedef struct {
    const u32 *tiles;
    const u16 *pal;
} MdChar;

typedef struct {
    u8 adv;
    u8 pad;
    u8 bits[24];
} MdGlyph;

typedef struct {
    u32 off;
    u16 len;
} MdStr;

typedef struct {
    s16 bg_id;
    s16 bgm_id;
    s16 char_id;
    u8 char_flip;
    u8 choice_count;
    u8 flags;
    u8 pad;
    u16 edges[MD_MAX_CHOICES];
    u16 sp_id;
    u16 tx_id;
    u16 ch_id[MD_MAX_CHOICES];
} MdStoryNode;

#include "../../../build/megadrive/md_assets.h"

#endif
