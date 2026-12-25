#!/usr/bin/env python3
"""Pack IBM PC / MS-DOS (DJGPP Mode 13h 320x200x256) demo assets into build/dos/DATA/."""
from __future__ import annotations

import json
import os
import struct
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[3]
PROJECT_ROOT = Path(os.environ.get("MN_ADV_PROJECT_DIR", str(ROOT / "examples" / "mongolian-wind-demo")))
EXPORT_JSON = ROOT / "build" / "retro" / "free-demo.json"
OUT_DATA = ROOT / "build" / "dos" / "DATA"
PROJECT_URL = os.environ.get("MN_ADV_PROJECT_URL", "https://mc2.wawe.jp/")

FONT_MAIN = PROJECT_ROOT / "assets" / "fonts" / "NotoSansSC-Regular.otf"
FONT_FALLBACK = PROJECT_ROOT / "assets" / "fonts" / "LiberationSans.ttf"
TITLE_BG_SRC = PROJECT_ROOT / "assets" / "ui" / "title-psd" / "background.jpg"
TITLE_LOGO_SRC = PROJECT_ROOT / "assets" / "ui" / "title-psd" / "logo-r92.png"
CHAPTER_INK_SRC = PROJECT_ROOT / "assets" / "ui" / "chapter-title-ink.png"

EXTRA_UI = [
    "はじめから", "つづきから", "言語：日本語", "製品版 (QR)",
    "开始游戏", "继续游戏", "语言：中文", "完整版 (QR)",
    "ゲームに戻る", "セーブ", "ロード", "言語切替", "タイトルへ",
    "继续游戏", "存档", "读档", "切换语言", "返回标题",
    "Enter:決定 H:隠す S:保存 L:言語 Esc:メニュー",
    "Enter:推进 H:隐藏 S:存档 L:语言 Esc:菜单",
    "セーブしました", "ロードしました", "セーブなし",
    "已存档", "已读档", "无存档",
    "製品版のご案内", "無料体験版(1・2章)終了", "右のQRをスキャン：",
    "完整版指引", "免费体验版(1-2章)结束", "扫描右侧二维码：",
    PROJECT_URL, "0123456789/:-.",
]

SCREEN_W, SCREEN_H = 320, 200
CH_W, CH_H = 120, 190
LOGO_W, LOGO_H = 180, 72
QR_BOX = 100
GLYPH_CELL = 12
GLYPH_BYTES = (GLYPH_CELL * GLYPH_CELL) // 4
ACTOR_FLAG_FLIP = 0x01
THREE_ACTOR_SLOTS = (64, 160, 256)

UI_PAL = [
    (242, 236, 224),  # 240 parchment
    (40, 76, 125),    # 241 blue
    (150, 144, 132),  # 242 border
    (214, 226, 240),  # 243 sel
    (32, 30, 26),     # 244 ink
    (96, 92, 84),     # 245 muted
    (24, 34, 48),     # 246 toast
    (216, 174, 92),   # 247 gold
    (255, 255, 255),  # 248 white
    (0, 0, 0),        # 249 black
]


def build_palette() -> bytes:
    cols = []
    # 0..215: 6x6x6 RGB cube
    for r in range(6):
        for g in range(6):
            for b in range(6):
                cols.append((r * 51, g * 51, b * 51))
    # 216..239: 24-step grayscale
    for i in range(24):
        v = int(round(i * 255 / 23))
        cols.append((v, v, v))
    # 240..255: UI colors + pad
    cols.extend(UI_PAL)
    while len(cols) < 256:
        cols.append((0, 0, 0))
    dac = bytearray()
    for r, g, b in cols[:256]:
        dac.extend([r >> 2, g >> 2, b >> 2])
    return bytes(dac)


def rgb_to_idx(img: Image.Image) -> np.ndarray:
    arr = np.asarray(img.convert("RGB"), dtype=np.uint16)
    ri = (arr[:, :, 0] + 25) // 51
    gi = (arr[:, :, 1] + 25) // 51
    bi = (arr[:, :, 2] + 25) // 51
    ri = np.clip(ri, 0, 5)
    gi = np.clip(gi, 0, 5)
    bi = np.clip(bi, 0, 5)
    return (ri * 36 + gi * 6 + bi).astype(np.uint8)


def write_sprite_raw(img: Image.Image, w: int, h: int, out_path: Path) -> None:
    rgba = img.convert("RGBA")
    alpha = np.asarray(rgba.split()[3], dtype=np.uint8)
    idx = rgb_to_idx(rgba)
    idx[alpha < 96] = 255
    out_path.write_bytes(idx.tobytes())


