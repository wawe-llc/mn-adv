#!/usr/bin/env python3
"""Pack Sega Saturn assets (big-endian MC2S story, 12x12 2bpp FONT.BIN, RGB1555 BGs, 8-bit CLUT actors, CD-DA WAVs)."""
from __future__ import annotations

import json
import os
import struct
import subprocess
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[3]
PROJECT_ROOT = Path(os.environ.get("MN_ADV_PROJECT_DIR", str(ROOT / "examples" / "mongolian-wind-demo")))
EXPORT_JSON = ROOT / "build" / "retro" / "free-demo.json"
CD_ROOT = ROOT / "build" / "saturn" / "cd_root"
AUDIO_DIR = ROOT / "build" / "saturn" / "audio_tracks"

PROJECT_URL = os.environ.get("MN_ADV_PROJECT_URL", "https://mc2.wawe.jp/")
FONT_MAIN = PROJECT_ROOT / "assets" / "fonts" / "NotoSansSC-Regular.otf"
FONT_FALLBACK = PROJECT_ROOT / "assets" / "fonts" / "LiberationSans.ttf"
TITLE_BG_SRC = PROJECT_ROOT / "assets" / "ui" / "title-psd" / "background.jpg"
TITLE_LOGO_SRC = PROJECT_ROOT / "assets" / "ui" / "title-psd" / "logo-r92.png"
TITLE_BGM_SRC = PROJECT_ROOT / "assets" / "audio" / "title-theme.mp3"
CHAPTER_INK_SRC = PROJECT_ROOT / "assets" / "ui" / "chapter-title-ink.png"

ACTOR_FLAG_FLIP = 0x01
THREE_ACTOR_SLOTS = (60, 160, 260)

EXTRA_UI = [
    "はじめから", "つづきから", "言語：日本語", "製品版 (QR)",
    "开始游戏", "继续游戏", "语言：简体中文", "完整版 (QR)",
    "ゲームに戻る", "セーブ", "ロード", "言語切替", "タイトルへ",
    "继续游戏", "存档", "读档", "切换语言", "返回标题",
    "A/C:決定  B:非表示  X:保存  Y:言語  START:メニュー",
    "A/C:推进  B:隐藏  X:存档  Y:语言  START:菜单",
    "セーブしました", "ロードしました", "セーブがありません",
    "已存档", "已读档", "未找到存档",
    "製品版のご案内", "無料体験版（第1・2章）", "はここまでです。", "QRコードで公式サイトへ：",
    "完整版指引", "免费体验版（第1–2章）", "至此结束。", "请扫码访问官方网站：",
    PROJECT_URL, "0123456789/:-.",
]


def rgb1555(r: int, g: int, b: int, alpha: int = 1) -> int:
    return ((alpha & 1) << 15) | ((b >> 3) << 10) | ((g >> 3) << 5) | (r >> 3)


def img_to_rgb1555_be(img: Image.Image, transparent_zero: bool = False) -> bytes:
    arr = np.asarray(img.convert("RGBA"), dtype=np.uint16)
    r = arr[:, :, 0] >> 3
    g = arr[:, :, 1] >> 3
    b = arr[:, :, 2] >> 3
    a = arr[:, :, 3]
    val = np.where(a >= 128, (1 << 15) | (b << 10) | (g << 5) | r, 0).astype(">u2")
    if not transparent_zero:
        val = ((1 << 15) | (b << 10) | (g << 5) | r).astype(">u2")
    return val.tobytes()


