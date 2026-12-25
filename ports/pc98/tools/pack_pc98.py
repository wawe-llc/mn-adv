#!/usr/bin/env python3
"""Pack NEC PC-9801 (Open Watcom 16-bit 640x400 16-color planar) demo assets into build/pc98/DATA/."""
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
OUT_DATA = ROOT / "build" / "pc98" / "DATA"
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
    "製品版のご案内", "無料体験版（第1・2章）は終了です", "右のQRコードをスキャン：",
    "完整版指引", "免费体验版（第1–2章）结束", "请扫描右侧二维码访问官网：",
    PROJECT_URL, "0123456789/:-.",
]

SCREEN_W, SCREEN_H = 640, 400
QR_SIZE = 160
GLYPH_CELL = 16

# 16 curated 4-bit analog RGB colors for PC-9801
PC98_PAL = [
    (0, 0, 0),       # 0 black
    (2, 5, 8),       # 1 deep indigo
    (15, 14, 13),    # 2 parchment paper
    (13, 14, 15),    # 3 selected highlight
    (13, 10, 5),     # 4 gold
    (6, 10, 14),     # 5 sky blue
    (5, 9, 5),       # 6 steppe green
    (9, 6, 4),       # 7 earth brown
    (11, 3, 3),      # 8 crimson
    (14, 11, 9),     # 9 warm skin
    (8, 8, 8),       # 10 slate gray
    (2, 2, 1),       # 11 dark ink
    (9, 12, 15),     # 12 light blue
    (12, 11, 8),     # 13 sand
    (4, 4, 5),       # 14 shadow gray
    (15, 15, 15),    # 15 white
]
PAL_RGB8 = np.array([[r * 17, g * 17, b * 17] for r, g, b in PC98_PAL], dtype=np.int16)


def img_to_pc98_planar(img: Image.Image) -> bytes:
    arr = np.asarray(img.convert("RGB").resize((SCREEN_W, SCREEN_H), Image.Resampling.LANCZOS), dtype=np.int16)
    # Fast nearest-neighbor match to 16 curated colors
    flat = arr.reshape(-1, 3)
    dists = np.sum((flat[:, None, :] - PAL_RGB8[None, :, :]) ** 2, axis=2)
    idx = np.argmin(dists, axis=1).astype(np.uint8).reshape(SCREEN_H, SCREEN_W // 8, 8)
    planes = bytearray()
    for p in range(4):
        bit = (idx >> p) & 1
        packed = np.packbits(bit, axis=2).reshape(SCREEN_H * (SCREEN_W // 8))
        planes.extend(packed.tobytes())
    return bytes(planes)


def build_title_bg() -> Image.Image:
    with Image.open(TITLE_BG_SRC) as raw:
        bg = raw.convert("RGBA").resize((SCREEN_W, SCREEN_H), Image.Resampling.LANCZOS)
    if TITLE_LOGO_SRC.is_file():
        with Image.open(TITLE_LOGO_SRC) as raw:
            lg = raw.convert("RGBA")
            lg.thumbnail((340, 136), Image.Resampling.LANCZOS)
            bg.alpha_composite(lg, ((SCREEN_W - lg.width) // 2, 24))
    return bg.convert("RGB")


def render_chapter_title(chapter_num: int) -> Image.Image:
    canvas = Image.new("RGB", (SCREEN_W, SCREEN_H), (14, 14, 16))
    if CHAPTER_INK_SRC.is_file():
        with Image.open(CHAPTER_INK_SRC) as raw:
            ink = raw.convert("RGBA")
            scale = 260.0 / ink.height
            iw, ih = max(1, round(ink.width * scale)), max(1, round(ink.height * scale))
            ink = ink.resize((iw, ih), Image.Resampling.LANCZOS)
            rgba = canvas.convert("RGBA")
            rgba.alpha_composite(ink, ((SCREEN_W - iw) // 2, (SCREEN_H - ih) // 2))
            canvas = rgba.convert("RGB")
    dr = ImageDraw.Draw(canvas)
    title = "第一話・東風に乗せて" if chapter_num == 1 else "第二話・学堂のひとこま"
    fnt = ImageFont.truetype(str(FONT_MAIN), 28, layout_engine=ImageFont.Layout.BASIC)
    bb = dr.textbbox((0, 0), title, font=fnt)
    dr.text(((SCREEN_W - (bb[2] - bb[0])) // 2, 184), title, font=fnt, fill=(238, 232, 220))
    return canvas


def build_qr_1bpp(out_path: Path) -> None:
    import qrcode
    qr = qrcode.QRCode(version=None, error_correction=qrcode.constants.ERROR_CORRECT_L, box_size=1, border=0)
    qr.add_data(PROJECT_URL)
    qr.make(fit=True)
    m = qr.get_matrix()
    ms = len(m)
    scale = max(1, QR_SIZE // ms)
    qp = ms * scale
    off = (QR_SIZE - qp) // 2
    grid = np.zeros((QR_SIZE, QR_SIZE), dtype=np.uint8)
    for r, row in enumerate(m):
        for c, bit in enumerate(row):
            if bit:
                grid[off + r * scale : off + (r + 1) * scale, off + c * scale : off + (c + 1) * scale] = 1
    out_path.write_bytes(np.packbits(grid, axis=1).tobytes())


def build_font_bin(cps: set[int], out_path: Path) -> None:
    font_main = ImageFont.truetype(str(FONT_MAIN), 15, layout_engine=ImageFont.Layout.BASIC)
    font_fb = ImageFont.truetype(str(FONT_FALLBACK), 15, layout_engine=ImageFont.Layout.BASIC)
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
        adv = max(6, min(GLYPH_CELL, int(round(dr.textlength(ch, font=fnt)))))
        arr = (np.asarray(im, dtype=np.uint8) >= 110).astype(np.uint8)
        body += struct.pack("<B", adv) + np.packbits(arr, axis=1).tobytes()
    out_path.write_bytes(hdr + cp_table + bytes(body))
    print(f"FONT.BIN: {len(sorted_cps)} glyphs (16px 1bpp)")


def main() -> None:
    (OUT_DATA / "BG").mkdir(parents=True, exist_ok=True)
    data = json.loads(EXPORT_JSON.read_text(encoding="utf-8"))
    (OUT_DATA / "PALETTE.BIN").write_bytes(bytes(v for rgb in PC98_PAL for v in rgb))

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

    (OUT_DATA / "TITLEBG.RAW").write_bytes(img_to_pc98_planar(build_title_bg()))
    build_qr_1bpp(OUT_DATA / "STEAMQR.RAW")
    for idx, bg in enumerate(bgs):
        if bg.startswith("chapter-title:"):
            im = render_chapter_title(int(bg.split(":", 1)[1]))
        elif (PROJECT_ROOT / bg).is_file():
            with Image.open(PROJECT_ROOT / bg) as raw:
                im = raw.convert("RGB").copy()
        else:
            im = Image.new("RGB", (SCREEN_W, SCREEN_H), (14, 14, 16))
        (OUT_DATA / "BG" / f"BG{idx:03d}.RAW").write_bytes(img_to_pc98_planar(im))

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
                    px = int(round(a.get("pos_x", 50.0) * 6.4))
                    act += struct.pack("<hhhBB", cid, px, SCREEN_H, 1 if a.get("flip") else 0, 100)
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
    print(f"PC-9801 Assets: {len(bgs)} BGs -> {OUT_DATA}")


if __name__ == "__main__":
    main()
