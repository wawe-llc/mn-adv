#!/usr/bin/env python3
"""Pack Nintendo 3DS RomFS assets (MC23 story, 14px 2bpp FONT.BIN, 400x240 RGB565 BGs, RGBA8888 actors, WAV audio)."""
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
OUT_DATA = ROOT / "build" / "3ds" / "romfs" / "DATA"
PROJECT_URL = os.environ.get("MN_ADV_PROJECT_URL", "https://mc2.wawe.jp/")

FONT_MAIN = PROJECT_ROOT / "assets" / "fonts" / "NotoSansSC-Regular.otf"
FONT_FALLBACK = PROJECT_ROOT / "assets" / "fonts" / "LiberationSans.ttf"
TITLE_BG_SRC = PROJECT_ROOT / "assets" / "ui" / "title-psd" / "background.jpg"
TITLE_LOGO_SRC = PROJECT_ROOT / "assets" / "ui" / "title-psd" / "logo-r92.png"
TITLE_BGM_SRC = PROJECT_ROOT / "assets" / "audio" / "title-theme.mp3"
CHAPTER_INK_SRC = PROJECT_ROOT / "assets" / "ui" / "chapter-title-ink.png"
SFX_CLICK_SRC = ROOT / "ports" / "shared" / "sfx" / "click1.ogg"
SFX_CONFIRM_SRC = ROOT / "ports" / "shared" / "sfx" / "mouseclick1.ogg"

EXTRA_UI = [
    "mn-adv Demo (Ch.1-2)",
    "はじめから", "つづきから", "言語：日本語", "製品版 (QR)",
    "开始游戏", "继续游戏", "语言：简体中文", "完整版 (QR)",
    "ゲームに戻る", "SD にセーブ", "SD からロード", "言語切替", "タイトルへ",
    "继续游戏", "存档到 SD", "从 SD 读档", "切换语言", "返回标题",
    "A/タッチ:決定  X:保存  Y:言語  START:メニュー",
    "A/触摸:推进  X:存档  Y:语言  START:菜单",
    "セーブしました", "ロードしました", "セーブがありません",
    "已存档", "已读档", "未找到存档",
    "製品版のご案内", "無料体験版はここまで。", "QRで公式サイトへ：",
    "完整版指引", "免费体验版至此结束。", "扫码访问官方网站：",
    PROJECT_URL, "0123456789/:-.",
]

ACTOR_FLAG_FLIP = 0x01
THREE_ACTOR_SLOTS = (80, 200, 320)


def img_to_rgb565_le(img: Image.Image) -> bytes:
    arr = np.asarray(img.convert("RGB"), dtype=np.uint16)
    val = ((arr[:, :, 0] >> 3) << 11) | ((arr[:, :, 1] >> 2) << 5) | (arr[:, :, 2] >> 3)
    return val.astype("<u2").tobytes()


