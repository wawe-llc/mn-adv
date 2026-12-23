#!/usr/bin/env python3
"""Pack PlayStation 1 (PS1) Free Edition assets:
- 8-bit CLUT 320x240 BGs (.PSB)
- 8-bit CLUT 160x216 Characters (.PSC, index 0 = transparent, non-transparent black >= RGB555(1,0,0))
- 12x12 2bpp anti-aliased glyph atlas FONT.BIN
- uint16_t glyph-indexed STORY_JA.BIN & STORY_ZH.BIN (< 550 KiB each)
- SPU ADPCM (.VAG) SFX & 44.1 kHz stereo CD-DA (.WAV) BGM tracks
- 120x120 Steam QR card (100x100 4px/module QR for https://mc2.wawe.jp/)
"""
from __future__ import annotations

import os
import json
import math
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
CD_DATA = ROOT / "build" / "ps1" / "cd_data"
BGM_DIR = ROOT / "build" / "ps1" / "bgm_wav"
PREVIEW_DIR = ROOT / "build" / "ps1" / "preview"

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

EXTRA_UI_STRINGS = [
    "モンゴルの風 ― 崇正学堂編 ―",
    "蒙古志Ⅱ：崇正学堂篇",
    "PS1 Free Edition (Ch.1-2)",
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
    "メモリーカードにセーブ (Slot1)",
    "メモリーカードからロード",
    "言語切替：日本語 / 简体中文",
    "タイトルへ戻る",
    "继续游戏（返回剧情）",
    "存档到记忆卡 (Slot1)",
    "从记忆卡读取存档",
    "切换语言：日本語 / 简体中文",
    "返回标题界面",
    "×:決定  ○:非表示  □:セーブ  △:言語  START:メニュー",
    "×:确定/推进  ○:隐藏框  □:存档  △:语言  START:菜单",
    "メモリーカードにセーブしました",
    "メモリーカードからロードしました",
    "セーブデータが見つかりません",
    "メモリーカードエラー",
    "已保存至记忆卡",
    "已从记忆卡读取存档",
    "未找到记忆卡存档",
    "记忆卡读写失败",
    "Steam 製品版のご案内",
    "無料体験版（第1・2章）はここまでです。",
    "第3章以降の物語・高画質CG・全6言語・",
    "実績は Steam 製品版でお楽しみ頂けます。",
    "右の QR コードをスマホで読み取り、",
    "ストアページへお進みください。",
    "× / ○ / START：戻る   △：言語切替",
    "Steam 完整版购买指引",
    "免费体验版（第1–2章）至此结束。",
    "第3章起的完整剧情、高清CG、6国语言",
    "与 Steam 成就可在 Steam 完整版体验。",
    "请使用手机扫描右侧二维码",
    "前往 Steam 商店主页。",
    "× / ○ / START：返回   △：切换语言",
    STEAM_STORE_URL,
    "0123456789/:-. ×○□△▶▼",
]

ACTOR_FLAG_FLIP = 0x01
ACTOR_FLAG_DIMMED = 0x02
ACTOR_FLAG_FRONT = 0x04
THREE_ACTOR_SLOTS = (60, 160, 260)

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


def rgb888_to_ps1(r: int, g: int, b: int, ensure_nonzero: bool = True, stp: int = 0) -> int:
    r5 = (r >> 3) & 0x1F
    g5 = (g >> 3) & 0x1F
    b5 = (b >> 3) & 0x1F
    if ensure_nonzero and r5 == 0 and g5 == 0 and b5 == 0:
        r5 = 1
    return (stp << 15) | (b5 << 10) | (g5 << 5) | r5


def cover_crop_320x240(img: Image.Image) -> Image.Image:
    w, h = img.size
    src_ratio = w / h
    dst_ratio = 320.0 / 240.0
    if src_ratio > dst_ratio:
        sh = 240
        sw = max(320, round(240 * src_ratio))
    else:
        sw = 320
        sh = max(240, round(320 / src_ratio))
    resized = img.convert("RGB").resize((sw, sh), Image.Resampling.LANCZOS)
    left = (sw - 320) // 2
    top = (sh - 240) // 2
    return resized.crop((left, top, left + 320, top + 240))


