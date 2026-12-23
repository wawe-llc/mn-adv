#!/usr/bin/env python3
"""Pack GBA Free Edition assets into build/gba/pack/assets_pack.bin (MC2G)."""
from __future__ import annotations

import os
import json
import struct
import subprocess
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[3]
PROJECT_ROOT = Path(os.environ.get("MN_ADV_PROJECT_DIR", str(ROOT / "examples" / "mongolian-wind-demo")))
EXPORT_JSON = ROOT / "build" / "retro" / "free-demo.json"
PACK_DIR = ROOT / "build" / "gba" / "pack"
PREVIEW_DIR = ROOT / "build" / "gba" / "preview"

STEAM_STORE_URL = os.environ.get("MN_ADV_PROJECT_URL", "https://mc2.wawe.jp/")
STEAM_QR_URL = os.environ.get("MN_ADV_PROJECT_URL", "https://mc2.wawe.jp/")

FONT_MAIN = PROJECT_ROOT / "assets" / "fonts" / "NotoSansSC-Regular.otf"
FONT_FALLBACK = PROJECT_ROOT / "assets" / "fonts" / "LiberationSans.ttf"
TITLE_BG_SRC = PROJECT_ROOT / "assets" / "ui" / "title-psd" / "background.jpg"
TITLE_LOGO_SRC = PROJECT_ROOT / "assets" / "ui" / "title-psd" / "logo-r92.png"
TITLE_BGM_SRC = PROJECT_ROOT / "assets" / "audio" / "title-theme.mp3"
CHAPTER_INK_SRC = PROJECT_ROOT / "assets" / "ui" / "chapter-title-ink.png"
SFX_CLICK_SRC = ROOT / "ports" / "shared" / "sfx" / "click1.ogg"
SFX_CONFIRM_SRC = ROOT / "ports" / "shared" / "sfx" / "mouseclick1.ogg"

GBA_AUDIO_RATE = 13379  # Matches 16777216 / 1254 = 13378.96 Hz (224 samples/VBlank)

ID_STORY_JA = 0x0001
ID_STORY_ZH = 0x0002
ID_FONT_11  = 0x0003
ID_FONT_8   = 0x0004
ID_TITLEBG  = 0x0005
ID_TITLELG  = 0x0006
ID_STEAMQR  = 0x0007
ID_BG_BASE  = 0x0100
ID_CH_BASE  = 0x0200
ID_BGM_BASE = 0x0300
ID_SFX_BASE = 0x0400

ACTOR_FLAG_FLIP   = 0x01
ACTOR_FLAG_DIMMED = 0x02
ACTOR_FLAG_FRONT  = 0x04
ACTOR_FLAG_PROP   = 0x08

THREE_ACTOR_SLOTS = (44, 120, 196)

SPEAKER_TO_ACTOR_ID = {
    "ビリグマー": "biligema",
    "毕力格玛": "biligema",
    "ナラ": "tana",
    "娜仁": "tana",
    "グンサンノルブ王": "gongwang",
    "贡桑诺尔布": "gongwang",
    "福晋（フジン）": "fujin",
    "福晋": "fujin",
    "茶館の主人": "laoban",
    "茶馆老板": "laoban",
    "ジャクチドスチン": "zhaqi",
    "扎奇斯钦": "zhaqi",
    "ロブサンチョジュル": "zhaba",
    "罗布桑车珠尔": "zhaba",
    "希中和（シジョンホ）": "xizhonghe",
    "希中和": "xizhonghe",
    "少年": "xizhonghe",
    "男孩": "xizhonghe",
    "シリサハラ": "xiba",
    "希里萨嘎拉": "xiba",
    "中年の男": "xiba",
    "中年男子": "xiba",
    "于潔清（ ユジエチン）": "yujieqing",
    "于洁清": "yujieqing",
    "少女": "yujieqing",
    "女孩": "yujieqing",
    "校長": "xiaozhang",
    "和什格巴图": "xiaozhang",
    "河原操子（かわはら\u3000みさこ）": "heyuan",
    "河原操子": "heyuan",
    "楊徳新（ヤンドゥシン）": "yang",
    "杨德新": "yang",
    "気弱な少年": "yang",
    "気弱な生徒": "yang",
    "胆小的学生": "yang",
    "胆小的男孩": "yang",
    "篤多博（ドゥドゥオボ）": "du",
    "笃多博": "du",
    "高慢な少年": "du",
    "高傲的男孩": "du",
    "保護者A": "jiazhang",
    "保護者B": "jiazhang",
    "保護者C": "jiazhang",
    "保護者D": "jiazhang",
    "家长甲": "jiazhang",
    "家长乙": "jiazhang",
    "家长丙": "jiazhang",
    "家长丁": "jiazhang",
    "常連客A": "changkea",
    "常客a": "changkea",
    "黒い人影A": "changkea",
    "黑影甲": "changkea",
    "常連客B": "changkeb",
    "常客b": "changkeb",
    "黒い人影B": "changkeb",
    "黑影乙": "changkeb",
    "常連客C": "changkec",
    "常客c": "changkec",
    "初めての客A": "xinke",
    "新客a": "xinke",
}

