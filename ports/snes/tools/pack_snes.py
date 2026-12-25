#!/usr/bin/env python3
"""Pack Super Famicom / SNES (PVSnesLib LoROM 1 MB) demo assets into build/snes/."""
from __future__ import annotations

import json
import os
import struct
from collections import Counter
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[3]
PROJECT_ROOT = Path(os.environ.get("MN_ADV_PROJECT_DIR", str(ROOT / "examples" / "mongolian-wind-demo")))
EXPORT_JSON = ROOT / "build" / "retro" / "free-demo.json"
OUT_DIR = ROOT / "build" / "snes"
PROJECT_URL = os.environ.get("MN_ADV_PROJECT_URL", "https://mc2.wawe.jp/")

FONT_FALLBACK = PROJECT_ROOT / "assets" / "fonts" / "LiberationSans.ttf"
TITLE_BG_SRC = PROJECT_ROOT / "assets" / "ui" / "title-psd" / "background.jpg"
TITLE_LOGO_SRC = PROJECT_ROOT / "assets" / "ui" / "title-psd" / "logo-r92.png"
CHAPTER_INK_SRC = PROJECT_ROOT / "assets" / "ui" / "chapter-title-ink.png"

BG_W, BG_H = 256, 128
BG_TW, BG_TH = 32, 16
MAX_BG_TILES = 224
NODES_PER_CHUNK = 1200  # 1200 * 16 = 19,200 bytes (< 32 KB LoROM bank)
STR_CHUNK_MAX = 24000
SPEAKER_STRIDE = 24

CHAR_REPLACE = {
    "\u2018": "'", "\u2019": "'", "\u201c": '"', "\u201d": '"',
    "\u2013": "-", "\u2014": "--", "\u2026": "...", "\u00a0": " ",
    "\u3000": " ", "\uff01": "!", "\uff1f": "?", "\uff0c": ",",
    "\u3002": ".", "\u00e9": "e", "\u00e8": "e", "\u00fc": "u",
    "\u00f6": "o", "\u00e4": "a", "\u00b7": "-", "\u2022": "-",
}


def to_ascii(s: str) -> str:
    out = []
    for ch in s:
        if ch == "\r":
            continue
        if ch == "\n":
            out.append("\n")
        elif ch in CHAR_REPLACE:
            out.append(CHAR_REPLACE[ch])
        elif 0x20 <= ord(ch) <= 0x7E:
            out.append(ch)
    return "".join(out)


def dte_compress_all(strings: list[str]) -> tuple[bytes, list[bytes]]:
    """Greedy DTE (byte pair encoding) into 0x80..0xFF for compact ASCII storage."""
    seqs = [bytearray(s.encode("ascii")) for s in strings]
    table = bytearray(128 * 2)
    for code in range(0x80, 0x100):
        counts: Counter[tuple[int, int]] = Counter()
        for b in seqs:
            for i in range(len(b) - 1):
                counts[(b[i], b[i + 1])] += 1
        if not counts:
            break
        pair, freq = counts.most_common(1)[0]
        if freq < 4:
            break
        p0, p1 = pair
        table[(code - 0x80) * 2] = p0
        table[(code - 0x80) * 2 + 1] = p1
        for idx, b in enumerate(seqs):
            if len(b) < 2:
                continue
            nb = bytearray()
            i = 0
            while i < len(b):
                if i + 1 < len(b) and b[i] == p0 and b[i + 1] == p1:
                    nb.append(code)
                    i += 2
                else:
                    nb.append(b[i])
                    i += 1
            seqs[idx] = nb
    return bytes(table), [bytes(b) for b in seqs]


def rgb_to_snes_bgr555(r: int, g: int, b: int) -> int:
    return ((b >> 3) << 10) | ((g >> 3) << 5) | (r >> 3)


def pack_snes_4bpp_tile(tile8x8: np.ndarray) -> bytes:
    """SNES 4bpp planar: bitplanes 0,1 interleaved (16 B), then bitplanes 2,3 interleaved (16 B)."""
    out = bytearray(32)
    for y in range(8):
        p0 = p1 = p2 = p3 = 0
        for x in range(8):
            c = int(tile8x8[y, x]) & 0xF
            bit = 7 - x
            p0 |= (c & 1) << bit
            p1 |= ((c >> 1) & 1) << bit
            p2 |= ((c >> 2) & 1) << bit
            p3 |= ((c >> 3) & 1) << bit
        out[y * 2] = p0
        out[y * 2 + 1] = p1
        out[16 + y * 2] = p2
        out[16 + y * 2 + 1] = p3
    return bytes(out)