def write_bg_psb(src_img: Image.Image, out_path: Path) -> None:
    rgb = cover_crop_320x240(src_img)
    q = rgb.quantize(colors=256, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.FLOYDSTEINBERG)
    pal = q.getpalette()[: 256 * 3]
    pal += [0] * (256 * 3 - len(pal))
    clut = bytearray()
    for i in range(256):
        c16 = rgb888_to_ps1(pal[i * 3], pal[i * 3 + 1], pal[i * 3 + 2], ensure_nonzero=True, stp=0)
        clut += struct.pack("<H", c16)
    indices = np.asarray(q, dtype=np.uint8).tobytes()
    assert len(indices) == 320 * 240
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(bytes(clut) + indices)


def write_rgba_psc(canvas: Image.Image, out_path: Path, alpha_threshold: int = 96) -> None:
    """Pack RGBA image into 8-bit CLUT (.PSC):
    512B CLUT (index 0 = 0x0000 transparent, 1..255 >= RGB555(1,0,0) opaque) + W*H uint8 pixels.
    """
    rgba = canvas.convert("RGBA")
    arr = np.asarray(rgba, dtype=np.uint8)
    h, w, _ = arr.shape
    alpha = arr[:, :, 3]
    opaque_mask = alpha >= alpha_threshold

    if not np.any(opaque_mask):
        clut = b"\x00\x00" + struct.pack("<H", 0x0001) * 255
        out_path.parent.mkdir(parents=True, exist_ok=True)
        out_path.write_bytes(clut + bytes(w * h))
        return

    # Un-premultiply/preserve RGB for opaque pixels, quantize opaque region to 255 colors
    rgb_img = Image.fromarray(arr[:, :, :3], mode="RGB")
    q = rgb_img.quantize(colors=255, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.FLOYDSTEINBERG)
    pal = q.getpalette()[: 255 * 3]
    pal += [0] * (255 * 3 - len(pal))

    clut = bytearray(struct.pack("<H", 0x0000))  # index 0 = transparent
    for i in range(255):
        c16 = rgb888_to_ps1(pal[i * 3], pal[i * 3 + 1], pal[i * 3 + 2], ensure_nonzero=True, stp=0)
        clut += struct.pack("<H", c16)

    q_arr = np.asarray(q, dtype=np.uint8)
    out_idx = np.where(opaque_mask, q_arr + 1, 0).astype(np.uint8)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(bytes(clut) + out_idx.tobytes())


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


def write_char_psc(src_path: Path, out_path: Path) -> bool:
    """Pack character sprite into 160x216 8-bit CLUT (.PSC)."""
    with Image.open(src_path) as raw:
        sp = raw.convert("RGBA")
        orig_w, orig_h = sp.size
        bbox = sp.getbbox()
        is_prop = orig_w > orig_h * 1.2
        if is_prop:
            if bbox:
                sp = sp.crop(bbox)
            scale = min(160.0 / sp.width, 105.0 / sp.height)
            nw = max(1, round(sp.width * scale))
            nh = max(1, round(sp.height * scale))
            sp = sp.resize((nw, nh), Image.Resampling.LANCZOS)
            x = (160 - nw) // 2
            y = 32 + (110 - nh) // 2
        else:
            # Crop horizontal margins ONLY so vertical child-vs-adult stature padding stays intact.
            if bbox:
                sp = sp.crop((bbox[0], 0, bbox[2], orig_h))
            scale = min(204.0 / sp.height, 156.0 / sp.width)
            nw = max(1, round(sp.width * scale))
            nh = max(1, round(sp.height * scale))
            sp = sp.resize((nw, nh), Image.Resampling.LANCZOS)
            x = (160 - nw) // 2
            y = 216 - nh
    canvas = Image.new("RGBA", (160, 216), (0, 0, 0, 0))
    canvas.alpha_composite(sp, (x, y))
    write_rgba_psc(canvas, out_path)
    return is_prop