EXTRA_UI_STRINGS_MAIN = [
    "GBA Free Edition (Ch.1-2)",
    "はじめから",
    "つづきから",
    "言語：日本語",
    "Steam 製品版 (QR)",
    "开始游戏",
    "继续游戏",
    "语言：简体中文",
    "Steam 完整版 (QR)",
    "PAUSE MENU",
    "ゲームに戻る",
    "SRAM にセーブ",
    "SRAM からロード",
    "言語切替：日/中",
    "タイトルへ戻る",
    "继续游戏",
    "保存至 SRAM",
    "读取 SRAM 存档",
    "切换语言：日/中",
    "返回标题界面",
    "SRAM に保存しました",
    "SRAM から読み込みました",
    "セーブデータがありません",
    "已保存至 SRAM",
    "已读取 SRAM 存档",
    "未找到 SRAM 存档",
    "Steam 製品版案内",
    "無料体験版(1-2章)は",
    "ここまでです。",
    "第3章以降の物語や",
    "高画質CG・全6言語・",
    "実績は製品版にて!",
    "QR読取でストアへ。",
    "Steam 完整版指引",
    "免费体验版(1-2章)",
    "至此结束。",
    "第3章起完整剧情与",
    "高清CG・6国语言・",
    "成就尽在完整版!",
    "扫码前往商店主页。",
    "▼",
]

EXTRA_UI_STRINGS_MINI = [
    "GBA Free Edition (Ch.1-2)",
    "A:次 B:隠 L:頁 X/R:保存 Y/SEL:言 ST:MENU",
    "A:进 B:隐 L:页 R:存 SEL:语 ST:菜单",
    "A/B/START:戻る  SELECT:言語",
    "A/B/START:返回  SELECT:语言",
    "https://mc2.wawe.jp/",
    "0123456789/[]▶▼",
]

IMA_INDEX_TABLE = [-1, -1, -1, -1, 2, 4, 6, 8, -1, -1, -1, -1, 2, 4, 6, 8]
IMA_STEP_TABLE = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31,
    34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130, 143,
    157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658,
    724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499, 2749, 3024,
    3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442, 11487, 12635, 13899,
    15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
]


