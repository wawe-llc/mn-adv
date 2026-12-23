#!/usr/bin/env python3
"""Pack Sharp X68000 (MC68000 / Human68k) Free Edition assets:
- 512x384 G5R5B5I1 PackBits-16 RLE backgrounds (BG/*.BIN, TITLEBG.BIN)
- Span-RLE G5R5B5I1 character sprites preserving y_top stature padding (CH/*.BIN, TITLELG.BIN)
- 16x16 2bpp anti-aliased bitmap glyph atlas (FONT.BIN)
- Big-endian uint16_t glyph-indexed STORY_JA.BIN & STORY_ZH.BIN
- OKI MSM6258 4-bit ADPCM 15.625 kHz BGMs (BGM/*.PCM)
- 164x164 Steam QR card encoding https://mc2.wawe.jp/ (QR.BIN)
"""
from __future__ import annotations

import os
import json
import struct
import subprocess
import tempfile
import wave
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[3]
PROJECT_ROOT = Path(os.environ.get("MN_ADV_PROJECT_DIR", str(ROOT / "examples" / "mongolian-wind-demo")))
EXPORT_JSON = ROOT / "build" / "retro" / "free-demo.json"
OUT_DATA = ROOT / "build" / "x68000" / "data"
PREVIEW_DIR = ROOT / "build" / "x68000" / "preview"

STEAM_STORE_URL = os.environ.get("MN_ADV_PROJECT_URL", "https://mc2.wawe.jp/")
STEAM_QR_URL = os.environ.get("MN_ADV_PROJECT_URL", "https://mc2.wawe.jp/")

FONT_MAIN = PROJECT_ROOT / "assets" / "fonts" / "NotoSansSC-Regular.otf"
FONT_FALLBACK = PROJECT_ROOT / "assets" / "fonts" / "LiberationSans.ttf"
TITLE_BG_SRC = PROJECT_ROOT / "assets" / "ui" / "title-psd" / "background.jpg"
TITLE_LOGO_SRC = PROJECT_ROOT / "assets" / "ui" / "title-psd" / "logo-r92.png"
TITLE_BGM_SRC = PROJECT_ROOT / "assets" / "audio" / "title-theme.mp3"
CHAPTER_INK_SRC = PROJECT_ROOT / "assets" / "ui" / "chapter-title-ink.png"

EXTRA_UI_STRINGS = [
    "モンゴルの風 ― 崇正学堂編 ―",
    "蒙古志Ⅱ：崇正学堂篇",
    "X68000 Free Edition (Ch.1-2)",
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
    "HDD にセーブ (MNADVSAV.DAT)",
    "HDD からロード",
    "言語切替：日本語 / 简体中文",
    "タイトルへ戻る",
    "继续游戏（返回剧情）",
    "存档到硬盘 (MNADVSAV.DAT)",
    "从硬盘读取存档",
    "切换语言：日本語 / 简体中文",
    "返回标题界面",
    "Z/A:決定  X/B:非表示  S:セーブ  L:言語  ESC:メニュー",
    "Z/A:确定  X/B:隐藏框  S:存档  L:语言  ESC:菜单",
    "セーブしました (MNADVSAV.DAT)",
    "ロードしました",
    "セーブが見つかりません",
    "セーブに失敗しました",
    "已保存至硬盘 (MNADVSAV.DAT)",
    "已读取存档",
    "未找到存档",
    "存档失败",
    "Steam 製品版のご案内",
    "無料体験版（第1・2章）はここまでです。",
    "第3章以降の物語・高画質CG・全6言語・",
    "実績は Steam 製品版でお楽しみ頂けます。",
    "右の QR コードをスマホで読み取り、",
    "ストアページへお進みください。",
    "Z / X / ESC：戻る   L：言語切替",
    "Steam 完整版购买指引",
    "免费体验版（第1–2章）至此结束。",
    "第3章起的完整剧情、高清CG、6国语言",
    "与 Steam 成就可在 Steam 完整版体验。",
    "请使用手机扫描右侧二维码",
    "前往 Steam 商店主页。",
    "Z / X / ESC：返回   L：切换语言",
    STEAM_STORE_URL,
    "0123456789/:-. ▶▼",
]

ACTOR_FLAG_FLIP = 0x01
ACTOR_FLAG_DIMMED = 0x02
ACTOR_FLAG_FRONT = 0x04
THREE_ACTOR_SLOTS = (96, 256, 416)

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