def build_steam_qr_assets(psc_out: Path, png_out: Path) -> None:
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

    scale = 4
    qr_px = m_size * scale  # 100x100
    box = 120                # 10px border+quiet zone on all 4 sides
    off = (box - qr_px) // 2 # 10px (2px cobalt border + 8px white quiet zone)

    # Direct exact 8-bit indexed image (no quantization distortion!)
    # 0=transparent, 1=white, 2=black ink (>= (1,1,1) RGB555!), 3=cobalt border #284C7D
    clut = bytearray()
    clut += struct.pack("<H", 0x0000)
    clut += struct.pack("<H", rgb888_to_ps1(255, 255, 255))
    clut += struct.pack("<H", rgb888_to_ps1(8, 8, 8))
    clut += struct.pack("<H", rgb888_to_ps1(40, 76, 125))
    clut += b"\x00\x00" * 252

    arr = np.full((box, box), 1, dtype=np.uint8)
    # 2px cobalt border
    arr[0:2, :] = 3
    arr[-2:, :] = 3
    arr[:, 0:2] = 3
    arr[:, -2:] = 3

    for r, row in enumerate(matrix):
        for c, bit in enumerate(row):
            if bit:
                y0 = off + r * scale
                x0 = off + c * scale
                arr[y0 : y0 + scale, x0 : x0 + scale] = 2

    psc_out.parent.mkdir(parents=True, exist_ok=True)
    psc_out.write_bytes(bytes(clut) + arr.tobytes())

    # Also save PNG reference
    pal_rgb = {1: (255, 255, 255), 2: (0, 0, 0), 3: (40, 76, 125)}
    png_img = Image.new("RGB", (box, box))
    px = png_img.load()
    for y in range(box):
        for x in range(box):
            px[x, y] = pal_rgb[int(arr[y, x])]
    png_out.parent.mkdir(parents=True, exist_ok=True)
    png_img.save(png_out, "PNG")
    print(f"STEAMQR.PSC: {box}x{box}, qr={qr_px}x{qr_px} ({m_size}x{m_size} @ {scale}px/mod) -> {psc_out}")


# PS1 SPU ADPCM (.VAG) encoder
VAG_FILTERS = [
    (0.0, 0.0),
    (60.0 / 64.0, 0.0),
    (115.0 / 64.0, -52.0 / 64.0),
    (98.0 / 64.0, -55.0 / 64.0),
    (122.0 / 64.0, -60.0 / 64.0),
]