def lz77_compress(data: bytes) -> bytes:
    """Compress bytes into GBA BIOS-compatible LZ77 format (0x10 header)."""
    n = len(data)
    out = bytearray(struct.pack("<I", 0x10 | (n << 8)))
    pos = 0
    window = 4096
    max_len = 18

    # Hash table mapping 3-byte sequences to recent positions for fast compression
    ht: dict[bytes, list[int]] = {}
    while pos < n:
        flag_pos = len(out)
        out.append(0)
        flags = 0
        for bit in range(8):
            if pos >= n:
                break
            best_len = 0
            best_disp = 0
            if pos + 3 <= n:
                key = data[pos:pos + 3]
                candidates = ht.get(key)
                if candidates:
                    limit_min = max(0, pos - window)
                    # Search newest candidates first
                    for cand in reversed(candidates):
                        if cand < limit_min:
                            break
                        disp = pos - cand
                        if disp < 1:
                            continue
                        ml = 3
                        max_avail = min(max_len, n - pos)
                        while ml < max_avail and data[cand + ml] == data[pos + ml]:
                            ml += 1
                        if ml > best_len:
                            best_len = ml
                            best_disp = disp
                            if best_len == max_len:
                                break
            if best_len >= 3:
                flags |= (0x80 >> bit)
                d = best_disp - 1
                l = best_len - 3
                out.append(((l & 0xF) << 4) | ((d >> 8) & 0xF))
                out.append(d & 0xFF)
                # Index skipped positions
                end_p = min(pos + best_len, n - 2)
                for p in range(pos, end_p):
                    k = data[p:p + 3]
                    lst = ht.setdefault(k, [])
                    lst.append(p)
                    if len(lst) > 16:
                        del lst[0]
                pos += best_len
            else:
                out.append(data[pos])
                if pos + 3 <= n:
                    k = data[pos:pos + 3]
                    lst = ht.setdefault(k, [])
                    lst.append(pos)
                    if len(lst) > 16:
                        del lst[0]
                pos += 1
        out[flag_pos] = flags
    return bytes(out)


def rgb_tuple_to_bgr555(r: int, g: int, b: int) -> int:
    return ((b >> 3) << 10) | ((g >> 3) << 5) | (r >> 3)


def pal_list_to_bgr555_bytes(pal_rgb: list[int], count: int = 256) -> bytes:
    vals = []
    for i in range(count):
        base = i * 3
        if base + 2 < len(pal_rgb):
            vals.append(rgb_tuple_to_bgr555(pal_rgb[base], pal_rgb[base + 1], pal_rgb[base + 2]))
        else:
            vals.append(0)
    return struct.pack(f"<{count}H", *vals)


def cover_crop_240x160(img: Image.Image) -> Image.Image:
    w, h = img.size
    src_ratio = w / h
    dst_ratio = 240.0 / 160.0
    if src_ratio > dst_ratio:
        sh = 160
        sw = max(240, round(160 * src_ratio))
    else:
        sw = 240
        sh = max(160, round(240 / src_ratio))
    resized = img.convert("RGB").resize((sw, sh), Image.Resampling.LANCZOS)
    left = (sw - 240) // 2
    top = (sh - 160) // 2
    return resized.crop((left, top, left + 240, top + 160))


def encode_bg_240x160(src_img: Image.Image) -> bytes:
    rgb = cover_crop_240x160(src_img)
    q = rgb.quantize(colors=256, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.FLOYDSTEINBERG)
    pal_bytes = pal_list_to_bgr555_bytes(q.getpalette() or [], 256)
    px = np.asarray(q, dtype=np.uint8).tobytes()
    assert len(px) == 240 * 160
    return pal_bytes + lz77_compress(px)


