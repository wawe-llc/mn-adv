#!/usr/bin/env python3
"""Pack NEC PC-FX Free Edition assets:
- 256x240 16-bit YUV (Y8U4V4) Title BG + 23 Story BGs
- 128x216 16-bit YUV + 2bpp alpha Characters (horizontal-only crop preserves stature)
- 200x100 16-bit YUV + 2bpp alpha Title Logo
- 112x112 16-bit YUV Steam QR card (100x100 4px/mod QR for https://mc2.wawe.jp/)
- 12x12 2bpp anti-aliased glyph atlas FONT.BIN
- uint16_t glyph-indexed STORY_JA.BIN & STORY_ZH.BIN
- Sector-aligned DATA.BIN with TOC + 44.1 kHz 16-bit stereo CD-DA tracks (T02..T07)
"""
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
BUILD_ROOT = ROOT / "build" / "pcfx"
CD_DATA = BUILD_ROOT / "cd_data"
BGM_DIR = BUILD_ROOT / "bgm_wav"
PREVIEW_DIR = BUILD_ROOT / "preview"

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
    "PC-FX Free Edition (Ch.1-2)",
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
    "バックアップメモリにセーブ",
    "バックアップメモリからロード",
    "言語切替：日本語 / 简体中文",
    "タイトルへ戻る",
    "继续游戏（返回剧情）",
    "存档到备份记忆体 (BRAM)",
    "从备份记忆体读取存档",
    "切换语言：日本語 / 简体中文",
    "返回标题界面",
    "I:決定 II:非表示 III:保存 IV:言語 RUN",
    "I:确定 II:隐藏 III:存档 IV:语言 RUN",
    "セーブしました (BRAM)",
    "ロードしました (BRAM)",
    "セーブデータがありません",
    "BRAM エラー",
    "已保存至备份记忆体",
    "已从备份记忆体读取存档",
    "未找到存档数据",
    "备份记忆体读写失败",
    "Steam 製品版のご案内",
    "無料体験版（第1・2章）は",
    "ここまでです。",
    "第3章以降の物語・高画質CG・",
    "全6言語・実績は Steam 製品版",
    "でお楽しみ頂けます。",
    "右の QR コードをスマホで",
    "読み取りストアページへ。",
    "I / II / RUN：戻る  IV：言語切替",
    "Steam 完整版购买指引",
    "免费体验版（第1–2章）至此结束。",
    "第3章起的完整剧情、高清CG、",
    "6国语言与 Steam 成就可在",
    "Steam 完整版体验。",
    "请使用手机扫描右侧二维码",
    "前往 Steam 商店主页。",
    "I / II / RUN：返回  IV：切换语言",
    STEAM_STORE_URL,
    "0123456789/:-. I II III IV RUN SEL ▶▼",
]

ACTOR_FLAG_FLIP = 0x01
ACTOR_FLAG_DIMMED = 0x02
ACTOR_FLAG_FRONT = 0x04
THREE_ACTOR_SLOTS = (48, 128, 208)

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
    "別の中年の男": "zhaba",
    "另一位中年男子": "zhaba",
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
    "サラ": "guanggao",
    "萨仁": "guanggao",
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

BAYER_4X4 = (
    np.array(
        [
            [0, 8, 2, 10],
            [12, 4, 14, 6],
            [3, 11, 1, 9],
            [15, 7, 13, 5],
        ],
        dtype=np.float32,
    )
    / 16.0
    - 0.5
)