def render_chapter_title(chapter_num: int) -> Image.Image:
    canvas = Image.new("RGB", (SCREEN_W, SCREEN_H), (14, 14, 16))
    if CHAPTER_INK_SRC.is_file():
        with Image.open(CHAPTER_INK_SRC) as raw:
            ink = raw.convert("RGBA")
            scale = 140.0 / ink.height
            iw, ih = max(1, round(ink.width * scale)), max(1, round(ink.height * scale))
            ink = ink.resize((iw, ih), Image.Resampling.LANCZOS)
            rgba = canvas.convert("RGBA")
            rgba.alpha_composite(ink, ((SCREEN_W - iw) // 2, (SCREEN_H - ih) // 2))
            canvas = rgba.convert("RGB")
    dr = ImageDraw.Draw(canvas)
    title = "第一話・東風に乗せて" if chapter_num == 1 else "第二話・学堂のひとこま"
    fnt = ImageFont.truetype(str(FONT_MAIN), 16, layout_engine=ImageFont.Layout.BASIC)
    bb = dr.textbbox((0, 0), title, font=fnt)
    dr.text(((SCREEN_W - (bb[2] - bb[0])) // 2, 92), title, font=fnt, fill=(238, 232, 220))
    return canvas


def build_qr_raw(out_path: Path) -> None:
    import qrcode
    qr = qrcode.QRCode(version=None, error_correction=qrcode.constants.ERROR_CORRECT_L, box_size=1, border=0)
    qr.add_data(PROJECT_URL)
    qr.make(fit=True)
    m = qr.get_matrix()
    ms = len(m)
    scale = max(1, (QR_BOX - 12) // ms)
    qp = ms * scale
    off = (QR_BOX - qp) // 2
    buf = np.full((QR_BOX, QR_BOX), 248, dtype=np.uint8)  # white
    buf[0, :] = 241; buf[-1, :] = 241; buf[:, 0] = 241; buf[:, -1] = 241
    for r, row in enumerate(m):
        for c, bit in enumerate(row):
            if bit:
                buf[off + r * scale : off + (r + 1) * scale, off + c * scale : off + (c + 1) * scale] = 249
    out_path.write_bytes(buf.tobytes())


def build_font_bin(cps: set[int], out_path: Path) -> None:
    font_main = ImageFont.truetype(str(FONT_MAIN), 11, layout_engine=ImageFont.Layout.BASIC)
    font_fb = ImageFont.truetype(str(FONT_FALLBACK), 11, layout_engine=ImageFont.Layout.BASIC)
    sorted_cps = sorted(cp for cp in cps if cp >= 32)
    hdr = struct.pack("<4s3I", b"MNAF", 1, len(sorted_cps), GLYPH_CELL)
    cp_table = b"".join(struct.pack("<I", cp) for cp in sorted_cps)
    body = bytearray()
    for cp in sorted_cps:
        ch = chr(cp)
        im = Image.new("L", (GLYPH_CELL, GLYPH_CELL), 0)
        dr = ImageDraw.Draw(im)
        fnt = font_main if cp > 127 else font_fb
        dr.text((0, 0), ch, font=fnt, fill=255)
        adv = max(4, min(GLYPH_CELL, int(round(dr.textlength(ch, font=fnt)))))
        px = im.tobytes()
        packed = bytearray(GLYPH_BYTES)
        for i, val in enumerate(px):
            lv = 3 if val >= 192 else (2 if val >= 120 else (1 if val >= 48 else 0))
            packed[i >> 2] |= lv << (6 - ((i & 3) << 1))
        body += struct.pack("<BbbB", adv, 0, 0, 0) + packed
    out_path.write_bytes(hdr + cp_table + bytes(body))
    print(f"FONT.BIN: {len(sorted_cps)} glyphs")


def main() -> None:
    for sub in ("BG", "CH"):
        (OUT_DATA / sub).mkdir(parents=True, exist_ok=True)
    data = json.loads(EXPORT_JSON.read_text(encoding="utf-8"))
    (OUT_DATA / "PALETTE.BIN").write_bytes(build_palette())

    bgs, chars, bgms = [], [], []
    bg_map, ch_map, bgm_map = {}, {}, {}
    cps: set[int] = set(ord(c) for s in EXTRA_UI for c in s)

    for loc in ("ja", "zh-Hans"):
        for node in data["locales"][loc]["nodes"]:
            bg = node.get("background")
            if bg and bg not in bg_map:
                bg_map[bg] = len(bgs); bgs.append(bg)
            for a in node.get("actors", []):
                p = a.get("path")
                if p and p not in ch_map:
                    ch_map[p] = len(chars); chars.append(p)
            bgm = node.get("bgm")
            if bgm and bgm not in bgm_map:
                bgm_map[bgm] = len(bgms); bgms.append(bgm)
            for f in (node.get("speaker") or "", node.get("text") or ""):
                cps.update(ord(c) for c in f)
            for ch in node.get("choices", []):
                cps.update(ord(c) for c in ch)

    with Image.open(TITLE_BG_SRC) as im:
        (OUT_DATA / "TITLEBG.RAW").write_bytes(rgb_to_idx(im.resize((SCREEN_W, SCREEN_H), Image.Resampling.LANCZOS)).tobytes())
    with Image.open(TITLE_LOGO_SRC) as im:
        lg = im.convert("RGBA")
        lg.thumbnail((LOGO_W, LOGO_H), Image.Resampling.LANCZOS)
        canvas = Image.new("RGBA", (LOGO_W, LOGO_H), (0, 0, 0, 0))
        canvas.alpha_composite(lg, ((LOGO_W - lg.width) // 2, (LOGO_H - lg.height) // 2))
        write_sprite_raw(canvas, LOGO_W, LOGO_H, OUT_DATA / "TITLELG.RAW")
    build_qr_raw(OUT_DATA / "STEAMQR.RAW")

    for idx, bg in enumerate(bgs):
        if bg.startswith("chapter-title:"):
            im = render_chapter_title(int(bg.split(":", 1)[1]))
        elif (PROJECT_ROOT / bg).is_file():
            with Image.open(PROJECT_ROOT / bg) as raw:
                im = raw.resize((SCREEN_W, SCREEN_H), Image.Resampling.LANCZOS)
        else:
            im = Image.new("RGB", (SCREEN_W, SCREEN_H), (14, 14, 16))
        (OUT_DATA / "BG" / f"BG{idx:03d}.RAW").write_bytes(rgb_to_idx(im).tobytes())

    for idx, cp in enumerate(chars):
        with Image.open(PROJECT_ROOT / cp) as raw:
            sp = raw.convert("RGBA")
            bbox = sp.getbbox()
            if bbox:
                sp = sp.crop((bbox[0], 0, bbox[2], sp.height))
            sc = min(180.0 / sp.height, 114.0 / sp.width)
            nw, nh = max(1, round(sp.width * sc)), max(1, round(sp.height * sc))
            sp = sp.resize((nw, nh), Image.Resampling.LANCZOS)
        canvas = Image.new("RGBA", (CH_W, CH_H), (0, 0, 0, 0))
        canvas.alpha_composite(sp, ((CH_W - nw) // 2, CH_H - nh))
        write_sprite_raw(canvas, CH_W, CH_H, OUT_DATA / "CH" / f"CH{idx:03d}.RAW")

    build_font_bin(cps, OUT_DATA / "FONT.BIN")

    def enc(s: str, pool: list[int]) -> tuple[int, int]:
        off = len(pool)
        pool.extend(ord(c) for c in s if c != "\r")
        return off, len(pool) - off

    for loc, fname in (("ja", "STORY_JA.BIN"), ("zh-Hans", "STORY_ZH.BIN")):
        nodes = data["locales"][loc]["nodes"]
        pool: list[int] = []
        nbytes = bytearray()
        for node in nodes:
            bg_id = bg_map.get(node.get("background") or "", -1)
            bgm_id = bgm_map.get(node.get("bgm") or "", -1)
            actors = node.get("actors", [])[:3]
            choices = node.get("choices", [])[:4]
            edges = (node.get("edges", []) + [0] * 4)[:4]
            flags = 1 if node.get("terminal") else 0
            act = bytearray()
            for ai in range(3):
                if ai < len(actors):
                    a = actors[ai]
                    cid = ch_map.get(a.get("path") or "", -1)
                    px = int(round(a.get("pos_x", 50.0) * 3.2))
                    if len(actors) == 3 and abs(a.get("pos_x", 50.0) - 50.0) < 1.0:
                        px = THREE_ACTOR_SLOTS[ai]
                    act += struct.pack("<hhhBB", cid, px, SCREEN_H, ACTOR_FLAG_FLIP if a.get("flip") else 0, 100)
                else:
                    act += struct.pack("<hhhBB", -1, 0, 0, 0, 100)
            so, sl = enc(node.get("speaker") or "", pool)
            to, tl = enc(node.get("text") or "", pool)
            co, cl = [], []
            for ci in range(4):
                o, l = enc(choices[ci], pool) if ci < len(choices) else (0, 0)
                co.append(o); cl.append(l)
            nbytes += struct.pack("<hhBBBB", bg_id, bgm_id, len(actors), len(choices), flags, 0)
            nbytes += act
            nbytes += struct.pack("<4H", *[int(e) & 0xFFFF for e in edges])
            nbytes += struct.pack("<4I4I4I", so, sl, to, tl, *co, *cl)
        hdr = struct.pack("<4s6I", b"MNAV", 1, len(nodes), len(bgs), len(chars), len(bgms), len(pool))
        pbytes = struct.pack(f"<{len(pool)}I", *pool) if pool else b""
        (OUT_DATA / fname).write_bytes(hdr + bytes(nbytes) + pbytes)
    print(f"MS-DOS Assets: {len(bgs)} BGs, {len(chars)} Chars -> {OUT_DATA}")


if __name__ == "__main__":
    main()