def encode_vag(pcm_samples: np.ndarray, sample_rate: int, out_path: Path, name: str) -> None:
    n = len(pcm_samples)
    pad = (28 - (n % 28)) % 28
    if pad:
        pcm_samples = np.concatenate([pcm_samples, np.zeros(pad, dtype=np.int16)])
    num_blocks = len(pcm_samples) // 28

    s_1, s_2 = 0.0, 0.0
    body = bytearray()
    for b in range(num_blocks):
        block = pcm_samples[b * 28 : (b + 1) * 28].astype(np.float64)
        best_err = 1e30
        best_filt = 0
        best_shift = 0
        best_s1, best_s2 = s_1, s_2
        best_nibbles = [0] * 28

        for f_idx, (f0, f1) in enumerate(VAG_FILTERS):
            # Estimate residual range for shift factor
            ts1, ts2 = s_1, s_2
            max_abs = 0.0
            for i in range(28):
                pred = ts1 * f0 + ts2 * f1
                d = block[i] - pred
                if abs(d) > max_abs:
                    max_abs = abs(d)
                ts2 = ts1
                ts1 = block[i]
            # Find minimal shift so residual fits in [-8, 7]
            shift = 0
            while shift < 12 and max_abs * (1 << shift) > 7.5 * 4096.0:
                shift += 1
            # Test shift = 12 - shift_inv
            # Actually standard PS1 ADPCM: decoded_delta = nibble * (1 << (12 - shift)) (with nibble signed -8..7)
            shift_val = 0
            for sv in range(12, -1, -1):
                if max_abs <= 7.0 * (1 << (12 - sv)):
                    shift_val = sv
                    break

            # Simulate quantize + decode to track true error & feedback state
            for sv_try in (shift_val, max(0, shift_val - 1)):
                ts1, ts2 = s_1, s_2
                err = 0.0
                nibbles = [0] * 28
                step = float(1 << (12 - sv_try))
                for i in range(28):
                    pred = ts1 * f0 + ts2 * f1
                    q = int(round((block[i] - pred) / step))
                    if q > 7:
                        q = 7
                    elif q < -8:
                        q = -8
                    nibbles[i] = q & 0x0F
                    rec = pred + q * step
                    if rec > 32767.0:
                        rec = 32767.0
                    elif rec < -32768.0:
                        rec = -32768.0
                    e = block[i] - rec
                    err += e * e
                    ts2 = ts1
                    ts1 = rec
                if err < best_err:
                    best_err = err
                    best_filt = f_idx
                    best_shift = sv_try
                    best_s1, best_s2 = ts1, ts2
                    best_nibbles = nibbles

        s_1, s_2 = best_s1, best_s2
        flags = 0x01 if (b == num_blocks - 1) else 0x00
        body.append(((best_filt & 0x0F) << 4) | (best_shift & 0x0F))
        body.append(flags)
        for i in range(0, 28, 2):
            body.append((best_nibbles[i] & 0x0F) | ((best_nibbles[i + 1] & 0x0F) << 4))

    # Append 16-byte silent end block with flag 0x07
    body += b"\x00\x07" + b"\x00" * 14
    name_bytes = name.encode("ascii", "ignore")[:16].ljust(16, b"\x00")
    hdr = struct.pack(">4sIIII", b"VAGp", 0x20, 0, len(body), sample_rate)
    hdr += b"\x00" * 12 + name_bytes
    assert len(hdr) == 48
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(hdr + bytes(body))


def convert_sfx_vag(src: Path, dst: Path, name: str) -> None:
    if dst.exists() and dst.stat().st_size > 64:
        return
    with tempfile.TemporaryDirectory() as td:
        tmp_wav = Path(td) / "sfx.wav"
        subprocess.run(
            [
                "ffmpeg", "-y", "-loglevel", "error", "-i", str(src),
                "-ac", "1", "-ar", "22050", "-acodec", "pcm_s16le", str(tmp_wav),
            ],
            check=True,
        )
        with wave.open(str(tmp_wav), "rb") as w:
            sr = w.getframerate()
            pcm = np.frombuffer(w.readframes(w.getnframes()), dtype="<i2")
    encode_vag(pcm, sr, dst, name)


def convert_cdda_wav(src: Path, dst: Path) -> None:
    dst.parent.mkdir(parents=True, exist_ok=True)
    if dst.exists() and dst.stat().st_size > 1000:
        return
    subprocess.run(
        [
            "ffmpeg", "-y", "-loglevel", "error", "-i", str(src),
            "-ac", "2", "-ar", "44100", "-acodec", "pcm_s16le", "-fflags", "+bitexact",
            str(dst),
        ],
        check=True,
    )


