#!/usr/bin/env python3
"""Pack Sega Mega Drive / Genesis (SGDK) demo assets into build/megadrive/md_assets.{h,data.inc}.

Targets strictly <= 2.0 MB ROM so battery-backed SRAM at 0x200000 never overlaps ROM.
"""
from __future__ import annotations

import json
import os
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[3]
PROJECT_ROOT = Path(os.environ.get("MN_ADV_PROJECT_DIR", str(ROOT / "examples" / "mongolian-wind-demo")))
EXPORT_JSON = ROOT / "build" / "retro" / "free-demo.json"
OUT_DIR = ROOT / "build" / "megadrive"
PROJECT_URL = os.environ.get("MN_ADV_PROJECT_URL", "https://mc2.wawe.jp/")

FONT_MAIN = PROJECT_ROOT / "assets" / "fonts" / "NotoSansSC-Regular.otf"
FONT_FALLBACK = PROJECT_ROOT / "assets" / "fonts" / "LiberationSans.ttf"
TITLE_BG_SRC = PROJECT_ROOT / "assets" / "ui" / "title-psd" / "background.jpg"
TITLE_LOGO_SRC = PROJECT_ROOT / "assets" / "ui" / "title-psd" / "logo-r92.png"
CHAPTER_INK_SRC = PROJECT_ROOT / "assets" / "ui" / "chapter-title-ink.png"

BG_W, BG_H = 320, 144
BG_TW, BG_TH = 40, 18
MAX_BG_TILES = 224
CH_W, CH_H = 64, 80
CH_TW, CH_TH = 8, 10

JA_UI = [
    "はじめから", "つづきから", "言語：日本語", "製品版(QR)",
    "戻る", "セーブ", "ロード", "言語切替", "製品版", "タイトル",
    "A/C:決定 B:隠す START:メニュー",
    "セーブしました", "ロードしました", "セーブなし",
    "製品版のご案内", "無料体験版(1・2章)終了",
]
ZH_UI = [
    "开始游戏", "继续游戏", "语言：中文", "完整版(QR)",
    "返回", "存档", "读档", "切换语言", "完整版", "返回标题",
    "A/C:确认 B:隐藏 START:菜单",
    "已存档", "已读档", "无存档",
    "完整版指引", "免费体验版(1-2章)结束",
]
# Indices within each locale's UI block:
# 0..3 title, 4..9 pause, 10 hint, 11 saved, 12 loaded, 13 no_save, 14 qr_title, 15 qr_desc


def rgb_to_gen_bgr333(r: int, g: int, b: int) -> int:
    return (((b >> 5) & 7) << 9) | (((g >> 5) & 7) << 5) | (((r >> 5) & 7) << 1)


def pack_tile_4bpp_u32(tile8x8: np.ndarray) -> list[int]:
    out = []
    for y in range(8):
        row = 0
        for x in range(8):
            row |= (int(tile8x8[y, x]) & 0xF) << (28 - x * 4)
        out.append(row)
    return out