def encode_rgba_sprite_255(rgba: Image.Image, top_pad: int, full_h: int) -> bytes:
    """Encode RGBA sprite into 255-color palette (index 0 = transparent) + LZ77 pixels."""
    w, h = rgba.size
    arr = np.asarray(rgba.convert("RGBA"), dtype=np.uint8)
    alpha = arr[:, :, 3] >= 128

    # Quantize RGB using PIL on opaque pixels flattened over neutral background
    rgb_img = Image.fromarray(arr[:, :, :3], "RGB")
    q = rgb_img.quantize(colors=255, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    q_arr = np.asarray(q, dtype=np.uint8)
    pal_src = q.getpalette() or []

    # Shift indices +1 so index 0 is reserved for transparent
    out_px = np.where(alpha, (q_arr.astype(np.uint16) + 1).astype(np.uint8), 0).astype(np.uint8)
    pal_vals = [0]
    for i in range(255):
        base = i * 3
        if base + 2 < len(pal_src):
            pal_vals.append(rgb_tuple_to_bgr555(pal_src[base], pal_src[base + 1], pal_src[base + 2]))
        else:
            pal_vals.append(0)
    hdr = struct.pack("<4H", w, h, top_pad, full_h)
    pal_bytes = struct.pack("<256H", *pal_vals)
    return hdr + pal_bytes + lz77_compress(out_px.tobytes())


def encode_char_asset(src_path: Path) -> tuple[bytes, bool, int]:
    with Image.open(src_path) as raw:
        sp = raw.convert("RGBA")
        orig_w, orig_h = sp.size
        bbox = sp.getbbox()
        is_prop = orig_w > orig_h * 1.2
        if is_prop:
            if bbox:
                sp = sp.crop(bbox)
            scale = min(132.0 / sp.width, 82.0 / sp.height)
            nw = max(1, round(sp.width * scale))
            nh = max(1, round(sp.height * scale))
            sp = sp.resize((nw, nh), Image.Resampling.LANCZOS)
            blob = encode_rgba_sprite_255(sp, 0, nh)
            return blob, True, nw * nh
        else:
            # Preserve vertical top padding for child vs adult stature
            if bbox:
                sp = sp.crop((bbox[0], 0, bbox[2], orig_h))
            scale = min(148.0 / sp.height, 118.0 / sp.width)
            nw = max(1, round(sp.width * scale))
            nh = max(1, round(sp.height * scale))
            sp = sp.resize((nw, nh), Image.Resampling.LANCZOS)
            # Now trim transparent top/bottom rows while remembering top_pad and full_h=nh
            sb = sp.getbbox()
            if sb:
                top_pad = sb[1]
                sp_tight = sp.crop((sb[0], sb[1], sb[2], sb[3]))
            else:
                top_pad = 0
                sp_tight = sp
            tw, th = sp_tight.size
            blob = encode_rgba_sprite_255(sp_tight, top_pad, nh)
            return blob, False, tw * th


def render_chapter_title(chapter_num: int) -> Image.Image:
    canvas = Image.new("RGB", (240, 160), (14, 14, 16))
    if CHAPTER_INK_SRC.is_file():
        with Image.open(CHAPTER_INK_SRC) as raw:
            ink = raw.convert("RGBA")
            scale = 124.0 / ink.height
            iw = max(1, round(ink.width * scale))
            ih = max(1, round(ink.height * scale))
            ink = ink.resize((iw, ih), Image.Resampling.LANCZOS)
            rgba = canvas.convert("RGBA")
            rgba.alpha_composite(ink, ((240 - iw) // 2, (160 - ih) // 2))
            canvas = rgba.convert("RGB")
    draw = ImageDraw.Draw(canvas)
    title = "第一話・東風に乗せて" if chapter_num == 1 else "第二話・学堂のひとこま"
    try:
        font = ImageFont.truetype(str(FONT_MAIN), 13, layout_engine=ImageFont.Layout.BASIC)
        bbox = draw.textbbox((0, 0), title, font=font)
        tw = bbox[2] - bbox[0]
        draw.text(((240 - tw) // 2, 72), title, font=font, fill=(238, 232, 220))
    except Exception:
        pass
    return canvas


def build_steam_qr_blob(png_out: Path) -> bytes:
    import qrcode

    qr = qrcode.QRCode(
        version=None,
        error_correction=qrcode.constants.ERROR_CORRECT_M,
        box_size=1,
        border=0,
    )
    qr.add_data(STEAM_QR_URL)
    qr.make(fit=True)
    matrix = qr.get_matrix()
    m_size = len(matrix)
    assert m_size == 25, f"Expected 25x25 QR matrix for {STEAM_QR_URL}, got {m_size}x{m_size}"
    mod_px = 3
    quiet_px = 3 * mod_px  # 9px white quiet zone (3 modules)
    qr_px = m_size * mod_px  # 75x75
    box = qr_px + quiet_px * 2  # 93x93

    grid = np.zeros((box, box), dtype=np.uint8)
    for r, row in enumerate(matrix):
        for c, bit in enumerate(row):
            if bit:
                y0 = quiet_px + r * mod_px
                x0 = quiet_px + c * mod_px
                grid[y0:y0 + mod_px, x0:x0 + mod_px] = 1

    # Save reference PNG
    png_out.parent.mkdir(parents=True, exist_ok=True)
    img = Image.fromarray(np.where(grid == 1, 0, 255).astype(np.uint8), "L")
    img.save(png_out, "PNG")
    print(f"STEAMQR: matrix={m_size}x{m_size}, qr={qr_px}x{qr_px}, box={box}x{box}, module={mod_px}px")
    return struct.pack("<2H", box, box) + grid.tobytes()


def encode_ima_adpcm(src_path: Path) -> bytes:
    cmd = [
        "ffmpeg", "-y", "-loglevel", "error",
        "-i", str(src_path),
        "-ac", "1", "-ar", str(GBA_AUDIO_RATE),
        "-f", "s16le", "-acodec", "pcm_s16le", "-",
    ]
    pcm_bytes = subprocess.check_output(cmd)
    samples = np.frombuffer(pcm_bytes, dtype="<i2")
    n = len(samples)

    predictor = 0
    step_index = 0
    out = bytearray((n + 1) // 2)

    for i in range(n):
        sample = int(samples[i])
        step = IMA_STEP_TABLE[step_index]
        diff = sample - predictor
        nibble = 0
        if diff < 0:
            nibble = 8
            diff = -diff
        mask = 4
        temp_step = step
        for _ in range(3):
            if diff >= temp_step:
                nibble |= mask
                diff -= temp_step
            temp_step >>= 1
            mask >>= 1

        # Reconstruct exactly as decoder will
        delta = step >> 3
        if nibble & 4:
            delta += step
        if nibble & 2:
            delta += step >> 1
        if nibble & 1:
            delta += step >> 2
        if nibble & 8:
            predictor -= delta
        else:
            predictor += delta
        if predictor > 32767:
            predictor = 32767
        elif predictor < -32768:
            predictor = -32768

        step_index += IMA_INDEX_TABLE[nibble]
        if step_index < 0:
            step_index = 0
        elif step_index > 88:
            step_index = 88

        if (i & 1) == 0:
            out[i >> 1] = nibble
        else:
            out[i >> 1] |= (nibble << 4)

    return struct.pack("<2I", n, len(out)) + bytes(out)


def encode_sfx_s8(src_path: Path) -> bytes:
    cmd = [
        "ffmpeg", "-y", "-loglevel", "error",
        "-i", str(src_path),
        "-ac", "1", "-ar", str(GBA_AUDIO_RATE),
        "-f", "s8", "-acodec", "pcm_s8", "-",
    ]
    raw = subprocess.check_output(cmd)
    return struct.pack("<I", len(raw)) + raw


def build_font_2bit(codepoints: set[int], px_size: int, cell_w: int, cell_h: int) -> bytes:
    """Build compact 2-bit alpha bitmap font (4 pixels/byte, MSB-first or LSB-first)."""
    font_main = ImageFont.truetype(str(FONT_MAIN), px_size, layout_engine=ImageFont.Layout.BASIC)
    font_fb = ImageFont.truetype(str(FONT_FALLBACK), px_size, layout_engine=ImageFont.Layout.BASIC)
    sorted_cps = sorted(codepoints)
    ascent, _ = font_main.getmetrics()
    baseline = min(cell_h - 2, max(px_size - 2, ascent))

    row_bytes = (cell_w + 3) // 4  # 4 pixels per byte (2 bits/px)
    bmp_bytes = row_bytes * cell_h
    records = bytearray()

    for cp in sorted_cps:
        if cp < 0x20:
            records += struct.pack("<IBbbb", cp, 0, 0, 0, 0) + (b"\x00" * bmp_bytes)
            continue
        ch = chr(cp)
        fnt = font_main
        try:
            mask = fnt.getmask(ch, mode="L")
            if ch not in (" ", "\u3000", "\t") and mask.size == (0, 0):
                fnt = font_fb
        except Exception:
            fnt = font_fb

        img = Image.new("L", (cell_w, cell_h), 0)
        draw = ImageDraw.Draw(img)
        if not ch.isspace():
            try:
                draw.text((0, baseline), ch, font=fnt, fill=255, anchor="ls")
            except Exception:
                pass
        try:
            adv = max(3, min(cell_w, int(round(fnt.getlength(ch)))))
        except Exception:
            adv = (px_size // 2) if cp < 128 else px_size
        if cp == 0x3000:
            adv = px_size
        elif cp == 0x20:
            adv = max(3, px_size // 3)

        arr = np.asarray(img, dtype=np.uint8)
        # Quantize 0..255 -> 0..3 with tuned thresholds for crisp readability at 8-11px
        q = np.zeros_like(arr)
        q[arr >= 32] = 1
        q[arr >= 88] = 2
        q[arr >= 160] = 3

        packed = bytearray()
        for y in range(cell_h):
            for x in range(0, cell_w, 4):
                b = 0
                for k in range(4):
                    if x + k < cell_w:
                        b |= (int(q[y, x + k]) << (k * 2))
                packed.append(b)
        assert len(packed) == bmp_bytes
        records += struct.pack("<IBbbb", cp, adv, 0, 0, 0) + bytes(packed)

    hdr = struct.pack("<4s4H", b"MC2F", 2, len(sorted_cps), cell_w, cell_h)
    return hdr + bytes(records)


def main() -> None:
    data = json.loads(EXPORT_JSON.read_text("utf-8"))
    PACK_DIR.mkdir(parents=True, exist_ok=True)
    PREVIEW_DIR.mkdir(parents=True, exist_ok=True)

    bg_paths: list[str] = []
    bg_map: dict[str, int] = {}
    char_paths: list[str] = []
    char_map: dict[str, int] = {}
    bgm_paths: list[str] = []
    bgm_map: dict[str, int] = {}

    for loc_obj in data["locales"].values():
        for n in loc_obj["nodes"]:
            bg = n.get("background")
            if bg and bg not in bg_map:
                bg_map[bg] = len(bg_paths)
                bg_paths.append(bg)
            bgm = n.get("bgm")
            if bgm and bgm not in bgm_map:
                bgm_map[bgm] = len(bgm_paths)
                bgm_paths.append(bgm)
            for a in n["actors"]:
                cp = a.get("path")
                if cp and cp not in char_map:
                    char_map[cp] = len(char_paths)
                    char_paths.append(cp)

    print(f"GBA Assets: {len(bg_paths)} BGs, {len(char_paths)} Chars, {len(bgm_paths)} BGMs")

    entries: list[tuple[int, bytes]] = []

    # Title BG & Logo & Steam QR
    with Image.open(TITLE_BG_SRC) as im:
        entries.append((ID_TITLEBG, encode_bg_240x160(im)))

    with Image.open(TITLE_LOGO_SRC) as raw_logo:
        logo = raw_logo.convert("RGBA")
        bbox = logo.getbbox()
        if bbox:
            logo = logo.crop(bbox)
        scale = min(174.0 / logo.width, 72.0 / logo.height)
        nw = max(1, round(logo.width * scale))
        nh = max(1, round(logo.height * scale))
        logo = logo.resize((nw, nh), Image.Resampling.LANCZOS)
        entries.append((ID_TITLELG, encode_rgba_sprite_255(logo, 0, nh)))

    entries.append((ID_STEAMQR, build_steam_qr_blob(PREVIEW_DIR / "steam-qr-source.png")))

    # Story BGs
    for idx, bg in enumerate(bg_paths):
        if bg == "chapter-title:1":
            blob = encode_bg_240x160(render_chapter_title(1))
        elif bg == "chapter-title:2":
            blob = encode_bg_240x160(render_chapter_title(2))
        else:
            with Image.open(PROJECT_ROOT / bg) as im:
                blob = encode_bg_240x160(im)
        entries.append((ID_BG_BASE + idx, blob))

    # Story Characters
    char_is_prop: dict[str, bool] = {}
    max_char_px = 0
    for idx, cp in enumerate(char_paths):
        blob, is_prop, px_cnt = encode_char_asset(PROJECT_ROOT / cp)
        char_is_prop[cp] = is_prop
        if px_cnt > max_char_px:
            max_char_px = px_cnt
        entries.append((ID_CH_BASE + idx, blob))
    print(f"Max decompressed char pixels: {max_char_px} bytes")

    # Audio: Title BGM + 5 Story BGMs + 2 SFX
    entries.append((ID_BGM_BASE + 0, encode_ima_adpcm(TITLE_BGM_SRC)))
    for idx, bgm in enumerate(bgm_paths):
        entries.append((ID_BGM_BASE + 1 + idx, encode_ima_adpcm(PROJECT_ROOT / bgm)))
    entries.append((ID_SFX_BASE + 0, encode_sfx_s8(SFX_CLICK_SRC)))
    entries.append((ID_SFX_BASE + 1, encode_sfx_s8(SFX_CONFIRM_SRC)))

    # Story binaries + codepoint collection
    codepoints_main: set[int] = set(range(0x20, 0x7F)) | {ord("\n")}
    for s in EXTRA_UI_STRINGS_MAIN:
        for ch in s:
            codepoints_main.add(ord(ch))

    codepoints_mini: set[int] = set(range(0x20, 0x7F))
    for s in EXTRA_UI_STRINGS_MINI:
        for ch in s:
            codepoints_mini.add(ord(ch))

    for tag, eid in [("ja", ID_STORY_JA), ("zh-Hans", ID_STORY_ZH)]:
        nodes = data["locales"][tag]["nodes"]
        pool: list[int] = []

        def intern_str(s: str | None) -> tuple[int, int]:
            if not s:
                return 0, 0
            off = len(pool)
            for ch in s:
                cp = ord(ch)
                assert cp <= 0xFFFF, f"Non-BMP cp {hex(cp)}"
                codepoints_main.add(cp)
                pool.append(cp)
            return off, len(s)

        node_bytes = bytearray()
        for n in nodes:
            bg_id = bg_map.get(n["background"], -1) if n["background"] else -1
            bgm_id = (bgm_map[n["bgm"]] + 1) if n["bgm"] and n["bgm"] in bgm_map else -1
            actors = n["actors"][:3]
            choices = n["choices"][:4]
            edges = n["edges"][:4]
            flags = 1 if n["terminal"] else 0

            standing_indices = [
                i
                for i, a in enumerate(actors)
                if a.get("path") and not char_is_prop.get(a["path"], False)
            ]
            three_standing = len(standing_indices) >= 3
            three_slot_cx: dict[int, int] = {}
            if three_standing:
                ordered = sorted(standing_indices, key=lambda idx: actors[idx]["pos_x"])
                for idx, slot_cx in zip(ordered, THREE_ACTOR_SLOTS):
                    three_slot_cx[idx] = slot_cx

            spk_aid = SPEAKER_TO_ACTOR_ID.get(n.get("speaker") or "")
            has_focus_speaker = (
                len(standing_indices) >= 2
                and spk_aid is not None
                and any(actors[idx].get("id") == spk_aid for idx in standing_indices)
            )

            rec = bytearray()
            rec += struct.pack("<hhBBBB", bg_id, bgm_id, len(actors), len(choices), flags, 0)
            for i in range(3):
                if i < len(actors):
                    a = actors[i]
                    path = a.get("path")
                    cid = char_map.get(path, -1) if path else -1
                    is_prop = char_is_prop.get(path, False) if path else False
                    if is_prop:
                        cx = 120
                        by = 92
                        scale_pct = 100
                    elif three_standing and i in three_slot_cx:
                        cx = three_slot_cx[i]
                        by = 136
                        scale_pct = 82
                    else:
                        cx = max(24, min(216, round(a["pos_x"] * 2.4)))
                        by = max(48, min(160, 160 - round(a["pos_y"] * 1.6)))
                        scale_pct = 100
                    aflags = ACTOR_FLAG_FLIP if a.get("flip") else 0
                    if is_prop:
                        aflags |= ACTOR_FLAG_FRONT | ACTOR_FLAG_PROP
                    elif has_focus_speaker:
                        if a.get("id") == spk_aid:
                            aflags |= ACTOR_FLAG_FRONT
                        else:
                            aflags |= ACTOR_FLAG_DIMMED
                    rec += struct.pack("<hhhBB", cid, cx, by, aflags, scale_pct)
                else:
                    rec += struct.pack("<hhhBB", -1, 0, 160, 0, 100)

            padded_edges = [edges[i] if i < len(edges) else 0xFFFF for i in range(4)]
            rec += struct.pack("<4H", *padded_edges)

            spk_off, spk_len = intern_str(n.get("speaker"))
            txt_off, txt_len = intern_str(n.get("text"))
            ch_offs, ch_lens = [], []
            for i in range(4):
                o, l = intern_str(choices[i] if i < len(choices) else None)
                ch_offs.append(o)
                ch_lens.append(l)

            rec += struct.pack("<IHHI", spk_off, spk_len, txt_len, txt_off)
            rec += struct.pack("<4I", *ch_offs)
            rec += struct.pack("<4H", *ch_lens)
            assert len(rec) == 76, f"Expected 76 bytes/node, got {len(rec)}"
            node_bytes += rec

        hdr = struct.pack(
            "<4s6I",
            b"MC2S",
            1,
            len(nodes),
            len(bg_paths),
            len(char_paths),
            len(bgm_paths),
            len(pool),
        )
        pool_bytes = struct.pack(f"<{len(pool)}H", *pool) if pool else b""
        if len(pool_bytes) & 3:
            pool_bytes += b"\x00" * (4 - (len(pool_bytes) & 3))
        entries.append((eid, hdr + bytes(node_bytes) + pool_bytes))
        print(f"STORY_{tag.upper()}: {len(nodes)} nodes, {len(pool)} u16 chars")

    # Fonts
    font11 = build_font_2bit(codepoints_main, 11, 12, 12)
    font8 = build_font_2bit(codepoints_mini, 9, 10, 10)
    entries.append((ID_FONT_11, font11))
    entries.append((ID_FONT_8, font8))
    print(f"FONT_11: {len(codepoints_main)} glyphs ({len(font11)/1024:.1f} KiB)")
    print(f"FONT_8:  {len(codepoints_mini)} glyphs ({len(font8)/1024:.1f} KiB)")

    # Assemble MC2G pack
    entries.sort(key=lambda e: e[0])
    dir_offset = 16
    data_offset = dir_offset + len(entries) * 12
    data_offset = (data_offset + 15) & ~15

    dir_bytes = bytearray()
    payload_bytes = bytearray()
    cur_off = data_offset

    for eid, blob in entries:
        dir_bytes += struct.pack("<3I", eid, cur_off, len(blob))
        payload_bytes += blob
        pad = (4 - (len(blob) & 3)) & 3
        if pad:
            payload_bytes += b"\x00" * pad
        cur_off += len(blob) + pad

    pack_hdr = struct.pack("<4s3I", b"MC2G", 1, len(entries), 0)
    pad_hdr = b"\x00" * (data_offset - (16 + len(dir_bytes)))
    full_pack = pack_hdr + bytes(dir_bytes) + pad_hdr + bytes(payload_bytes)

    out_pack = PACK_DIR / "assets_pack.bin"
    out_pack.write_bytes(full_pack)
    print(f"MC2G Pack: {len(entries)} entries, {len(full_pack) / 1024 / 1024:.2f} MiB -> {out_pack}")


if __name__ == "__main__":
    main()