def build_font_bin(codepoints: set[int], out_path: Path) -> dict[int, int]:
    """Pack 12x12 2bpp anti-aliased glyphs into FONT.BIN.
    Format:
      Header: magic='MC2F', version=1, glyph_count, cell=12 (16 bytes)
      Table:  uint32_t codepoints[glyph_count]
      Glyphs: glyph_count * (uint8_t adv, int8_t bx, int8_t by, uint8_t pad, uint8_t bitmap[36])
    """
    font_main = ImageFont.truetype(str(FONT_MAIN), 11, layout_engine=ImageFont.Layout.BASIC)
    font_fb = ImageFont.truetype(str(FONT_FALLBACK), 11, layout_engine=ImageFont.Layout.BASIC)
    sorted_cps = sorted(codepoints)
    cp_to_idx = {cp: i for i, cp in enumerate(sorted_cps)}

    ascent, _ = font_main.getmetrics()
    baseline = min(10, max(9, ascent))

    cp_bytes = bytearray()
    glyph_bytes = bytearray()

    for cp in sorted_cps:
        cp_bytes += struct.pack("<I", cp)
        if cp < 0x20:
            glyph_bytes += struct.pack("<BbbB", 0, 0, 0, 0) + b"\x00" * 36
            continue

        ch = chr(cp)
        fnt = font_main
        try:
            mask = fnt.getmask(ch, mode="L")
            if ch not in (" ", "\u3000", "\t") and mask.size == (0, 0):
                fnt = font_fb
        except Exception:
            fnt = font_fb

        img = Image.new("L", (12, 12), 0)
        draw = ImageDraw.Draw(img)
        if not ch.isspace():
            try:
                draw.text((0, baseline), ch, font=fnt, fill=255, anchor="ls")
            except Exception:
                pass

        try:
            adv = max(3, min(12, int(round(fnt.getlength(ch)))))
        except Exception:
            adv = 6 if cp < 128 else 11
        if cp == 0x3000:
            adv = 11
        elif cp == 0x20:
            adv = 4

        arr = np.asarray(img, dtype=np.uint8)
        # Quantize 0..255 -> 2-bit levels 0..3:
        # <48 -> 0, 48..127 -> 1, 128..207 -> 2, >=208 -> 3
        q = np.zeros_like(arr)
        q[arr >= 48] = 1
        q[arr >= 128] = 2
        q[arr >= 208] = 3
        # Pack 4 pixels per byte (LSB first: px0 | px1<<2 | px2<<4 | px3<<6), 3 bytes/row * 12 = 36B
        packed = (
            q[:, 0::4]
            | (q[:, 1::4] << 2)
            | (q[:, 2::4] << 4)
            | (q[:, 3::4] << 6)
        ).astype(np.uint8).tobytes()
        assert len(packed) == 36
        glyph_bytes += struct.pack("<BbbB", adv, 0, 0, 0)
        glyph_bytes += packed

    header = struct.pack("<4s3I", b"MC2F", 1, len(sorted_cps), 12)
    out_path.write_bytes(header + cp_bytes + glyph_bytes)
    print(f"FONT.BIN: {len(sorted_cps)} glyphs ({(len(header) + len(cp_bytes) + len(glyph_bytes)) / 1024:.1f} KiB)")
    return cp_to_idx