def rgb_to_g5r5b5i1_arr(rgb: np.ndarray, force_nonzero: bool = True) -> np.ndarray:
    """Convert HxWx3 uint8 RGB to big-endian uint16 G5R5B5I1 (bits: G5 R5 B5 I1)."""
    a = rgb.astype(np.uint16)
    g = (a[:, :, 1] >> 3) & 0x1F
    r = (a[:, :, 0] >> 3) & 0x1F
    b = (a[:, :, 2] >> 3) & 0x1F
    # Use bit 2 of G as subtle I bit or set I=1 so opaque pixels are always nonzero
    i_bit = np.ones_like(g) if force_nonzero else ((a[:, :, 1] >> 2) & 1)
    px = (g << 11) | (r << 6) | (b << 1) | i_bit
    if force_nonzero:
        px = np.where(px == 0, 1, px)
    return px.astype(">u2")


def packbits16(words_be: np.ndarray) -> bytes:
    """PackBits-16 compression on flat uint16 array:
    tag int8 >= 0: (tag + 1) literal big-endian uint16 words follow
    tag int8 < 0 : repeat next big-endian uint16 word (-tag + 1) times (max 127 -> 128)
    """
    arr = words_be.reshape(-1)
    n = len(arr)
    out = bytearray()
    i = 0
    while i < n:
        # Check for run of identical words >= 3
        if i + 2 < n and arr[i] == arr[i + 1] == arr[i + 2]:
            val = int(arr[i])
            run = 3
            while i + run < n and run < 128 and arr[i + run] == val:
                run += 1
            out.append((-(run - 1)) & 0xFF)
            out += struct.pack(">H", val)
            i += run
        else:
            lit_start = i
            lit_len = 0
            while i < n and lit_len < 128:
                if i + 2 < n and arr[i] == arr[i + 1] == arr[i + 2]:
                    break
                i += 1
                lit_len += 1
            out.append(lit_len - 1)
            out += arr[lit_start : lit_start + lit_len].astype(">u2").tobytes()
    return bytes(out)


def cover_crop_512x384(img: Image.Image) -> Image.Image:
    w, h = img.size
    src_ratio = w / h
    dst_ratio = 512.0 / 384.0
    if src_ratio > dst_ratio:
        sh = 384
        sw = max(512, round(384 * src_ratio))
    else:
        sw = 512
        sh = max(384, round(512 / src_ratio))
    resized = img.convert("RGB").resize((sw, sh), Image.Resampling.LANCZOS)
    left = (sw - 512) // 2
    top = (sh - 384) // 2
    return resized.crop((left, top, left + 512, top + 384))


def write_bg_bin(src_img: Image.Image, out_path: Path) -> None:
    cropped = cover_crop_512x384(src_img)
    arr = np.asarray(cropped, dtype=np.uint8)
    px_be = rgb_to_g5r5b5i1_arr(arr, force_nonzero=True)
    comp = packbits16(px_be)
    raw_bytes = px_be.tobytes()
    if len(comp) < len(raw_bytes):
        hdr = struct.pack(">4sHHII", b"MC2B", 512, 384, 1, len(comp))
        payload = comp
    else:
        hdr = struct.pack(">4sHHII", b"MC2B", 512, 384, 0, len(raw_bytes))
        payload = raw_bytes
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(hdr + payload)