def rgb_to_yuv16_bytes(img: Image.Image, dither: bool = True) -> bytes:
    """Convert RGB PIL image to PC-FX 16-bit Y8U4V4 little-endian bytes."""
    arr = np.asarray(img.convert("RGB"), dtype=np.float32)
    h, w, _ = arr.shape
    r, g, b = arr[:, :, 0], arr[:, :, 1], arr[:, :, 2]

    y = np.clip(np.round(0.299 * r + 0.587 * g + 0.114 * b), 0, 255).astype(np.uint16)
    cb = -0.168736 * r - 0.331264 * g + 0.5 * b + 128.0
    cr = 0.5 * r - 0.418688 * g - 0.081312 * b + 128.0

    u_f = cb / 16.0
    v_f = cr / 16.0
    if dither:
        tile = np.tile(BAYER_4X4, ((h + 3) // 4, (w + 3) // 4))[:h, :w]
        neutral = (np.abs(r - g) < 2.0) & (np.abs(g - b) < 2.0)
        u_f = np.where(neutral, u_f, u_f + tile * 0.75)
        v_f = np.where(neutral, v_f, v_f + tile * 0.75)

    u = np.clip(np.round(u_f), 0, 15).astype(np.uint16)
    v = np.clip(np.round(v_f), 0, 15).astype(np.uint16)
    packed = ((y << 8) | (u << 4) | v).astype("<u2")
    return packed.tobytes()


def rgba_to_yuv16_alpha2(img: Image.Image) -> bytes:
    """Pack RGBA image into uint16_t Y8U4V4 pixels + 2bpp alpha (4 pixels/byte)."""
    rgba = np.asarray(img.convert("RGBA"), dtype=np.uint8)
    alpha = rgba[:, :, 3]
    rgb_img = Image.fromarray(rgba[:, :, :3], mode="RGB")
    yuv_bytes = rgb_to_yuv16_bytes(rgb_img, dither=True)

    # 2bpp alpha: 0 (<32), 1 (32..111), 2 (112..191), 3 (>=192)
    a2 = np.zeros_like(alpha, dtype=np.uint8)
    a2[alpha >= 32] = 1
    a2[alpha >= 112] = 2
    a2[alpha >= 192] = 3
    packed_a = (
        a2[:, 0::4]
        | (a2[:, 1::4] << 2)
        | (a2[:, 2::4] << 4)
        | (a2[:, 3::4] << 6)
    ).astype(np.uint8).tobytes()
    return yuv_bytes + packed_a


def cover_crop_256x240(img: Image.Image) -> Image.Image:
    w, h = img.size
    src_ratio = w / h
    dst_ratio = 256.0 / 240.0
    if src_ratio > dst_ratio:
        sh = 240
        sw = max(256, round(240 * src_ratio))
    else:
        sw = 256
        sh = max(240, round(256 / src_ratio))
    resized = img.convert("RGB").resize((sw, sh), Image.Resampling.LANCZOS)
    left = (sw - 256) // 2
    top = (sh - 240) // 2
    return resized.crop((left, top, left + 256, top + 240))


def render_chapter_title(chapter_num: int) -> Image.Image:
    canvas = Image.new("RGB", (512, 480), (14, 14, 16))
    if CHAPTER_INK_SRC.is_file():
        with Image.open(CHAPTER_INK_SRC) as raw:
            ink = raw.convert("RGBA")
            scale = 340.0 / ink.height
            iw = max(1, round(ink.width * scale))
            ih = max(1, round(ink.height * scale))
            ink = ink.resize((iw, ih), Image.Resampling.LANCZOS)
            rgba = canvas.convert("RGBA")
            rgba.alpha_composite(ink, ((512 - iw) // 2, (480 - ih) // 2))
            canvas = rgba.convert("RGB")
    draw = ImageDraw.Draw(canvas)
    title = "第一話・東風に乗せて" if chapter_num == 1 else "第二話・学堂のひとこま"
    font = ImageFont.truetype(str(FONT_MAIN), 26, layout_engine=ImageFont.Layout.BASIC)
    bbox = draw.textbbox((0, 0), title, font=font)
    tw = bbox[2] - bbox[0]
    draw.text(((512 - tw) // 2, 224), title, font=font, fill=(238, 232, 220))
    return canvas


def pack_char_asset(src_path: Path) -> tuple[bytes, bool]:
    """Pack character sprite into 128x216 YUV16 + 2bpp alpha."""
    with Image.open(src_path) as raw:
        sp = raw.convert("RGBA")
        orig_w, orig_h = sp.size
        bbox = sp.getbbox()
        is_prop = orig_w > orig_h * 1.2
        if is_prop:
            if bbox:
                sp = sp.crop(bbox)
            scale = min(124.0 / sp.width, 88.0 / sp.height)
            nw = max(1, round(sp.width * scale))
            nh = max(1, round(sp.height * scale))
            sp = sp.resize((nw, nh), Image.Resampling.LANCZOS)
            x = (128 - nw) // 2
            y = 28 + (92 - nh) // 2
        else:
            # Crop horizontal margins ONLY to preserve vertical child-vs-adult stature padding
            if bbox:
                sp = sp.crop((bbox[0], 0, bbox[2], orig_h))
            scale = min(204.0 / sp.height, 124.0 / sp.width)
            nw = max(1, round(sp.width * scale))
            nh = max(1, round(sp.height * scale))
            sp = sp.resize((nw, nh), Image.Resampling.LANCZOS)
            x = (128 - nw) // 2
            y = 216 - nh
    canvas = Image.new("RGBA", (128, 216), (0, 0, 0, 0))
    canvas.alpha_composite(sp, (x, y))
    return rgba_to_yuv16_alpha2(canvas), is_prop


def build_steam_qr_bytes(png_out: Path) -> bytes:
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
    box = 112                # 2px cobalt border + 4px white quiet zone on all 4 sides
    off = (box - qr_px) // 2 # 6px

    img = Image.new("RGB", (box, box), (255, 255, 255))
    px = img.load()
    cobalt = (40, 76, 125)
    for i in range(box):
        for b in (0, 1, box - 2, box - 1):
            px[i, b] = cobalt
            px[b, i] = cobalt

    for r, row in enumerate(matrix):
        for c, bit in enumerate(row):
            if bit:
                y0 = off + r * scale
                x0 = off + c * scale
                for dy in range(scale):
                    for dx in range(scale):
                        px[x0 + dx, y0 + dy] = (0, 0, 0)

    png_out.parent.mkdir(parents=True, exist_ok=True)
    img.save(png_out, "PNG")
    return rgb_to_yuv16_bytes(img, dither=False)


def convert_cdda_wav(src: Path, dst_wav: Path, dst_raw: Path) -> int:
    dst_wav.parent.mkdir(parents=True, exist_ok=True)
    if not (dst_wav.exists() and dst_wav.stat().st_size > 1000):
        subprocess.run(
            [
                "ffmpeg", "-y", "-loglevel", "error", "-i", str(src),
                "-ac", "2", "-ar", "44100", "-acodec", "pcm_s16le", "-fflags", "+bitexact",
                str(dst_wav),
            ],
            check=True,
        )
    # Also produce raw 2352-byte CD-frame-aligned PCM (min 300 frames = 4s)
    import wave
    with wave.open(str(dst_wav), "rb") as w:
        pcm = w.readframes(w.getnframes())
    min_bytes = 300 * 2352
    rem = len(pcm) % 2352
    if rem:
        pcm += b"\x00" * (2352 - rem)
    if len(pcm) < min_bytes:
        pcm += b"\x00" * (min_bytes - len(pcm))
    dst_raw.write_bytes(pcm)
    return len(pcm) // 2352


def build_font_bin(codepoints: set[int]) -> tuple[bytes, dict[int, int]]:
    """12x12 2bpp anti-aliased glyphs (same format as MC2F v1)."""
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
        q = np.zeros_like(arr)
        q[arr >= 48] = 1
        q[arr >= 128] = 2
        q[arr >= 208] = 3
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
    blob = header + cp_bytes + glyph_bytes
    print(f"FONT.BIN: {len(sorted_cps)} glyphs ({len(blob) / 1024:.1f} KiB)")
    return blob, cp_to_idx


def main() -> None:
    data = json.loads(EXPORT_JSON.read_text("utf-8"))
    CD_DATA.mkdir(parents=True, exist_ok=True)
    BGM_DIR.mkdir(parents=True, exist_ok=True)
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

    print(f"Assets: {len(bg_paths)} BGs, {len(char_paths)} Chars, {len(bgm_paths)} BGMs")

    # 1. Audio CD-DA tracks (Track 2 = Title BGM, Tracks 3..7 = 5 Story BGMs)
    track_frames: list[tuple[int, Path, int]] = []
    t2_frames = convert_cdda_wav(TITLE_BGM_SRC, BGM_DIR / "T02.WAV", BGM_DIR / "T02.PCM")
    track_frames.append((2, BGM_DIR / "T02.PCM", t2_frames))
    for idx, bgm in enumerate(bgm_paths):
        tno = idx + 3
        frames = convert_cdda_wav(PROJECT_ROOT / bgm, BGM_DIR / f"T{tno:02d}.WAV", BGM_DIR / f"T{tno:02d}.PCM")
        track_frames.append((tno, BGM_DIR / f"T{tno:02d}.PCM", frames))
    print("CD-DA tracks:", [(t, f"{fr/75:.1f}s") for t, _, fr in track_frames])

    # 2. Title BG + Title Logo + Steam QR
    with Image.open(TITLE_BG_SRC) as im:
        title_bg_bytes = rgb_to_yuv16_bytes(cover_crop_256x240(im), dither=True)
    with Image.open(TITLE_LOGO_SRC) as raw_logo:
        logo = raw_logo.convert("RGBA")
        bbox = logo.getbbox()
        if bbox:
            logo = logo.crop(bbox)
        scale = min(196.0 / logo.width, 96.0 / logo.height)
        nw = max(1, round(logo.width * scale))
        nh = max(1, round(logo.height * scale))
        logo = logo.resize((nw, nh), Image.Resampling.LANCZOS)
        logo_canvas = Image.new("RGBA", (200, 100), (0, 0, 0, 0))
        logo_canvas.alpha_composite(logo, ((200 - nw) // 2, (100 - nh) // 2))
        title_logo_bytes = rgba_to_yuv16_alpha2(logo_canvas)

    steam_qr_bytes = build_steam_qr_bytes(PREVIEW_DIR / "steam-qr-source.png")

    # 3. Story BGs & Characters
    bg_blobs: list[bytes] = []
    for bg in bg_paths:
        if bg == "chapter-title:1":
            bg_blobs.append(rgb_to_yuv16_bytes(cover_crop_256x240(render_chapter_title(1)), dither=True))
        elif bg == "chapter-title:2":
            bg_blobs.append(rgb_to_yuv16_bytes(cover_crop_256x240(render_chapter_title(2)), dither=True))
        else:
            with Image.open(PROJECT_ROOT / bg) as im:
                bg_blobs.append(rgb_to_yuv16_bytes(cover_crop_256x240(im), dither=True))

    char_blobs: list[bytes] = []
    char_is_prop: dict[str, bool] = {}
    for cp in char_paths:
        blob, is_prop = pack_char_asset(PROJECT_ROOT / cp)
        char_blobs.append(blob)
        char_is_prop[cp] = is_prop

    # 4. Font + Story binaries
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

    font_blob, cp_to_idx = build_font_bin(codepoints)

    story_blobs: dict[str, bytes] = {}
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
                        scale_pct = 82
                    else:
                        cx = max(44, min(212, round(a["pos_x"] * 2.56)))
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
            assert len(rec) == 76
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
        blob = hdr + node_bytes + pool_bytes
        story_blobs[out_name] = blob
        print(f"{out_name}: {len(nodes)} nodes, {len(pool)} glyph indices ({len(blob) / 1024:.1f} KiB)")

    # 5. Pack sector-aligned DATA.BIN with TOC
    # Entry order:
    #   0: FONT.BIN
    #   1: STORY_JA.BIN
    #   2: STORY_ZH.BIN
    #   3: TITLEBG
    #   4: TITLELG
    #   5: STEAMQR
    #   6 .. 6+bg_count-1: BGs
    #   6+bg_count .. : Chars
    entries: list[bytes] = [
        font_blob,
        story_blobs["STORY_JA.BIN"],
        story_blobs["STORY_ZH.BIN"],
        title_bg_bytes,
        title_logo_bytes,
        steam_qr_bytes,
    ] + bg_blobs + char_blobs

    entry_count = len(entries)
    toc_bytes_len = 16 + entry_count * 8
    toc_sectors = (toc_bytes_len + 2047) // 2048

    data_body = bytearray()
    toc_records = bytearray()
    cur_rel_lba = toc_sectors
    for blob in entries:
        secs = (len(blob) + 2047) // 2048
        toc_records += struct.pack("<II", cur_rel_lba, len(blob))
        data_body += blob
        pad = secs * 2048 - len(blob)
        if pad:
            data_body += b"\x00" * pad
        cur_rel_lba += secs

    toc_hdr = struct.pack("<4sIII", b"MC2D", 1, entry_count, len(bg_blobs))
    toc_raw = toc_hdr + toc_records
    toc_padded = toc_raw + b"\x00" * (toc_sectors * 2048 - len(toc_raw))

    data_bin = bytes(toc_padded) + bytes(data_body)
    (CD_DATA / "DATA.BIN").write_bytes(data_bin)

    meta = {
        "entry_count": entry_count,
        "bg_count": len(bg_blobs),
        "char_count": len(char_blobs),
        "bgm_count": len(bgm_paths),
        "toc_sectors": toc_sectors,
        "data_sectors": len(data_bin) // 2048,
        "cdda_tracks": [{"track": t, "pcm": p.name, "frames": fr} for t, p, fr in track_frames],
    }
    (CD_DATA / "pack_meta.json").write_text(json.dumps(meta, indent=2), "utf-8")
    print(f"DATA.BIN: {len(data_bin) / 1024 / 1024:.2f} MiB ({len(data_bin) // 2048} sectors, {entry_count} entries)")


if __name__ == "__main__":
    main()