def main() -> None:
    data = json.loads(EXPORT_JSON.read_text("utf-8"))
    CD_DATA.mkdir(parents=True, exist_ok=True)
    (CD_DATA / "BG").mkdir(exist_ok=True)
    (CD_DATA / "CH").mkdir(exist_ok=True)
    (CD_DATA / "SFX").mkdir(exist_ok=True)
    BGM_DIR.mkdir(parents=True, exist_ok=True)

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
        write_bg_psb(im, CD_DATA / "TITLEBG.PSB")
    with Image.open(TITLE_LOGO_SRC) as raw_logo:
        logo = raw_logo.convert("RGBA")
        bbox = logo.getbbox()
        if bbox:
            logo = logo.crop(bbox)
        scale = min(210.0 / logo.width, 112.0 / logo.height)
        nw = max(1, round(logo.width * scale))
        nh = max(1, round(logo.height * scale))
        logo = logo.resize((nw, nh), Image.Resampling.LANCZOS)
        logo_canvas = Image.new("RGBA", (240, 120), (0, 0, 0, 0))
        logo_canvas.alpha_composite(logo, ((240 - nw) // 2, (120 - nh) // 2))
        write_rgba_psc(logo_canvas, CD_DATA / "TITLELG.PSC")

    build_steam_qr_assets(CD_DATA / "STEAMQR.PSC", PREVIEW_DIR / "steam-qr-source.png")

    # 2. SFX (.VAG) & CD-DA BGM (.WAV)
    convert_sfx_vag(SFX_CLICK_SRC, CD_DATA / "SFX" / "CLICK.VAG", "CLICK")
    convert_sfx_vag(SFX_CONFIRM_SRC, CD_DATA / "SFX" / "CONFIRM.VAG", "CONFIRM")
    convert_cdda_wav(TITLE_BGM_SRC, BGM_DIR / "T02.WAV")
    for idx, bgm in enumerate(bgm_paths):
        convert_cdda_wav(PROJECT_ROOT / bgm, BGM_DIR / f"T{idx + 3:02d}.WAV")

    # 3. BGs & Characters
    for idx, bg in enumerate(bg_paths):
        out = CD_DATA / "BG" / f"BG{idx:03d}.PSB"
        if bg == "chapter-title:1":
            write_bg_psb(render_chapter_title(1), out)
        elif bg == "chapter-title:2":
            write_bg_psb(render_chapter_title(2), out)
        else:
            with Image.open(PROJECT_ROOT / bg) as im:
                write_bg_psb(im, out)

    char_is_prop: dict[str, bool] = {}
    for idx, cp in enumerate(char_paths):
        char_is_prop[cp] = write_char_psc(PROJECT_ROOT / cp, CD_DATA / "CH" / f"CH{idx:03d}.PSC")

    # 4. Collect all codepoints and build FONT.BIN FIRST so stories store uint16_t glyph indices!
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

    cp_to_idx = build_font_bin(codepoints, CD_DATA / "FONT.BIN")

    # 5. Pack STORY_JA.BIN & STORY_ZH.BIN using uint16_t glyph indices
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
            rec += struct.pack("<hhBBBB", bg_id, bgm_id, len(actors), len(choices), flags, 0)
            for i in range(3):
                if i < len(actors):
                    a = actors[i]
                    path = a.get("path")
                    cid = char_map.get(path, -1) if path else -1
                    is_prop = char_is_prop.get(path, False) if path else False
                    if three_standing and i in three_slot_cx:
                        cx = three_slot_cx[i]
                        by = 208
                        scale_pct = 84
                    else:
                        cx = max(44, min(276, round(a["pos_x"] * 3.2)))
                        by = max(80, min(216, 216 - round(a["pos_y"] * 2.16)))
                        scale_pct = 100
                    aflags = ACTOR_FLAG_FLIP if a.get("flip") else 0
                    if is_prop:
                        aflags |= ACTOR_FLAG_FRONT
                    elif has_focus_speaker:
                        if a.get("id") == spk_aid:
                            aflags |= ACTOR_FLAG_FRONT
                        else:
                            aflags |= ACTOR_FLAG_DIMMED
                    rec += struct.pack("<hhhBB", cid, cx, by, aflags, scale_pct)
                else:
                    rec += struct.pack("<hhhBB", -1, 0, 216, 0, 100)

            padded_edges = [edges[i] if i < len(edges) else 0xFFFF for i in range(4)]
            rec += struct.pack("<4H", *padded_edges)

            spk_off, spk_len = intern_str(n.get("speaker"))
            txt_off, txt_len = intern_str(n.get("text"))
            ch_offs, ch_lens = [], []
            for i in range(4):
                o, l = intern_str(choices[i] if i < len(choices) else None)
                ch_offs.append(o)
                ch_lens.append(l)

            rec += struct.pack("<6I", spk_off, txt_off, *ch_offs)
            rec += struct.pack("<6H", spk_len, txt_len, *ch_lens)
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
        (CD_DATA / out_name).write_bytes(hdr + node_bytes + pool_bytes)
        print(f"{out_name}: {len(nodes)} nodes, {len(pool)} glyph indices ({(len(hdr) + len(node_bytes) + len(pool_bytes)) / 1024:.1f} KiB)")

    total_data = sum(p.stat().st_size for p in CD_DATA.rglob("*") if p.is_file())
    total_bgm = sum(p.stat().st_size for p in BGM_DIR.rglob("*") if p.is_file())
    print(f"Total PS1 DATA payload: {total_data / 1024 / 1024:.2f} MiB, CD-DA WAVs: {total_bgm / 1024 / 1024:.2f} MiB")


if __name__ == "__main__":
    main()