def render_chapter_title(chapter_num: int) -> Image.Image:
    canvas = Image.new("RGB", (640, 480), (14, 14, 16))
    if CHAPTER_INK_SRC.is_file():
        with Image.open(CHAPTER_INK_SRC) as raw:
            ink = raw.convert("RGBA")
            scale = 340.0 / ink.height
            iw = max(1, round(ink.width * scale))
            ih = max(1, round(ink.height * scale))
            ink = ink.resize((iw, ih), Image.Resampling.LANCZOS)
            rgba = canvas.convert("RGBA")
            rgba.alpha_composite(ink, ((640 - iw) // 2, (480 - ih) // 2))
            canvas = rgba.convert("RGB")
    draw = ImageDraw.Draw(canvas)
    title = "第一話・東風に乗せて" if chapter_num == 1 else "第二話・学堂のひとこま"
    try:
        font = ImageFont.truetype(str(FONT_MAIN), 28, layout_engine=ImageFont.Layout.BASIC)
        bbox = draw.textbbox((0, 0), title, font=font)
        tw = bbox[2] - bbox[0]
        draw.text(((640 - tw) // 2, 224), title, font=font, fill=(238, 232, 220))
    except Exception:
        pass
    return canvas


def write_span_rle_sprite(rgba_img: Image.Image, out_path: Path, flags: int = 0) -> None:
    """Encode an RGBA image into MC2C span-RLE G5R5B5I1 big-endian sprite."""
    arr = np.asarray(rgba_img.convert("RGBA"), dtype=np.uint8)
    h, w, _ = arr.shape
    alpha = arr[:, :, 3]
    px_be = rgb_to_g5r5b5i1_arr(arr[:, :, :3], force_nonzero=True)

    # Alpha threshold >= 112 for crisp outlines without semi-transparent halo
    mask = alpha >= 112

    rows_data = bytearray()
    for y in range(h):
        row_mask = mask[y]
        if not np.any(row_mask):
            rows_data.append(0)
            continue
        # Find contiguous True runs
        padded = np.concatenate(([False], row_mask, [False]))
        diffs = np.diff(padded.astype(np.int8))
        starts = np.where(diffs == 1)[0]
        ends = np.where(diffs == -1)[0]
        # Limit runs to <= 255 count; merge tiny 1-pixel transparent gaps if needed
        runs = list(zip(starts.tolist(), ends.tolist()))
        while len(runs) > 250:
            # Merge closest pair
            best_i = min(range(len(runs) - 1), key=lambda k: runs[k + 1][0] - runs[k][1])
            runs[best_i] = (runs[best_i][0], runs[best_i + 1][1])
            runs.pop(best_i + 1)
        rows_data.append(len(runs))
        row_px = px_be[y]
        for x0, x1 in runs:
            rlen = x1 - x0
            rows_data += struct.pack(">HH", x0, rlen)
            rows_data += row_px[x0:x1].astype(">u2").tobytes()

    hdr = struct.pack(">4sHHHHI", b"MC2C", w, h, 0, flags, len(rows_data))
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(hdr + bytes(rows_data))


def write_char_bin(src_path: Path, out_path: Path) -> bool:
    """Pack character sprite into MC2C span-RLE for 512x384 stage."""
    with Image.open(src_path) as raw:
        sp = raw.convert("RGBA")
        orig_w, orig_h = sp.size
        bbox = sp.getbbox()
        is_prop = orig_w > orig_h * 1.2
        if is_prop:
            if bbox:
                sp = sp.crop(bbox)
            scale = min(256.0 / sp.width, 168.0 / sp.height)
            nw = max(1, round(sp.width * scale))
            nh = max(1, round(sp.height * scale))
            sp = sp.resize((nw, nh), Image.Resampling.LANCZOS)
            canvas = Image.new("RGBA", (nw, 384), (0, 0, 0, 0))
            y = 48 + (176 - nh) // 2
            canvas.alpha_composite(sp, (0, y))
        else:
            # Crop horizontal margins ONLY so vertical top padding (child vs adult stature) stays intact!
            if bbox:
                sp = sp.crop((bbox[0], 0, bbox[2], orig_h))
            scale = min(328.0 / sp.height, 252.0 / sp.width)
            nw = max(1, round(sp.width * scale))
            nh = max(1, round(sp.height * scale))
            sp = sp.resize((nw, nh), Image.Resampling.LANCZOS)
            canvas = Image.new("RGBA", (nw, 384), (0, 0, 0, 0))
            y = 384 - nh
            canvas.alpha_composite(sp, (0, y))
    write_span_rle_sprite(canvas, out_path, flags=(1 if is_prop else 0))
    return is_prop


def build_steam_qr_assets(qr_out: Path, png_out: Path) -> None:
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
    assert m_size == 25, f"Expected 25x25 QR matrix, got {m_size}"

    scale = 5
    qr_px = m_size * scale  # 125x125
    box = 165               # 20px border+quiet zone on all 4 sides
    off = (box - qr_px) // 2

    canvas = Image.new("RGB", (box, box), (255, 255, 255))
    draw = ImageDraw.Draw(canvas)
    blue = (40, 76, 125)
    draw.rectangle((0, 0, box - 1, box - 1), outline=blue, width=2)
    for r, row in enumerate(matrix):
        for c, bit in enumerate(row):
            if bit:
                x0 = off + c * scale
                y0 = off + r * scale
                draw.rectangle((x0, y0, x0 + scale - 1, y0 + scale - 1), fill=(0, 0, 0))

    arr = np.asarray(canvas, dtype=np.uint8)
    px_be = rgb_to_g5r5b5i1_arr(arr, force_nonzero=True)
    hdr = struct.pack(">4sHH", b"MC2Q", box, box)
    qr_out.parent.mkdir(parents=True, exist_ok=True)
    qr_out.write_bytes(hdr + px_be.tobytes())
    png_out.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(png_out, "PNG")
    print(f"QR.BIN: {box}x{box}, qr={qr_px}x{qr_px} ({m_size}x{m_size} @ {scale}px/mod, quiet={off - 2}px) -> {qr_out}")


# OKI MSM6258 4-bit ADPCM encoder
OKI_STEP_TABLE = [
    16, 17, 19, 21, 23, 25, 28, 31, 34, 37,
    41, 45, 50, 55, 60, 66, 73, 80, 88, 97,
    107, 118, 130, 143, 157, 173, 190, 209, 230, 253,
    279, 307, 337, 371, 408, 449, 494, 544, 598, 658,
    724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552,
]
OKI_INDEX_DELTA = [-1, -1, -1, -1, 2, 4, 6, 8]


def encode_msm6258(pcm_s16: np.ndarray) -> bytes:
    """Encode signed 16-bit mono PCM (scaled to 12-bit range) into OKI MSM6258 4-bit ADPCM."""
    n = len(pcm_s16)
    if n & 1:
        pcm_s16 = np.concatenate([pcm_s16, np.zeros(1, dtype=np.int16)])
        n += 1
    samples = (pcm_s16.astype(np.int32) >> 4)  # 16-bit -> 12-bit signed (-2048..2047)
    out = bytearray(n // 2)
    est = 0
    idx = 0
    step_table = OKI_STEP_TABLE
    idx_delta = OKI_INDEX_DELTA
    for i in range(0, n, 2):
        byte_val = 0
        for sub in range(2):
            s = int(samples[i + sub])
            diff = s - est
            step = step_table[idx]
            nibble = 0
            if diff < 0:
                nibble = 8
                diff = -diff
            delta = step >> 3
            if diff >= step:
                nibble |= 4
                diff -= step
                delta += step
            if diff >= (step >> 1):
                nibble |= 2
                diff -= step >> 1
                delta += step >> 1
            if diff >= (step >> 2):
                nibble |= 1
                delta += step >> 2
            if nibble & 8:
                est -= delta
            else:
                est += delta
            if est > 2047:
                est = 2047
            elif est < -2048:
                est = -2048
            idx += idx_delta[nibble & 7]
            if idx < 0:
                idx = 0
            elif idx > 48:
                idx = 48
            if sub == 0:
                byte_val = nibble & 0x0F
            else:
                byte_val |= (nibble & 0x0F) << 4
        out[i >> 1] = byte_val
    return bytes(out)


def convert_bgm_pcm(src: Path, dst: Path) -> None:
    dst.parent.mkdir(parents=True, exist_ok=True)
    if dst.exists() and dst.stat().st_size > 256:
        return
    with tempfile.TemporaryDirectory() as td:
        tmp_wav = Path(td) / "bgm.wav"
        subprocess.run(
            [
                "ffmpeg",
                "-y",
                "-loglevel",
                "error",
                "-i",
                str(src),
                "-ac",
                "1",
                "-ar",
                "15625",
                "-af",
                "volume=0.85",
                "-acodec",
                "pcm_s16le",
                str(tmp_wav),
            ],
            check=True,
        )
        with wave.open(str(tmp_wav), "rb") as wf:
            pcm = np.frombuffer(wf.readframes(wf.getnframes()), dtype="<i2")
        dst.write_bytes(encode_msm6258(pcm))


def build_font_bin(codepoints: set[int], out_path: Path) -> dict[int, int]:
    """Build 16x16 2bpp anti-aliased bitmap font atlas (big-endian)."""
    font_main = ImageFont.truetype(str(FONT_MAIN), 14, layout_engine=ImageFont.Layout.BASIC)
    font_fb = ImageFont.truetype(str(FONT_FALLBACK), 14, layout_engine=ImageFont.Layout.BASIC)
    sorted_cps = sorted(codepoints)
    ascent, _descent = font_main.getmetrics()
    baseline = min(13, max(11, ascent))

    cp_to_idx: dict[int, int] = {}
    cp_bytes = bytearray()
    glyph_bytes = bytearray()

    for idx, cp in enumerate(sorted_cps):
        cp_to_idx[cp] = idx
        cp_bytes += struct.pack(">I", cp)

        if cp < 0x20:
            glyph_bytes += struct.pack(">BbbB", 0, 0, 0, 0) + b"\x00" * 64
            continue

        ch = chr(cp)
        fnt = font_main
        try:
            mask = fnt.getmask(ch, mode="L")
            if ch not in (" ", "\u3000", "\t") and mask.size == (0, 0):
                fnt = font_fb
        except Exception:
            fnt = font_fb

        img = Image.new("L", (16, 16), 0)
        draw = ImageDraw.Draw(img)
        if not ch.isspace():
            try:
                draw.text((0, baseline), ch, font=fnt, fill=255, anchor="ls")
            except Exception:
                pass

        try:
            adv = max(4, min(16, int(round(fnt.getlength(ch)))))
        except Exception:
            adv = 8 if cp < 128 else 15
        if cp == 0x3000:
            adv = 15
        elif cp == 0x20:
            adv = 5

        arr = np.asarray(img, dtype=np.uint8)
        q = np.zeros_like(arr)
        q[arr >= 48] = 1
        q[arr >= 120] = 2
        q[arr >= 192] = 3
        # Pack 4 pixels per byte (MSB first for clean M68k shift-left decoding: px0<<6 | px1<<4 | px2<<2 | px3)
        packed = (
            (q[:, 0::4] << 6)
            | (q[:, 1::4] << 4)
            | (q[:, 2::4] << 2)
            | q[:, 3::4]
        ).astype(np.uint8).tobytes()
        assert len(packed) == 64
        glyph_bytes += struct.pack(">BbbB", adv, 0, 0, 0)
        glyph_bytes += packed

    header = struct.pack(">4s3I", b"MC2F", 1, len(sorted_cps), 16)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(header + cp_bytes + glyph_bytes)
    print(f"FONT.BIN: {len(sorted_cps)} glyphs ({(len(header) + len(cp_bytes) + len(glyph_bytes)) / 1024:.1f} KiB)")
    return cp_to_idx


def main() -> None:
    data = json.loads(EXPORT_JSON.read_text("utf-8"))
    OUT_DATA.mkdir(parents=True, exist_ok=True)
    (OUT_DATA / "BG").mkdir(exist_ok=True)
    (OUT_DATA / "CH").mkdir(exist_ok=True)
    (OUT_DATA / "BGM").mkdir(exist_ok=True)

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

    print(f"Assets: {len(bg_paths)} BGs, {len(char_paths)} Chars, {len(bgm_paths)} BGMs")

    # 1. Title BG + Title Logo + Steam QR
    with Image.open(TITLE_BG_SRC) as im:
        write_bg_bin(im, OUT_DATA / "TITLEBG.BIN")
    with Image.open(TITLE_LOGO_SRC) as raw_logo:
        logo = raw_logo.convert("RGBA")
        bbox = logo.getbbox()
        if bbox:
            logo = logo.crop(bbox)
        scale = min(320.0 / logo.width, 184.0 / logo.height)
        nw = max(1, round(logo.width * scale))
        nh = max(1, round(logo.height * scale))
        logo = logo.resize((nw, nh), Image.Resampling.LANCZOS)
        write_span_rle_sprite(logo, OUT_DATA / "TITLELG.BIN", flags=0)

    build_steam_qr_assets(OUT_DATA / "QR.BIN", PREVIEW_DIR / "steam-qr-source.png")

    # 2. BGMs (MSM6258 ADPCM 15.625 kHz)
    convert_bgm_pcm(TITLE_BGM_SRC, OUT_DATA / "BGM" / "TITLE.PCM")
    for idx, bgm in enumerate(bgm_paths):
        convert_bgm_pcm(PROJECT_ROOT / bgm, OUT_DATA / "BGM" / f"B{idx:02d}.PCM")

    # 3. Story BGs & Characters
    for idx, bg in enumerate(bg_paths):
        out = OUT_DATA / "BG" / f"BG{idx:03d}.BIN"
        if bg == "chapter-title:1":
            write_bg_bin(render_chapter_title(1), out)
        elif bg == "chapter-title:2":
            write_bg_bin(render_chapter_title(2), out)
        else:
            with Image.open(PROJECT_ROOT / bg) as im:
                write_bg_bin(im, out)

    char_is_prop: dict[str, bool] = {}
    for idx, cp in enumerate(char_paths):
        char_is_prop[cp] = write_char_bin(PROJECT_ROOT / cp, OUT_DATA / "CH" / f"CH{idx:03d}.BIN")

    # 4. Collect codepoints & build FONT.BIN
    codepoints: set[int] = set(range(0x20, 0x7F)) | {ord("\n")}
    for s in EXTRA_UI_STRINGS:
        for ch in s:
            codepoints.add(ord(ch))
    for loc_obj in data["locales"].values():
        for n in loc_obj["nodes"]:
            for field in ("speaker", "text"):
                s = n.get(field) or ""
                for ch in s:
                    codepoints.add(ord(ch))
            for c in n["choices"]:
                for ch in c:
                    codepoints.add(ord(ch))

    cp_to_idx = build_font_bin(codepoints, OUT_DATA / "FONT.BIN")

    # 5. Pack STORY_JA.BIN & STORY_ZH.BIN (big-endian uint16_t glyph indices)
    for tag, out_name in [("ja", "STORY_JA.BIN"), ("zh-Hans", "STORY_ZH.BIN")]:
        nodes = data["locales"][tag]["nodes"]
        pool: list[int] = []

        def intern_str(s: str | None) -> tuple[int, int]:
            if not s:
                return 0, 0
            off = len(pool)
            for ch in s:
                pool.append(cp_to_idx[ord(ch)])
            return off, len(s)

        node_bytes = bytearray()
        for n in nodes:
            bg_id = bg_map.get(n["background"], -1) if n["background"] else -1
            bgm_id = bgm_map.get(n["bgm"], -1) if n["bgm"] else -1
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
            rec += struct.pack(">hhBBBB", bg_id, bgm_id, len(actors), len(choices), flags, 0)
            for i in range(3):
                if i < len(actors):
                    a = actors[i]
                    path = a.get("path")
                    cid = char_map.get(path, -1) if path else -1
                    is_prop = char_is_prop.get(path, False) if path else False
                    if three_standing and i in three_slot_cx:
                        cx = three_slot_cx[i]
                        by = 368
                        scale_pct = 84
                    else:
                        cx = max(56, min(456, round(a["pos_x"] * 5.12)))
                        by = max(100, min(384, 384 - round(a["pos_y"] * 3.84)))
                        scale_pct = 100
                    aflags = ACTOR_FLAG_FLIP if a.get("flip") else 0
                    if is_prop:
                        aflags |= ACTOR_FLAG_FRONT
                    elif has_focus_speaker:
                        if a.get("id") == spk_aid:
                            aflags |= ACTOR_FLAG_FRONT
                        else:
                            aflags |= ACTOR_FLAG_DIMMED
                    rec += struct.pack(">hhhBB", cid, cx, by, aflags, scale_pct)
                else:
                    rec += struct.pack(">hhhBB", -1, 0, 384, 0, 100)

            padded_edges = [edges[i] if i < len(edges) else 0xFFFF for i in range(4)]
            rec += struct.pack(">4H", *padded_edges)

            spk_off, spk_len = intern_str(n.get("speaker"))
            txt_off, txt_len = intern_str(n.get("text"))
            ch_offs, ch_lens = [], []
            for i in range(4):
                o, l = intern_str(choices[i] if i < len(choices) else None)
                ch_offs.append(o)
                ch_lens.append(l)

            rec += struct.pack(">6I", spk_off, txt_off, *ch_offs)
            rec += struct.pack(">6H", spk_len, txt_len, *ch_lens)
            assert len(rec) == 76, f"Expected 76 bytes/node, got {len(rec)}"
            node_bytes += rec

        hdr = struct.pack(
            ">4s6I",
            b"MC2S",
            1,
            len(nodes),
            len(bg_paths),
            len(char_paths),
            len(bgm_paths),
            len(pool),
        )
        pool_bytes = struct.pack(f">{len(pool)}H", *pool) if pool else b""
        (OUT_DATA / out_name).write_bytes(hdr + node_bytes + pool_bytes)
        print(f"{out_name}: {len(nodes)} nodes, {len(pool)} glyph indices ({(len(hdr) + len(node_bytes) + len(pool_bytes)) / 1024:.1f} KiB)")

    total = sum(p.stat().st_size for p in OUT_DATA.rglob("*") if p.is_file())
    print(f"Total X68000 DATA payload: {total / 1024 / 1024:.2f} MiB in {OUT_DATA}")


if __name__ == "__main__":
    main()