def encode_snes_bg(img: Image.Image) -> tuple[bytes, bytes, bytes]:
    rgb = img.convert("RGB").resize((BG_W, BG_H), Image.Resampling.LANCZOS)
    q = rgb.quantize(colors=15, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    pal_raw = q.getpalette() or []
    pal = [0]
    for i in range(15):
        if i * 3 + 2 < len(pal_raw):
            pal.append(rgb_to_snes_bgr555(pal_raw[i * 3], pal_raw[i * 3 + 1], pal_raw[i * 3 + 2]))
        else:
            pal.append(0)
    arr = np.asarray(q, dtype=np.uint8) + 1

    tiles: list[np.ndarray] = []
    tmap_dict: dict[bytes, int] = {}
    sigs: list[np.ndarray] = []
    tilemap_words: list[int] = []
    for ty in range(BG_TH):
        for tx in range(BG_TW):
            t = arr[ty * 8 : (ty + 1) * 8, tx * 8 : (tx + 1) * 8]
            key = t.tobytes()
            if key in tmap_dict:
                idx = tmap_dict[key]
            elif len(tiles) < MAX_BG_TILES:
                idx = len(tiles)
                tmap_dict[key] = idx
                tiles.append(t.copy())
                sigs.append(t.astype(np.int16).ravel())
            else:
                sig = t.astype(np.int16).ravel()
                idx = int(np.argmin([int(np.abs(sig - s).sum()) for s in sigs]))
            tilemap_words.append((1 << 10) | idx)  # palette 1

    tbytes = b"".join(pack_snes_4bpp_tile(t) for t in tiles)
    # 32x16 tilemap = 1024 bytes (512 u16 words)
    mbytes = struct.pack(f"<{len(tilemap_words)}H", *tilemap_words)
    pbytes = struct.pack("<16H", *pal)
    return tbytes, mbytes, pbytes


def build_font_bmp(out_path: Path) -> None:
    """128x96 16-color indexed BMP (16x12 grid of 8x8 tiles; first 96 = ASCII 0x20..0x7F)."""
    img = Image.new("P", (128, 96), 0)
    img.putpalette([0, 0, 0, 255, 255, 255, 128, 128, 128, 64, 64, 64] + [0, 0, 0] * 252)
    fnt = ImageFont.truetype(str(FONT_FALLBACK), 8, layout_engine=ImageFont.Layout.BASIC)
    dr = ImageDraw.Draw(img)
    for code in range(0x20, 0x80):
        idx = code - 0x20
        cx = (idx % 16) * 8
        cy = (idx // 16) * 8
        tile = Image.new("L", (8, 8), 0)
        tdr = ImageDraw.Draw(tile)
        tdr.text((0, -1), chr(code), font=fnt, fill=255)
        px = tile.load()
        for y in range(8):
            for x in range(8):
                if px[x, y] >= 100:
                    img.putpixel((cx + x, cy + y), 1)
    img.save(out_path, format="BMP")


def build_title_bg() -> Image.Image:
    with Image.open(TITLE_BG_SRC) as raw:
        bg = raw.convert("RGBA").resize((BG_W, BG_H), Image.Resampling.LANCZOS)
    if TITLE_LOGO_SRC.is_file():
        with Image.open(TITLE_LOGO_SRC) as raw:
            lg = raw.convert("RGBA")
            lg.thumbnail((180, 72), Image.Resampling.LANCZOS)
            bg.alpha_composite(lg, ((BG_W - lg.width) // 2, 16))
    return bg.convert("RGB")


def build_qr_bg() -> Image.Image:
    import qrcode
    qr = qrcode.QRCode(version=None, error_correction=qrcode.constants.ERROR_CORRECT_L, box_size=1, border=0)
    qr.add_data(PROJECT_URL)
    qr.make(fit=True)
    m = qr.get_matrix()
    ms = len(m)
    scale = max(1, min(4, 108 // ms))
    qp = ms * scale
    card = 116
    canvas = Image.new("RGB", (BG_W, BG_H), (22, 42, 72))
    cx0 = (BG_W - card) // 2
    cy0 = (BG_H - card) // 2
    dr = ImageDraw.Draw(canvas)
    dr.rectangle((cx0, cy0, cx0 + card - 1, cy0 + card - 1), fill=(255, 255, 255))
    ox = (BG_W - qp) // 2
    oy = (BG_H - qp) // 2
    for r, row in enumerate(m):
        for c, bit in enumerate(row):
            if bit:
                dr.rectangle((ox + c * scale, oy + r * scale, ox + (c + 1) * scale - 1, oy + (r + 1) * scale - 1), fill=(0, 0, 0))
    return canvas


def render_chapter_title(chapter_num: int) -> Image.Image:
    canvas = Image.new("RGB", (BG_W, BG_H), (14, 14, 16))
    if CHAPTER_INK_SRC.is_file():
        with Image.open(CHAPTER_INK_SRC) as raw:
            ink = raw.convert("RGBA")
            scale = 92.0 / ink.height
            iw, ih = max(1, round(ink.width * scale)), max(1, round(ink.height * scale))
            ink = ink.resize((iw, ih), Image.Resampling.LANCZOS)
            rgba = canvas.convert("RGBA")
            rgba.alpha_composite(ink, ((BG_W - iw) // 2, (BG_H - ih) // 2))
            canvas = rgba.convert("RGB")
    dr = ImageDraw.Draw(canvas)
    title = "Chapter 1" if chapter_num == 1 else "Chapter 2"
    fnt = ImageFont.truetype(str(FONT_FALLBACK), 16, layout_engine=ImageFont.Layout.BASIC)
    bb = dr.textbbox((0, 0), title, font=fnt)
    dr.text(((BG_W - (bb[2] - bb[0])) // 2, 54), title, font=fnt, fill=(238, 232, 220))
    return canvas


def main() -> None:
    (OUT_DIR / "bg").mkdir(parents=True, exist_ok=True)
    data = json.loads(EXPORT_JSON.read_text(encoding="utf-8"))
    nodes_src = data["locales"]["en"]["nodes"]

    build_font_bmp(OUT_DIR / "snesfont.bmp")

    bgs: list[str] = []
    bg_map: dict[str, int] = {}
    bgms: list[str] = []
    bgm_map: dict[str, int] = {}
    speakers: list[str] = []
    sp_map: dict[str, int] = {}
    raw_strs: list[str] = []
    str_map: dict[str, int] = {}
    choice_entries: list[int] = []

    def add_str(s: str) -> int:
        s = to_ascii(s)
        if s in str_map:
            return str_map[s]
        idx = len(raw_strs)
        raw_strs.append(s)
        str_map[s] = idx
        return idx

    node_recs = bytearray()
    for node in nodes_src:
        bg = node.get("background") or ""
        if bg and bg not in bg_map:
            bg_map[bg] = len(bgs)
            bgs.append(bg)
        bg_id = bg_map.get(bg, 0)

        bgm = node.get("bgm") or ""
        if bgm and bgm not in bgm_map:
            bgm_map[bgm] = len(bgms)
            bgms.append(bgm)
        bgm_id = bgm_map.get(bgm, 255)

        sp = to_ascii(node.get("speaker") or "")[: SPEAKER_STRIDE - 1]
        if sp:
            if sp not in sp_map:
                sp_map[sp] = len(speakers)
                speakers.append(sp)
            sp_id = sp_map[sp]
        else:
            sp_id = 0xFF

        tx_id = add_str(node.get("text") or "")
        choices = node.get("choices", [])[:4]
        choice_base = len(choice_entries) if choices else 0
        for ch in choices:
            choice_entries.append(add_str(ch))
        edges = (node.get("edges", []) + [0] * 4)[:4]
        flags = 1 if node.get("terminal") else 0
        node_recs += struct.pack(
            "<BBBBBBH4H",
            bg_id, bgm_id, sp_id, len(choices), flags, choice_base & 0xFF,
            tx_id, *[int(e) & 0xFFFF for e in edges],
        )

    # DTE compress unique strings
    dte_table, comp_strs = dte_compress_all(raw_strs)
    str_chunks: list[bytearray] = [bytearray()]
    str_table = bytearray()
    for b in comp_strs:
        if len(str_chunks[-1]) + len(b) > STR_CHUNK_MAX:
            str_chunks.append(bytearray())
        ci = len(str_chunks) - 1
        off = len(str_chunks[-1])
        str_chunks[-1].extend(b)
        str_table += struct.pack("<BBHH", ci, 0, off, len(b))

    node_chunk_bytes = NODES_PER_CHUNK * 16
    node_chunks = [bytes(node_recs[i : i + node_chunk_bytes]) for i in range(0, len(node_recs), node_chunk_bytes)]

    sp_blob = bytearray()
    for sp in speakers:
        enc = sp.encode("ascii")[: SPEAKER_STRIDE - 1]
        sp_blob += enc + b"\x00" * (SPEAKER_STRIDE - len(enc))
    if not sp_blob:
        sp_blob = bytearray(SPEAKER_STRIDE)

    choice_blob = struct.pack(f"<{len(choice_entries)}H", *choice_entries) if choice_entries else b"\x00\x00"

    (OUT_DIR / "dte_table.bin").write_bytes(dte_table)
    (OUT_DIR / "str_table.bin").write_bytes(str_table)
    (OUT_DIR / "speakers.bin").write_bytes(sp_blob)
    (OUT_DIR / "choices.bin").write_bytes(choice_blob)
    for i, ch in enumerate(str_chunks):
        (OUT_DIR / f"story_str_{i}.bin").write_bytes(ch)
    for i, ch in enumerate(node_chunks):
        (OUT_DIR / f"story_nodes_{i}.bin").write_bytes(ch)

    # Encode BGs + Title BG
    bg_imgs: list[Image.Image] = []
    for bg in bgs:
        if bg.startswith("chapter-title:"):
            bg_imgs.append(render_chapter_title(int(bg.split(":", 1)[1])))
        elif (PROJECT_ROOT / bg).is_file():
            with Image.open(PROJECT_ROOT / bg) as im:
                bg_imgs.append(im.convert("RGB").copy())
        else:
            bg_imgs.append(Image.new("RGB", (BG_W, BG_H), (14, 14, 16)))
    title_bg_id = len(bg_imgs)
    bg_imgs.append(build_title_bg())
    qr_bg_id = len(bg_imgs)
    bg_imgs.append(build_qr_bg())

    bg_sizes: list[int] = []
    bg_asm: list[str] = []
    for i, im in enumerate(bg_imgs):
        tb, mb, pb = encode_snes_bg(im)
        (OUT_DIR / "bg" / f"bg{i:03d}_t.bin").write_bytes(tb)
        (OUT_DIR / "bg" / f"bg{i:03d}_m.bin").write_bytes(mb)
        (OUT_DIR / "bg" / f"bg{i:03d}_p.bin").write_bytes(pb)
        bg_sizes.append(len(tb))
        bg_asm.append(
            f'.section ".rodata_bg{i}" superfree\n'
            f'bg{i}_t:\n.incbin "../../build/snes/bg/bg{i:03d}_t.bin"\n'
            f'bg{i}_m:\n.incbin "../../build/snes/bg/bg{i:03d}_m.bin"\n'
            f'bg{i}_p:\n.incbin "../../build/snes/bg/bg{i:03d}_p.bin"\n'
            f'.ends\n'
        )
    (OUT_DIR / "bg_banks.asm").write_text("\n".join(bg_asm), encoding="utf-8")

    st_asm = [
        '.section ".rodata_st_meta" superfree',
        'snes_dte_table:',
        '.incbin "../../build/snes/dte_table.bin"',
        'snes_str_table:',
        '.incbin "../../build/snes/str_table.bin"',
        'snes_speakers:',
        '.incbin "../../build/snes/speakers.bin"',
        'snes_choices:',
        '.incbin "../../build/snes/choices.bin"',
        '.ends',
    ]
    for i in range(len(node_chunks)):
        st_asm += [
            f'.section ".rodata_st_n{i}" superfree',
            f'snes_nodes_{i}:',
            f'.incbin "../../build/snes/story_nodes_{i}.bin"',
            '.ends',
        ]
    for i in range(len(str_chunks)):
        st_asm += [
            f'.section ".rodata_st_s{i}" superfree',
            f'snes_strs_{i}:',
            f'.incbin "../../build/snes/story_str_{i}.bin"',
            '.ends',
        ]
    (OUT_DIR / "story_banks.asm").write_text("\n".join(st_asm) + "\n", encoding="utf-8")

    # Emit story_meta.h with switch helpers (avoids far-pointer relocation tables in 816-tcc)
    externs = [
        "extern char snesfont;",
        "extern char snes_dte_table;",
        "extern char snes_str_table;",
        "extern char snes_speakers;",
        "extern char snes_choices;",
    ]
    for i in range(len(node_chunks)):
        externs.append(f"extern char snes_nodes_{i};")
    for i in range(len(str_chunks)):
        externs.append(f"extern char snes_strs_{i};")
    for i in range(len(bg_imgs)):
        externs.append(f"extern char bg{i}_t, bg{i}_m, bg{i}_p;")

    node_cases = "\n".join(f"        case {i}: return (u8 *)&snes_nodes_{i};" for i in range(len(node_chunks)))
    str_cases = "\n".join(f"        case {i}: return (u8 *)&snes_strs_{i};" for i in range(len(str_chunks)))
    bg_t_cases = "\n".join(f"        case {i}: return (u8 *)&bg{i}_t;" for i in range(len(bg_imgs)))
    bg_m_cases = "\n".join(f"        case {i}: return (u8 *)&bg{i}_m;" for i in range(len(bg_imgs)))
    bg_p_cases = "\n".join(f"        case {i}: return (u8 *)&bg{i}_p;" for i in range(len(bg_imgs)))
    bg_sz_cases = "\n".join(f"        case {i}: return {sz}u;" for i, sz in enumerate(bg_sizes))

    meta_h = f"""#ifndef MNADV_SNES_META_H
#define MNADV_SNES_META_H

#define SNES_BG_COUNT           {len(bg_imgs)}
#define SNES_TITLE_BG_ID        {title_bg_id}
#define SNES_QR_BG_ID           {qr_bg_id}
#define SNES_NODE_COUNT         {len(nodes_src)}
#define SNES_NODES_PER_CHUNK    {NODES_PER_CHUNK}
#define SNES_STR_COUNT          {len(raw_strs)}
#define SNES_SPEAKER_COUNT      {len(speakers)}
#define SNES_SPEAKER_STRIDE     {SPEAKER_STRIDE}
#define SNES_CHOICE_ENTRY_COUNT {len(choice_entries)}

{chr(10).join(externs)}

u8 *snes_dte_table_ptr(void);
u8 *snes_str_table_ptr(void);
u8 *snes_speakers_ptr(void);
u8 *snes_choice_table_ptr(void);
u8 *snes_node_chunk(u8 c);
u8 *snes_str_chunk(u8 c);
u8 *snes_bg_tiles(u8 id);
u8 *snes_bg_map(u8 id);
u8 *snes_bg_pal(u8 id);
u16 snes_bg_tile_bytes(u8 id);

#ifdef MNADV_SNES_META_IMPL
u8 *snes_dte_table_ptr(void) {{ return (u8 *)&snes_dte_table; }}
u8 *snes_str_table_ptr(void) {{ return (u8 *)&snes_str_table; }}
u8 *snes_speakers_ptr(void) {{ return (u8 *)&snes_speakers; }}
u8 *snes_choice_table_ptr(void) {{ return (u8 *)&snes_choices; }}

u8 *snes_node_chunk(u8 c) {{
    switch (c) {{
{node_cases}
        default: return (u8 *)&snes_nodes_0;
    }}
}}

u8 *snes_str_chunk(u8 c) {{
    switch (c) {{
{str_cases}
        default: return (u8 *)&snes_strs_0;
    }}
}}

u8 *snes_bg_tiles(u8 id) {{
    switch (id) {{
{bg_t_cases}
        default: return (u8 *)&bg0_t;
    }}
}}

u8 *snes_bg_map(u8 id) {{
    switch (id) {{
{bg_m_cases}
        default: return (u8 *)&bg0_m;
    }}
}}

u8 *snes_bg_pal(u8 id) {{
    switch (id) {{
{bg_p_cases}
        default: return (u8 *)&bg0_p;
    }}
}}

u16 snes_bg_tile_bytes(u8 id) {{
    switch (id) {{
{bg_sz_cases}
        default: return {bg_sizes[0]}u;
    }}
}}
#endif

#endif
"""
    (OUT_DIR / "story_meta.h").write_text(meta_h, encoding="utf-8")

    raw_len = sum(len(s) for s in raw_strs)
    comp_len = sum(len(c) for c in str_chunks)
    bg_total = sum(bg_sizes) + len(bg_imgs) * (1024 + 32)
    print(
        f"SNES packed: {len(bg_imgs)} BGs ({bg_total/1024:.1f} KiB), "
        f"{len(nodes_src)} nodes ({len(node_chunks)} chunks), "
        f"{len(raw_strs)} uniq strs ({raw_len} -> {comp_len} B DTE, {len(str_chunks)} chunks), "
        f"{len(speakers)} speakers, {len(choice_entries)} choices -> {OUT_DIR}"
    )


if __name__ == "__main__":
    main()