def render_chapter_title(chapter_num: int) -> Image.Image:
    canvas = Image.new("RGB", (400, 240), (14, 14, 16))
    if CHAPTER_INK_SRC.is_file():
        with Image.open(CHAPTER_INK_SRC) as raw:
            ink = raw.convert("RGBA")
            scale = 180.0 / ink.height
            iw, ih = max(1, round(ink.width * scale)), max(1, round(ink.height * scale))
            ink = ink.resize((iw, ih), Image.Resampling.LANCZOS)
            rgba = canvas.convert("RGBA")
            rgba.alpha_composite(ink, ((400 - iw) // 2, (240 - ih) // 2))
            canvas = rgba.convert("RGB")
    draw = ImageDraw.Draw(canvas)
    title = "第一話・東風に乗せて" if chapter_num == 1 else "第二話・学堂のひとこま"
    try:
        font = ImageFont.truetype(str(FONT_MAIN), 16, layout_engine=ImageFont.Layout.BASIC)
        bb = draw.textbbox((0, 0), title, font=font)
        draw.text(((400 - (bb[2] - bb[0])) // 2, 112), title, font=font, fill=(238, 232, 220))
    except Exception:
        pass
    return canvas


def write_char_raw(src_path: Path, out_path: Path) -> None:
    with Image.open(src_path) as raw:
        sp = raw.convert("RGBA")
        bbox = sp.getbbox()
        if bbox:
            sp = sp.crop((bbox[0], 0, bbox[2], sp.height))
        scale = min(216.0 / sp.height, 176.0 / sp.width)
        nw, nh = max(1, round(sp.width * scale)), max(1, round(sp.height * scale))
        sp = sp.resize((nw, nh), Image.Resampling.LANCZOS)
    canvas = Image.new("RGBA", (180, 228), (0, 0, 0, 0))
    canvas.alpha_composite(sp, ((180 - nw) // 2, 228 - nh))
    out_path.write_bytes(canvas.tobytes())


def build_qr_raw(out_path: Path) -> None:
    import qrcode
    qr = qrcode.QRCode(version=None, error_correction=qrcode.constants.ERROR_CORRECT_M, box_size=1, border=0)
    qr.add_data(PROJECT_URL)
    qr.make(fit=True)
    m = qr.get_matrix()
    ms = len(m)
    scale = 4
    qp = ms * scale
    box = 120
    off = (box - qp) // 2
    img = Image.new("RGB", (box, box), (255, 255, 255))
    d = ImageDraw.Draw(img)
    d.rectangle((0, 0, box - 1, box - 1), outline=(40, 76, 125), width=2)
    for r, row in enumerate(m):
        for c, bit in enumerate(row):
            if bit:
                d.rectangle((off + c * scale, off + r * scale, off + (c + 1) * scale - 1, off + (r + 1) * scale - 1), fill=(0, 0, 0))
    out_path.write_bytes(img_to_rgb565_le(img))


def build_font_bin(cps: set[int], out_path: Path) -> None:
    font_main = ImageFont.truetype(str(FONT_MAIN), 13, layout_engine=ImageFont.Layout.BASIC)
    font_fb = ImageFont.truetype(str(FONT_FALLBACK), 13, layout_engine=ImageFont.Layout.BASIC)
    sorted_cps = sorted(cp for cp in cps if cp >= 32)
    hdr = struct.pack("<4s3I", b"MC2F", 1, len(sorted_cps), 14)
    cp_table = b"".join(struct.pack("<I", cp) for cp in sorted_cps)
    body = bytearray()
    for cp in sorted_cps:
        ch = chr(cp)
        im = Image.new("L", (14, 14), 0)
        dr = ImageDraw.Draw(im)
        fnt = font_main if cp > 127 else font_fb
        dr.text((0, 0), ch, font=fnt, fill=255)
        adv = max(4, min(14, int(round(dr.textlength(ch, font=fnt)))))
        px = list(im.tobytes())
        packed = bytearray(49)
        for i, val in enumerate(px):
            lv = 3 if val >= 192 else (2 if val >= 120 else (1 if val >= 48 else 0))
            packed[i >> 2] |= lv << (6 - ((i & 3) << 1))
        body += struct.pack("<BbbB", adv, 0, 0, 0) + packed
    out_path.write_bytes(hdr + cp_table + bytes(body))
    print(f"FONT.BIN: {len(sorted_cps)} glyphs ({(len(hdr)+len(cp_table)+len(body))/1024:.1f} KiB)")


def convert_wav(src: Path, dst: Path) -> None:
    dst.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        ["ffmpeg", "-y", "-i", str(src), "-ar", "22050", "-ac", "1", "-acodec", "pcm_s16le", str(dst)],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )


def main() -> None:
    for sub in ("BG", "CH", "BGM", "SFX"):
        (OUT_DATA / sub).mkdir(parents=True, exist_ok=True)
    data = json.loads(EXPORT_JSON.read_text(encoding="utf-8"))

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
            for field in (node.get("speaker") or "", node.get("text") or ""):
                cps.update(ord(c) for c in field)
            for ch in node.get("choices", []):
                cps.update(ord(c) for c in ch)

    with Image.open(TITLE_BG_SRC) as im:
        (OUT_DATA / "TITLEBG.RAW").write_bytes(img_to_rgb565_le(im.resize((400, 240), Image.Resampling.LANCZOS)))
    with Image.open(TITLE_LOGO_SRC) as im:
        logo = im.convert("RGBA")
        logo.thumbnail((260, 104), Image.Resampling.LANCZOS)
        canvas = Image.new("RGBA", (260, 104), (0, 0, 0, 0))
        canvas.alpha_composite(logo, ((260 - logo.width) // 2, (104 - logo.height) // 2))
        (OUT_DATA / "TITLELG.RAW").write_bytes(canvas.tobytes())
    build_qr_raw(OUT_DATA / "STEAMQR.RAW")

    for idx, bg in enumerate(bgs):
        if bg.startswith("chapter-title:"):
            img = render_chapter_title(int(bg.split(":", 1)[1]))
        elif (PROJECT_ROOT / bg).is_file():
            with Image.open(PROJECT_ROOT / bg) as im:
                img = im.resize((400, 240), Image.Resampling.LANCZOS)
        else:
            img = Image.new("RGB", (400, 240), (14, 14, 16))
        (OUT_DATA / "BG" / f"BG{idx:03d}.RAW").write_bytes(img_to_rgb565_le(img))

    for idx, cp in enumerate(chars):
        write_char_raw(PROJECT_ROOT / cp, OUT_DATA / "CH" / f"CH{idx:03d}.RAW")

    build_font_bin(cps, OUT_DATA / "FONT.BIN")

    convert_wav(TITLE_BGM_SRC, OUT_DATA / "BGM" / "TITLE.WAV")
    for idx, bgm in enumerate(bgms):
        convert_wav(PROJECT_ROOT / bgm, OUT_DATA / "BGM" / f"B{idx:02d}.WAV")
    convert_wav(SFX_CLICK_SRC, OUT_DATA / "SFX" / "CLICK.WAV")
    convert_wav(SFX_CONFIRM_SRC, OUT_DATA / "SFX" / "CONFIRM.WAV")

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
                    px = int(round(a.get("pos_x", 50.0) * 4.0))
                    if len(actors) == 3 and abs(a.get("pos_x", 50.0) - 50.0) < 1.0:
                        px = THREE_ACTOR_SLOTS[ai]
                    act += struct.pack("<hhhBB", cid, px, 240, ACTOR_FLAG_FLIP if a.get("flip") else 0, 100)
                else:
                    act += struct.pack("<hhhBB", -1, 0, 0, 0, 100)

            sp_off, sp_len = enc(node.get("speaker") or "", pool)
            tx_off, tx_len = enc(node.get("text") or "", pool)
            ch_offs, ch_lens = [], []
            for ci in range(4):
                co, cl = enc(choices[ci], pool) if ci < len(choices) else (0, 0)
                ch_offs.append(co); ch_lens.append(cl)

            nbytes += struct.pack("<hhBBBB", bg_id, bgm_id, len(actors), len(choices), flags, 0)
            nbytes += act
            nbytes += struct.pack("<4H", *[int(e) & 0xFFFF for e in edges])
            nbytes += struct.pack("<4I4I4I", sp_off, sp_len, tx_off, tx_len, *ch_offs, *ch_lens)

        hdr = struct.pack("<4s6I", b"MC23", 1, len(nodes), len(bgs), len(chars), len(bgms), len(pool))
        pbytes = struct.pack(f"<{len(pool)}I", *pool) if pool else b""
        (OUT_DATA / fname).write_bytes(hdr + bytes(nbytes) + pbytes)
        print(f"{fname}: {len(nodes)} nodes, {len(pool)} cps")

    print(f"3DS Assets: {len(bgs)} BGs, {len(chars)} Chars, {len(bgms)} BGMs -> {OUT_DATA}")


if __name__ == "__main__":
    main()