def write_char_sat(src_path: Path, out_path: Path) -> None:
    with Image.open(src_path) as raw:
        sp = raw.convert("RGBA")
        bbox = sp.getbbox()
        if bbox:
            sp = sp.crop((bbox[0], 0, bbox[2], sp.height))
        scale = min(204.0 / sp.height, 156.0 / sp.width)
        nw, nh = max(1, round(sp.width * scale)), max(1, round(sp.height * scale))
        sp = sp.resize((nw, nh), Image.Resampling.LANCZOS)
    canvas = Image.new("RGBA", (160, 216), (0, 0, 0, 0))
    canvas.alpha_composite(sp, ((160 - nw) // 2, 216 - nh))
    arr = np.asarray(canvas, dtype=np.uint8)
    opaque = arr[:, :, 3] >= 96
    rgb_img = Image.fromarray(arr[:, :, :3], mode="RGB")
    q = rgb_img.quantize(colors=255, method=Image.Quantize.MEDIANCUT)
    pal_raw = q.getpalette() or []
    if len(pal_raw) < 255 * 3:
        pal_raw = list(pal_raw) + [0] * (255 * 3 - len(pal_raw))
    pal = bytearray(struct.pack(">H", 0x0000))
    for i in range(255):
        r, g, b = pal_raw[i * 3 : i * 3 + 3]
        pal += struct.pack(">H", rgb1555(r, g, b, 1))
    idx = np.where(opaque, np.asarray(q, dtype=np.uint8) + 1, 0).astype(np.uint8)
    out_path.write_bytes(bytes(pal) + idx.tobytes())


def build_qr_raw(out_path: Path) -> None:
    import qrcode
    qr = qrcode.QRCode(version=None, error_correction=qrcode.constants.ERROR_CORRECT_M, box_size=1, border=0)
    qr.add_data(PROJECT_URL)
    qr.make(fit=True)
    m = qr.get_matrix()
    ms = len(m)
    scale = 4
    qp = ms * scale
    box = 112
    off = (box - qp) // 2
    img = Image.new("RGB", (box, box), (255, 255, 255))
    d = ImageDraw.Draw(img)
    d.rectangle((0, 0, box - 1, box - 1), outline=(40, 76, 125), width=2)
    for r, row in enumerate(m):
        for c, bit in enumerate(row):
            if bit:
                d.rectangle((off + c * scale, off + r * scale, off + (c + 1) * scale - 1, off + (r + 1) * scale - 1), fill=(0, 0, 0))
    out_path.write_bytes(img_to_rgb1555_be(img, transparent_zero=False))


def build_font_bin(cps: set[int], out_path: Path) -> tuple[list[int], dict[int, int]]:
    font_main = ImageFont.truetype(str(FONT_MAIN), 11, layout_engine=ImageFont.Layout.BASIC)
    font_fb = ImageFont.truetype(str(FONT_FALLBACK), 11, layout_engine=ImageFont.Layout.BASIC)
    sorted_cps = sorted(cp for cp in cps if cp >= 32 and cp != 0xFFFF)
    cp_to_idx = {cp: i for i, cp in enumerate(sorted_cps)}
    hdr = struct.pack(">4s3I", b"MC2F", 1, len(sorted_cps), 12)
    cp_table = b"".join(struct.pack(">I", cp) for cp in sorted_cps)
    glyph_bytes = bytearray()
    for cp in sorted_cps:
        ch = chr(cp)
        im = Image.new("L", (12, 12), 0)
        dr = ImageDraw.Draw(im)
        fnt = font_main if cp > 127 else font_fb
        dr.text((0, 0), ch, font=fnt, fill=255)
        adv = max(4, min(12, int(round(dr.textlength(ch, font=fnt)))))
        px = list(im.getdata())
        packed = bytearray(36)
        for i, val in enumerate(px):
            lv = 3 if val >= 192 else (2 if val >= 120 else (1 if val >= 48 else 0))
            packed[i >> 2] |= lv << (6 - ((i & 3) << 1))
        glyph_bytes += struct.pack(">BbbB", adv, 0, 0, 0) + packed
    out_path.write_bytes(hdr + cp_table + bytes(glyph_bytes))
    return sorted_cps, cp_to_idx


def render_chapter_title(chapter_num: int) -> Image.Image:
    canvas = Image.new("RGB", (320, 240), (14, 14, 16))
    if CHAPTER_INK_SRC.is_file():
        with Image.open(CHAPTER_INK_SRC) as raw:
            ink = raw.convert("RGBA")
            scale = 170.0 / ink.height
            iw, ih = max(1, round(ink.width * scale)), max(1, round(ink.height * scale))
            ink = ink.resize((iw, ih), Image.Resampling.LANCZOS)
            rgba = canvas.convert("RGBA")
            rgba.alpha_composite(ink, ((320 - iw) // 2, (240 - ih) // 2))
            canvas = rgba.convert("RGB")
    draw = ImageDraw.Draw(canvas)
    title = "第一話・東風に乗せて" if chapter_num == 1 else "第二話・学堂のひとこま"
    try:
        font = ImageFont.truetype(str(FONT_MAIN), 14, layout_engine=ImageFont.Layout.BASIC)
        bb = draw.textbbox((0, 0), title, font=font)
        draw.text(((320 - (bb[2] - bb[0])) // 2, 112), title, font=font, fill=(238, 232, 220))
    except Exception:
        pass
    return canvas


def main() -> None:
    CD_ROOT.mkdir(parents=True, exist_ok=True)
    AUDIO_DIR.mkdir(parents=True, exist_ok=True)
    data = json.loads(EXPORT_JSON.read_text(encoding="utf-8"))

    bgs: list[str] = []
    chars: list[str] = []
    bgms: list[str] = []
    bg_map: dict[str, int] = {}
    ch_map: dict[str, int] = {}
    bgm_map: dict[str, int] = {}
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
            for field in (node.get("speaker") or "", node.get("text") or ""):
                cps.update(ord(c) for c in field)
            for ch in node.get("choices", []):
                cps.update(ord(c) for c in ch)

    # Title art & QR
    with Image.open(TITLE_BG_SRC) as im:
        (CD_ROOT / "TITLEBG.RAW").write_bytes(img_to_rgb1555_be(im.resize((320, 240), Image.Resampling.LANCZOS)))
    with Image.open(TITLE_LOGO_SRC) as im:
        logo = im.convert("RGBA")
        logo.thumbnail((240, 96), Image.Resampling.LANCZOS)
        canvas = Image.new("RGBA", (240, 96), (0, 0, 0, 0))
        canvas.alpha_composite(logo, ((240 - logo.width) // 2, (96 - logo.height) // 2))
        (CD_ROOT / "TITLELG.RAW").write_bytes(img_to_rgb1555_be(canvas, transparent_zero=True))
    build_qr_raw(CD_ROOT / "STEAMQR.RAW")

    # Backgrounds & characters
    for idx, bg in enumerate(bgs):
        if bg.startswith("chapter-title:"):
            ch_num = int(bg.split(":", 1)[1])
            (CD_ROOT / f"BG{idx:03d}.RAW").write_bytes(img_to_rgb1555_be(render_chapter_title(ch_num)))
        elif (PROJECT_ROOT / bg).is_file():
            with Image.open(PROJECT_ROOT / bg) as im:
                (CD_ROOT / f"BG{idx:03d}.RAW").write_bytes(img_to_rgb1555_be(im.resize((320, 240), Image.Resampling.LANCZOS)))
        else:
            (CD_ROOT / f"BG{idx:03d}.RAW").write_bytes(img_to_rgb1555_be(Image.new("RGB", (320, 240), (14, 14, 16))))
    for idx, cp in enumerate(chars):
        write_char_sat(PROJECT_ROOT / cp, CD_ROOT / f"CH{idx:03d}.SAT")

    # Font
    sorted_cps, cp_to_idx = build_font_bin(cps, CD_ROOT / "FONT.BIN")

    # Story binaries (big-endian MC2S)
    def encode_str(s: str, pool: list[int]) -> tuple[int, int]:
        off = len(pool)
        for ch in s:
            if ch == "\n":
                pool.append(0xFFFF)
            elif ch == "\r":
                continue
            else:
                gi = cp_to_idx.get(ord(ch))
                if gi is not None:
                    pool.append(gi)
        return off, len(pool) - off

    for loc, fname in (("ja", "STORYJA.BIN"), ("zh-Hans", "STORYZH.BIN")):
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

            act_bytes = bytearray()
            for ai in range(3):
                if ai < len(actors):
                    a = actors[ai]
                    cid = ch_map.get(a.get("path") or "", -1)
                    px = int(round(a.get("pos_x", 50.0) * 3.2))
                    if len(actors) == 3 and abs(a.get("pos_x", 50.0) - 50.0) < 1.0:
                        px = THREE_ACTOR_SLOTS[ai]
                    py = 240
                    af = ACTOR_FLAG_FLIP if a.get("flip") else 0
                    act_bytes += struct.pack(">hhhBB", cid, px, py, af, 100)
                else:
                    act_bytes += struct.pack(">hhhBB", -1, 0, 0, 0, 100)

            sp_off, sp_len = encode_str(node.get("speaker") or "", pool)
            tx_off, tx_len = encode_str(node.get("text") or "", pool)
            ch_offs, ch_lens = [], []
            for ci in range(4):
                if ci < len(choices):
                    co, cl = encode_str(choices[ci], pool)
                else:
                    co, cl = 0, 0
                ch_offs.append(co); ch_lens.append(cl)

            nbytes += struct.pack(">hhBBBB", bg_id, bgm_id, len(actors), len(choices), flags, 0)
            nbytes += act_bytes
            nbytes += struct.pack(">4H", *[int(e) & 0xFFFF for e in edges])
            nbytes += struct.pack(">II4I", sp_off, tx_off, *ch_offs)
            nbytes += struct.pack(">HH4H", sp_len, tx_len, *ch_lens)

        hdr = struct.pack(">4s6I", b"MC2S", 1, len(nodes), len(bgs), len(chars), len(bgms), len(pool))
        pool_bytes = struct.pack(f">{len(pool)}H", *pool) if pool else b""
        (CD_ROOT / fname).write_bytes(hdr + bytes(nbytes) + pool_bytes)
        print(f"{fname}: {len(nodes)} nodes, {len(pool)} indices ({(len(hdr)+len(nbytes)+len(pool_bytes))/1024:.1f} KiB)")

    # CD-DA placeholder TOC (track FADs populated once ISO layout is finalized)
    toc_entries = [(0, 0)] * 16
    (CD_ROOT / "BGMTOC.BIN").write_bytes(
        struct.pack(">4sI", b"BTOC", 0) + b"".join(struct.pack(">II", a, b) for a, b in toc_entries)
    )

    # Convert BGM tracks to 44.1 kHz stereo WAV for CD-DA track generation
    for idx, src in enumerate([TITLE_BGM_SRC] + [PROJECT_ROOT / p for p in bgms]):
        out_wav = AUDIO_DIR / f"T{idx + 2:02d}.wav"
        subprocess.run(
            ["ffmpeg", "-y", "-i", str(src), "-ar", "44100", "-ac", "2", "-f", "wav", str(out_wav)],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )

    print(f"Saturn Assets: {len(bgs)} BGs, {len(chars)} Chars, {len(bgms)} BGMs, {len(sorted_cps)} glyphs -> {CD_ROOT}")


if __name__ == "__main__":
    main()