def encode_bg_indexed(img: Image.Image) -> tuple[list[int], list[int], list[int]]:
    rgb = img.convert("RGB").resize((BG_W, BG_H), Image.Resampling.LANCZOS)
    q = rgb.quantize(colors=15, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    pal_raw = q.getpalette() or []
    pal = [0]
    for i in range(15):
        if i * 3 + 2 < len(pal_raw):
            pal.append(rgb_to_gen_bgr333(pal_raw[i * 3], pal_raw[i * 3 + 1], pal_raw[i * 3 + 2]))
        else:
            pal.append(0)
    arr = np.asarray(q, dtype=np.uint8) + 1  # shift 0..14 -> 1..15, reserve 0=black

    tiles_list: list[np.ndarray] = []
    tile_map: dict[bytes, int] = {}
    tmap_indices: list[int] = []
    tile_sigs: list[np.ndarray] = []

    for ty in range(BG_TH):
        for tx in range(BG_TW):
            t = arr[ty * 8 : (ty + 1) * 8, tx * 8 : (tx + 1) * 8]
            key = t.tobytes()
            if key in tile_map:
                tmap_indices.append(tile_map[key])
            elif len(tiles_list) < MAX_BG_TILES:
                idx = len(tiles_list)
                tile_map[key] = idx
                tiles_list.append(t.copy())
                tile_sigs.append(t.astype(np.int16).ravel())
                tmap_indices.append(idx)
            else:
                # Merge with closest existing tile by L1 distance in index space (fast approximation)
                sig = t.astype(np.int16).ravel()
                dists = [int(np.abs(sig - s).sum()) for s in tile_sigs]
                best = int(np.argmin(dists))
                tmap_indices.append(best)

    tiles_u32: list[int] = []
    for t in tiles_list:
        tiles_u32.extend(pack_tile_4bpp_u32(t))
    return tiles_u32, tmap_indices, pal


def encode_char_bust(src_path: Path) -> tuple[list[int], list[int]]:
    with Image.open(src_path) as raw:
        sp = raw.convert("RGBA")
        bbox = sp.getbbox()
        if bbox:
            sp = sp.crop((bbox[0], bbox[1], bbox[2], min(sp.height, bbox[1] + int((bbox[3] - bbox[1]) * 0.65))))
        scale = min(float(CH_H) / sp.height, float(CH_W) / sp.width)
        nw, nh = max(1, round(sp.width * scale)), max(1, round(sp.height * scale))
        sp = sp.resize((nw, nh), Image.Resampling.LANCZOS)
    canvas = Image.new("RGBA", (CH_W, CH_H), (0, 0, 0, 0))
    canvas.alpha_composite(sp, ((CH_W - nw) // 2, CH_H - nh))

    alpha = np.asarray(canvas.split()[3], dtype=np.uint8)
    rgb = canvas.convert("RGB")
    q = rgb.quantize(colors=15, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    pal_raw = q.getpalette() or []
    pal = [0]
    for i in range(15):
        if i * 3 + 2 < len(pal_raw):
            pal.append(rgb_to_gen_bgr333(pal_raw[i * 3], pal_raw[i * 3 + 1], pal_raw[i * 3 + 2]))
        else:
            pal.append(0)
    arr = np.asarray(q, dtype=np.uint8) + 1
    arr[alpha < 96] = 0

    tiles_u32: list[int] = []
    for ty in range(CH_TH):
        for tx in range(CH_TW):
            t = arr[ty * 8 : (ty + 1) * 8, tx * 8 : (tx + 1) * 8]
            tiles_u32.extend(pack_tile_4bpp_u32(t))
    return tiles_u32, pal


def render_chapter_title(chapter_num: int) -> Image.Image:
    canvas = Image.new("RGB", (BG_W, BG_H), (14, 14, 16))
    if CHAPTER_INK_SRC.is_file():
        with Image.open(CHAPTER_INK_SRC) as raw:
            ink = raw.convert("RGBA")
            scale = 110.0 / ink.height
            iw, ih = max(1, round(ink.width * scale)), max(1, round(ink.height * scale))
            ink = ink.resize((iw, ih), Image.Resampling.LANCZOS)
            rgba = canvas.convert("RGBA")
            rgba.alpha_composite(ink, ((BG_W - iw) // 2, (BG_H - ih) // 2))
            canvas = rgba.convert("RGB")
    dr = ImageDraw.Draw(canvas)
    title = "第一話・東風に乗せて" if chapter_num == 1 else "第二話・学堂のひとこま"
    fnt = ImageFont.truetype(str(FONT_MAIN), 18, layout_engine=ImageFont.Layout.BASIC)
    bb = dr.textbbox((0, 0), title, font=fnt)
    dr.text(((BG_W - (bb[2] - bb[0])) // 2, 62), title, font=fnt, fill=(238, 232, 220))
    return canvas


def build_title_bg() -> Image.Image:
    with Image.open(TITLE_BG_SRC) as raw:
        bg = raw.convert("RGBA").resize((BG_W, BG_H), Image.Resampling.LANCZOS)
    if TITLE_LOGO_SRC.is_file():
        with Image.open(TITLE_LOGO_SRC) as raw:
            lg = raw.convert("RGBA")
            lg.thumbnail((220, 88), Image.Resampling.LANCZOS)
            bg.alpha_composite(lg, ((BG_W - lg.width) // 2, 18))
    return bg.convert("RGB")


def fmt_u32_array(name: str, vals: list[int]) -> str:
    lines = [f"static const u32 {name}[{len(vals)}] = {{"]
    for i in range(0, len(vals), 8):
        lines.append("    " + ", ".join(f"0x{v:08X}u" for v in vals[i : i + 8]) + ",")
    lines.append("};")
    return "\n".join(lines)


def fmt_u16_array(name: str, vals: list[int]) -> str:
    if not vals:
        vals = [0]
    lines = [f"static const u16 {name}[{len(vals)}] = {{"]
    for i in range(0, len(vals), 12):
        lines.append("    " + ", ".join(f"0x{v:04X}u" for v in vals[i : i + 12]) + ",")
    lines.append("};")
    return "\n".join(lines)


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    data = json.loads(EXPORT_JSON.read_text(encoding="utf-8"))

    bgs, chars, bgms = [], [], []
    bg_map, ch_map, bgm_map = {}, {}, {}
    chars_set: set[str] = set()
    for s in JA_UI + ZH_UI + [PROJECT_URL]:
        chars_set.update(c for c in s if c != "\r" and c != "\n")

    for loc in ("ja", "zh-Hans"):
        for node in data["locales"][loc]["nodes"]:
            bg = node.get("background")
            if bg and bg not in bg_map:
                bg_map[bg] = len(bgs)
                bgs.append(bg)
            for a in node.get("actors", [])[:1]:
                p = a.get("path")
                if p and p not in ch_map:
                    ch_map[p] = len(chars)
                    chars.append(p)
            bgm = node.get("bgm")
            if bgm and bgm not in bgm_map:
                bgm_map[bgm] = len(bgms)
                bgms.append(bgm)
            for field in (node.get("speaker") or "", node.get("text") or ""):
                chars_set.update(c for c in field if ord(c) >= 32 and c != "\r" and c != "\n")
            for ch in node.get("choices", []):
                chars_set.update(c for c in ch if ord(c) >= 32 and c != "\r" and c != "\n")

    sorted_chars = sorted(chars_set, key=ord)
    glyph_map = {ch: idx for idx, ch in enumerate(sorted_chars)}

    font_main = ImageFont.truetype(str(FONT_MAIN), 11, layout_engine=ImageFont.Layout.BASIC)
    font_fb = ImageFont.truetype(str(FONT_FALLBACK), 11, layout_engine=ImageFont.Layout.BASIC)
    glyph_rows = []
    for ch in sorted_chars:
        im = Image.new("L", (12, 12), 0)
        dr = ImageDraw.Draw(im)
        fnt = font_main if ord(ch) > 127 else font_fb
        dr.text((0, 0), ch, font=fnt, fill=255)
        adv = max(4, min(12, int(round(dr.textlength(ch, font=fnt)))))
        px = im.tobytes()
        bits = []
        for gy in range(12):
            b0 = 0
            b1 = 0
            for gx in range(12):
                if px[gy * 12 + gx] >= 110:
                    if gx < 8:
                        b0 |= 1 << (7 - gx)
                    else:
                        b1 |= 1 << (15 - gx)
            bits.extend([b0, b1])
        bstr = ", ".join(f"0x{b:02X}" for b in bits)
        glyph_rows.append(f"    {{ {adv}, 0, {{ {bstr} }} }},")

    # Deduplicated glyph-index pool + string tables
    pool: list[int] = []
    str_dedup: dict[tuple[int, ...], int] = {}
    strs: list[tuple[int, int]] = []

    def encode_str(s: str) -> int:
        seq = tuple(0xFFFF if c == "\n" else glyph_map[c] for c in s if c == "\n" or c in glyph_map)
        if seq in str_dedup:
            return str_dedup[seq]
        off = len(pool)
        pool.extend(seq)
        idx = len(strs)
        strs.append((off, len(seq)))
        str_dedup[seq] = idx
        return idx

    def encode_ui_str(s: str) -> tuple[int, int]:
        seq = tuple(glyph_map[c] for c in s if c in glyph_map)
        off = len(pool)
        pool.extend(seq)
        return off, len(seq)

    ui_strs: list[tuple[int, int]] = []
    for s in JA_UI:
        ui_strs.append(encode_ui_str(s))
    zh_ui_offset = len(ui_strs)
    for s in ZH_UI:
        ui_strs.append(encode_ui_str(s))
    url_ui_idx = len(ui_strs)
    ui_strs.append(encode_ui_str(PROJECT_URL))

    def pack_locale(loc: str) -> list[str]:
        rows = []
        for node in data["locales"][loc]["nodes"]:
            bg_id = bg_map.get(node.get("background") or "", -1)
            bgm_id = bgm_map.get(node.get("bgm") or "", -1)
            actors = node.get("actors", [])[:1]
            ch_id = ch_map.get(actors[0].get("path") or "", -1) if actors else -1
            ch_flip = 1 if (actors and actors[0].get("flip")) else 0
            choices = node.get("choices", [])[:4]
            edges = (node.get("edges", []) + [0] * 4)[:4]
            flags = 1 if node.get("terminal") else 0
            sp_s = node.get("speaker") or ""
            sp_id = encode_str(sp_s) if sp_s else 0xFFFF
            tx_id = encode_str(node.get("text") or "")
            cids = [encode_str(choices[i]) if i < len(choices) else 0xFFFF for i in range(4)]
            es = ", ".join(str(int(e) & 0xFFFF) for e in edges)
            cs = ", ".join(f"0x{c:04X}u" for c in cids)
            rows.append(
                f"    {{ {bg_id}, {bgm_id}, {ch_id}, {ch_flip}, {len(choices)}, {flags}, 0, {{ {es} }}, 0x{sp_id:04X}u, 0x{tx_id:04X}u, {{ {cs} }} }},"
            )
        return rows

    ja_rows = pack_locale("ja")
    zh_rows = pack_locale("zh-Hans")

    # Pack BGs (+ Title BG)
    inc_parts: list[str] = []
    bg_table = []
    all_bg_imgs: list[Image.Image] = []
    for bg in bgs:
        if bg.startswith("chapter-title:"):
            all_bg_imgs.append(render_chapter_title(int(bg.split(":", 1)[1])))
        elif (PROJECT_ROOT / bg).is_file():
            with Image.open(PROJECT_ROOT / bg) as im:
                all_bg_imgs.append(im.convert("RGB").copy())
        else:
            all_bg_imgs.append(Image.new("RGB", (BG_W, BG_H), (14, 14, 16)))
    title_bg_id = len(all_bg_imgs)
    all_bg_imgs.append(build_title_bg())

    bg_bytes = 0
    for idx, im in enumerate(all_bg_imgs):
        tiles_u32, tmap, pal = encode_bg_indexed(im)
        ntiles = len(tiles_u32) // 8
        bg_bytes += ntiles * 32 + len(tmap) * 2 + 32
        inc_parts.append(fmt_u32_array(f"g_bg{idx}_tiles", tiles_u32))
        inc_parts.append(fmt_u16_array(f"g_bg{idx}_map", tmap))
        inc_parts.append(fmt_u16_array(f"g_bg{idx}_pal", pal))
        bg_table.append(f"    {{ {ntiles}, g_bg{idx}_tiles, g_bg{idx}_map, g_bg{idx}_pal }},")

    ch_table = []
    ch_bytes = 0
    for idx, cp in enumerate(chars):
        tiles_u32, pal = encode_char_bust(PROJECT_ROOT / cp)
        ch_bytes += len(tiles_u32) * 4 + 32
        inc_parts.append(fmt_u32_array(f"g_ch{idx}_tiles", tiles_u32))
        inc_parts.append(fmt_u16_array(f"g_ch{idx}_pal", pal))
        ch_table.append(f"    {{ g_ch{idx}_tiles, g_ch{idx}_pal }},")

    # QR code
    import qrcode
    qr = qrcode.QRCode(version=None, error_correction=qrcode.constants.ERROR_CORRECT_L, box_size=1, border=0)
    qr.add_data(PROJECT_URL)
    qr.make(fit=True)
    m = qr.get_matrix()
    qr_sz = len(m)
    qr_bits = bytearray((qr_sz * qr_sz + 7) // 8)
    for r, row in enumerate(m):
        for c, bit in enumerate(row):
            if bit:
                bi = r * qr_sz + c
                qr_bits[bi >> 3] |= 1 << (7 - (bi & 7))

    inc_parts.append("const MdBg g_md_bgs[MD_BG_COUNT] = {\n" + "\n".join(bg_table) + "\n};")
    inc_parts.append("const MdChar g_md_chars[MD_CHAR_COUNT] = {\n" + "\n".join(ch_table) + "\n};")
    inc_parts.append("const MdGlyph g_md_glyphs[MD_GLYPH_COUNT] = {\n" + "\n".join(glyph_rows) + "\n};")
    inc_parts.append(fmt_u16_array("g_md_pool", pool).replace("static const u16", "const u16"))
    inc_parts.append(
        "const MdStr g_md_strs[MD_STR_COUNT] = {\n"
        + "\n".join(f"    {{ {o}u, {l}u }}," for o, l in strs)
        + "\n};"
    )
    inc_parts.append(
        "const MdStr g_md_ui_strs[MD_UI_COUNT] = {\n"
        + "\n".join(f"    {{ {o}u, {l}u }}," for o, l in ui_strs)
        + "\n};"
    )
    inc_parts.append("const MdStoryNode g_md_ja_nodes[MD_JA_NODE_COUNT] = {\n" + "\n".join(ja_rows) + "\n};")
    inc_parts.append("const MdStoryNode g_md_zh_nodes[MD_ZH_NODE_COUNT] = {\n" + "\n".join(zh_rows) + "\n};")
    inc_parts.append(
        f"const u8 g_md_qr_bits[{len(qr_bits)}] = {{\n    "
        + ", ".join(f"0x{b:02X}" for b in qr_bits)
        + "\n};"
    )

    hdr = f"""#ifndef MNADV_MD_GEN_ASSETS_H
#define MNADV_MD_GEN_ASSETS_H

#define MD_BG_COUNT      {len(all_bg_imgs)}
#define MD_TITLE_BG_ID   {title_bg_id}
#define MD_CHAR_COUNT    {len(chars)}
#define MD_BGM_COUNT     {len(bgms)}
#define MD_GLYPH_COUNT   {len(sorted_chars)}
#define MD_POOL_LEN      {len(pool)}
#define MD_STR_COUNT     {len(strs)}
#define MD_UI_COUNT      {len(ui_strs)}
#define MD_JA_NODE_COUNT {len(ja_rows)}
#define MD_ZH_NODE_COUNT {len(zh_rows)}
#define MD_QR_SIZE       {qr_sz}

#define MD_UI_JA_OFFSET  0
#define MD_UI_ZH_OFFSET  {zh_ui_offset}
#define MD_UI_URL        {url_ui_idx}
#define MD_UI_PAUSE_0    4
#define MD_UI_HINT       10
#define MD_UI_SAVED      11
#define MD_UI_LOADED     12
#define MD_UI_NO_SAVE    13
#define MD_UI_QR_TITLE   14
#define MD_UI_QR_DESC    15

extern const MdBg g_md_bgs[MD_BG_COUNT];
extern const MdChar g_md_chars[MD_CHAR_COUNT];
extern const MdGlyph g_md_glyphs[MD_GLYPH_COUNT];
extern const u16 g_md_pool[MD_POOL_LEN];
extern const MdStr g_md_strs[MD_STR_COUNT];
extern const MdStr g_md_ui_strs[MD_UI_COUNT];
extern const MdStoryNode g_md_ja_nodes[MD_JA_NODE_COUNT];
extern const MdStoryNode g_md_zh_nodes[MD_ZH_NODE_COUNT];
extern const u8 g_md_qr_bits[{len(qr_bits)}];

#endif
"""
    (OUT_DIR / "md_assets.h").write_text(hdr, encoding="utf-8")
    (OUT_DIR / "md_assets_data.inc").write_text("\n\n".join(inc_parts) + "\n", encoding="utf-8")

    est_total = bg_bytes + ch_bytes + len(sorted_chars) * 26 + len(pool) * 2 + (len(ja_rows) + len(zh_rows)) * 28
    print(
        f"Mega Drive packed: {len(all_bg_imgs)} BGs ({bg_bytes/1024:.1f} KiB), "
        f"{len(chars)} chars ({ch_bytes/1024:.1f} KiB), "
        f"{len(sorted_chars)} glyphs, {len(strs)} unique strs ({len(pool)*2/1024:.1f} KiB pool), "
        f"ja={len(ja_rows)} zh={len(zh_rows)} nodes, est={est_total/1024:.1f} KiB -> {OUT_DIR}"
    )


if __name__ == "__main__":
    main()
