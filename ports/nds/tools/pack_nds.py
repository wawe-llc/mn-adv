#!/usr/bin/env python3
"""Pack Nintendo DS Free Edition assets (NitroFS binary story, 12px glyph atlas,
256x192 ABGR1555 BGs, RGB555+A8 character sprites, 16kHz PCM WAVs, Steam QR, 32x32 icon)."""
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
NITRO_DIR = ROOT / "build" / "nds" / "nitrofiles"
PREVIEW_DIR = ROOT / "build" / "nds" / "preview"
NDS_PORT_DIR = ROOT / "ports" / "nds"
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
    "Nintendo DS Free Edition (Ch.1-2)",
    "mn-adv Demo",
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
    "セーブ (mnadv_demo.sav)",
    "ロード",
    "言語切替：日本語 / 简体中文",
    "タイトルへ戻る",
    "继续游戏（返回剧情）",
    "保存进度 (mnadv_demo.sav)",
    "读取存档",
    "切换语言：日本語 / 简体中文",
    "返回标题界面",
    "次へ",
    "非表示",
    "保存",
    "言語",
    "MENU",
    "继续",
    "隐藏",
    "存档",
    "语言",
    "菜单",
    "[UI非表示中] タップ / B で戻る",
    "[界面已隐藏] 点击屏幕 / 按B恢复",
    "セーブしました",
    "ロードしました",
    "セーブが見つかりません",
    "已保存进度",
    "已读取存档",
    "未找到存档",
    "Steam 製品版のご案内",
    "無料体験版(第1・2章)",
    "はここまでです。",
    "第3章以降の物語と",
    "高画質CG・全6言語・",
    "実績は右のQRから！",
    "A/B：戻る   Y：言語切替",
    "A:次へ B:非表示 X:保存 Y:言語 START",
    "戻る (A/B)",
    "言語切替 (Y)",
    "Steam 完整版购买指引",
    "免费体验版(第1–2章)",
    "至此结束。",
    "第3章起完整剧情、",
    "高清CG、6国语言",
    "与成就请扫右侧二维码",
    "A/B：返回   Y：切换语言",
    "A:确定 B:隐藏 X:存档 Y:语言 START:菜单",
    "返回 (A/B)",
    "切换语言 (Y)",
    "Scan QR / 手机扫码前往 Steam",
    "https://mc2.wawe.jp/",
    "0123456789/",
    "▼",
]

ACTOR_FLAG_FLIP = 0x01
ACTOR_FLAG_DIMMED = 0x02
ACTOR_FLAG_FRONT = 0x04
THREE_ACTOR_SLOTS = (46, 128, 210)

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


def rgb_to_nds_abgr1555_bytes(img: Image.Image) -> bytes:
    """Convert an RGB PIL Image to little-endian NDS ABGR1555 (bit15=1, B5, G5, R5)."""
    arr = np.asarray(img.convert("RGB"), dtype=np.uint16)
    r = (arr[:, :, 0] >> 3) & 0x1F
    g = (arr[:, :, 1] >> 3) & 0x1F
    b = (arr[:, :, 2] >> 3) & 0x1F
    packed = (0x8000 | (b << 10) | (g << 5) | r).astype("<u2")
    return packed.tobytes()


def rgba_to_rgb555_alpha(img: Image.Image) -> tuple[bytes, bytes]:
    """Convert an RGBA image to RGB555 (little-endian u16 with bit15=1) and u8 alpha."""
    arr = np.asarray(img.convert("RGBA"), dtype=np.uint16)
    r = (arr[:, :, 0] >> 3) & 0x1F
    g = (arr[:, :, 1] >> 3) & 0x1F
    b = (arr[:, :, 2] >> 3) & 0x1F
    a = arr[:, :, 3].astype(np.uint8)
    rgb555 = (0x8000 | (b << 10) | (g << 5) | r).astype("<u2").tobytes()
    return rgb555, a.tobytes()


def cover_crop_256x192(img: Image.Image) -> Image.Image:
    w, h = img.size
    src_ratio = w / h
    dst_ratio = 256.0 / 192.0
    if src_ratio > dst_ratio:
        sh = 192
        sw = max(256, round(192 * src_ratio))
    else:
        sw = 256
        sh = max(192, round(256 / src_ratio))
    resized = img.convert("RGB").resize((sw, sh), Image.Resampling.LANCZOS)
    left = (sw - 256) // 2
    top = (sh - 192) // 2
    return resized.crop((left, top, left + 256, top + 192))


def write_bg_bin(src_img: Image.Image, out_path: Path) -> None:
    cropped = cover_crop_256x192(src_img)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(rgb_to_nds_abgr1555_bytes(cropped))


def render_chapter_title(chapter_num: int) -> Image.Image:
    canvas = Image.new("RGB", (256, 192), (14, 14, 16))
    if CHAPTER_INK_SRC.is_file():
        with Image.open(CHAPTER_INK_SRC) as raw:
            ink = raw.convert("RGBA")
            scale = 136.0 / ink.height
            iw = max(1, round(ink.width * scale))
            ih = max(1, round(ink.height * scale))
            ink = ink.resize((iw, ih), Image.Resampling.LANCZOS)
            rgba = canvas.convert("RGBA")
            rgba.alpha_composite(ink, ((256 - iw) // 2, (192 - ih) // 2))
            canvas = rgba.convert("RGB")
    draw = ImageDraw.Draw(canvas)
    title = "第一話・東風に乗せて" if chapter_num == 1 else "第二話・学堂のひとこま"
    try:
        font = ImageFont.truetype(str(FONT_MAIN), 14, layout_engine=ImageFont.Layout.BASIC)
        bbox = draw.textbbox((0, 0), title, font=font)
        tw = bbox[2] - bbox[0]
        draw.text(((256 - tw) // 2, 88), title, font=font, fill=(238, 232, 220))
    except Exception:
        pass
    return canvas


def build_steam_qr_assets(bin_out: Path, png_out: Path) -> None:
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
    m_size = len(matrix)  # 25x25 for https://mc2.wawe.jp/
    scale = 3             # 3px/module -> 75x75 exact QR!
    qr_px = m_size * scale
    box = 92              # 1px border + 7-8px quiet zone + 75x75 QR + 7-8px quiet zone + 1px border

    canvas = Image.new("RGB", (box, box), (255, 255, 255))
    draw = ImageDraw.Draw(canvas)
    blue = (40, 76, 125)
    draw.rectangle((0, 0, box - 1, box - 1), outline=blue, width=1)
    off = (box - qr_px) // 2
    for r, row in enumerate(matrix):
        for c, bit in enumerate(row):
            if bit:
                x0 = off + c * scale
                y0 = off + r * scale
                draw.rectangle((x0, y0, x0 + scale - 1, y0 + scale - 1), fill=(0, 0, 0))

    bin_out.parent.mkdir(parents=True, exist_ok=True)
    bin_out.write_bytes(rgb_to_nds_abgr1555_bytes(canvas))
    png_out.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(png_out, "PNG")
    print(f"STEAMQR.BIN: card={box}x{box}, matrix={m_size}x{m_size}, module_px={scale}, qr={qr_px}x{qr_px}, quiet={off-1}px -> {bin_out}")

    # Crisp 232x22 URL badge showing the exact Steam Store URL
    url_im = Image.new("RGB", (232, 22), (252, 232, 178))
    udraw = ImageDraw.Draw(url_im)
    udraw.rectangle((0, 0, 231, 21), outline=(40, 76, 125), width=1)
    ufont = ImageFont.truetype(str(FONT_FALLBACK), 10, layout_engine=ImageFont.Layout.BASIC)
    ubbox = udraw.textbbox((0, 0), STEAM_STORE_URL, font=ufont)
    uw = ubbox[2] - ubbox[0]
    uh = ubbox[3] - ubbox[1]
    udraw.text(((232 - uw) // 2, (22 - uh) // 2 - ubbox[1]), STEAM_STORE_URL, font=ufont, fill=(24, 44, 76))
    (bin_out.parent / "STEAMURL.BIN").write_bytes(rgb_to_nds_abgr1555_bytes(url_im))


def write_char_bin(src_path: Path, out_path: Path) -> bool:
    with Image.open(src_path) as raw:
        sp = raw.convert("RGBA")
        orig_w, orig_h = sp.size
        bbox = sp.getbbox()
        is_prop = orig_w > orig_h * 1.2
        if is_prop:
            if bbox:
                sp = sp.crop(bbox)
            scale = min(140.0 / sp.width, 96.0 / sp.height)
            nw = max(1, round(sp.width * scale))
            nh = max(1, round(sp.height * scale))
            sp = sp.resize((nw, nh), Image.Resampling.LANCZOS)
            full_w, full_h = nw, nh
            off_y = 0
        else:
            # Crop horizontal transparent margins only, preserving vertical top padding
            # so child-vs-adult stature remains faithful at uniform 180px canvas height.
            if bbox:
                sp = sp.crop((bbox[0], 0, bbox[2], orig_h))
            scale = 180.0 / orig_h
            full_w = max(1, round(sp.width * scale))
            full_h = max(1, round(orig_h * scale))
            sp = sp.resize((full_w, full_h), Image.Resampling.LANCZOS)
            # Tightly trim transparent top/sides after resizing while keeping bottom aligned to full_h
            tb = sp.getbbox()
            if tb:
                off_y = tb[1]
                sp = sp.crop((tb[0], tb[1], tb[2], full_h))
            else:
                off_y = 0
                sp = sp.crop((0, 0, 1, 1))

    cw, ch = sp.size
    rgb555, alpha = rgba_to_rgb555_alpha(sp)
    hdr = struct.pack("<4sHHHHHHH", b"MC2C", cw, ch, full_w, full_h, off_y, 1 if is_prop else 0, 0)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(hdr + rgb555 + alpha)
    return is_prop


def write_title_logo(out_path: Path) -> None:
    with Image.open(TITLE_LOGO_SRC) as raw_logo:
        logo = raw_logo.convert("RGBA")
        bbox = logo.getbbox()
        if bbox:
            logo = logo.crop(bbox)
        scale = min(168.0 / logo.width, 72.0 / logo.height)
        nw = max(1, round(logo.width * scale))
        nh = max(1, round(logo.height * scale))
        logo = logo.resize((nw, nh), Image.Resampling.LANCZOS)
    rgb555, alpha = rgba_to_rgb555_alpha(logo)
    hdr = struct.pack("<4sHHHH", b"MC2I", nw, nh, 0, 0)
    out_path.write_bytes(hdr + rgb555 + alpha)


def write_nds_icon(out_path: Path) -> None:
    """Create a 32x32 16-color indexed GIF icon for ndstool banner."""
    if TITLE_LOGO_SRC.is_file():
        with Image.open(TITLE_LOGO_SRC) as raw:
            im = raw.convert("RGBA")
            bb = im.getbbox()
            if bb:
                im = im.crop(bb)
    else:
        im = Image.new("RGBA", (32, 32), (40, 76, 125, 255))

    bg = Image.new("RGBA", (32, 32), (248, 242, 224, 255))
    draw = ImageDraw.Draw(bg)
    draw.rectangle((0, 0, 31, 31), outline=(40, 76, 125, 255), width=2)
    scale = min(26.0 / im.width, 26.0 / im.height)
    nw = max(1, round(im.width * scale))
    nh = max(1, round(im.height * scale))
    im = im.resize((nw, nh), Image.Resampling.LANCZOS)
    bg.alpha_composite(im, ((32 - nw) // 2, (32 - nh) // 2))

    # Quantize to 16 colors (NDS banner icon requirement: <=16 colors, palette index 0 transparent)
    q = bg.convert("RGB").quantize(colors=15, method=Image.Quantize.MEDIANCUT)
    # Shift palette by 1 so index 0 is reserved transparent color (unused here)
    arr = np.asarray(q, dtype=np.uint8) + 1
    pal = q.getpalette()[: 15 * 3]
    full_pal = [0, 0, 0] + pal + [0] * (256 * 3 - 3 - len(pal))
    out_im = Image.fromarray(arr, mode="P")
    out_im.putpalette(full_pal)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_im.save(out_path, format="GIF", transparency=0)


def convert_wav(src: Path, dst: Path) -> None:
    dst.parent.mkdir(parents=True, exist_ok=True)
    if dst.exists() and dst.stat().st_size > 100:
        return
    cmd = [
        "ffmpeg",
        "-y",
        "-loglevel",
        "error",
        "-i",
        str(src),
        "-ac",
        "1",
        "-ar",
        "16000",
        "-acodec",
        "pcm_s16le",
        "-map_metadata",
        "-1",
        "-fflags",
        "+bitexact",
        str(dst),
    ]
    subprocess.run(cmd, check=True)


def build_font_bin(codepoints: set[int], out_path: Path) -> None:
    """Pack crisp 12px glyphs into 14x14 4-bit anti-aliased cells (98 bytes bitmap/glyph)."""
    font_main = ImageFont.truetype(str(FONT_MAIN), 12, layout_engine=ImageFont.Layout.BASIC)
    font_fb = ImageFont.truetype(str(FONT_FALLBACK), 12, layout_engine=ImageFont.Layout.BASIC)
    sorted_cps = sorted(codepoints)
    ascent, _descent = font_main.getmetrics()
    baseline = min(12, max(10, ascent))

    cell = 14
    packed_bytes = (cell // 2) * cell  # 7 * 14 = 98 bytes

    records = bytearray()
    for cp in sorted_cps:
        if cp < 0x20:
            records += struct.pack("<IBbbB", cp, 0, 0, 0, 0)
            records += b"\x00" * packed_bytes
            continue
        ch = chr(cp)
        fnt = font_main
        try:
            mask = fnt.getmask(ch, mode="L")
            if ch not in (" ", "\u3000", "\t") and mask.size == (0, 0):
                fnt = font_fb
        except Exception:
            fnt = font_fb

        img = Image.new("L", (cell, cell), 0)
        draw = ImageDraw.Draw(img)
        if not ch.isspace():
            try:
                draw.text((1, baseline), ch, font=fnt, fill=255, anchor="ls")
            except Exception:
                pass
        try:
            adv = max(3, min(14, int(round(fnt.getlength(ch)))))
        except Exception:
            adv = 7 if cp < 128 else 12
        if cp == 0x3000:
            adv = 12
        elif cp == 0x20:
            adv = 4

        arr = np.asarray(img, dtype=np.uint8)
        q = (arr >> 4) & 0x0F
        packed = ((q[:, 0::2] << 4) | q[:, 1::2]).astype(np.uint8).tobytes()
        assert len(packed) == packed_bytes
        records += struct.pack("<IBbbB", cp, adv, -1, 0, 0)
        records += packed

    header = struct.pack("<4s3I", b"MC2F", 1, len(sorted_cps), cell)
    out_path.write_bytes(header + records)
    print(f"FONT.BIN: {len(sorted_cps)} glyphs ({(len(header) + len(records)) / 1024:.1f} KiB)")


def main() -> None:
    data = json.loads(EXPORT_JSON.read_text("utf-8"))
    NITRO_DIR.mkdir(parents=True, exist_ok=True)
    (NITRO_DIR / "BG").mkdir(exist_ok=True)
    (NITRO_DIR / "CH").mkdir(exist_ok=True)
    (NITRO_DIR / "BGM").mkdir(exist_ok=True)
    (NITRO_DIR / "SFX").mkdir(exist_ok=True)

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

    # 1. Title graphics + NDS icon + audio + Steam QR
    with Image.open(TITLE_BG_SRC) as im:
        write_bg_bin(im, NITRO_DIR / "TITLEBG.BIN")
    write_title_logo(NITRO_DIR / "TITLELG.BIN")
    write_nds_icon(NDS_PORT_DIR / "icon.gif")

    convert_wav(TITLE_BGM_SRC, NITRO_DIR / "BGM" / "TITLE.WAV")
    convert_wav(SFX_CLICK_SRC, NITRO_DIR / "SFX" / "CLICK.WAV")
    convert_wav(SFX_CONFIRM_SRC, NITRO_DIR / "SFX" / "CONFIRM.WAV")
    build_steam_qr_assets(NITRO_DIR / "STEAMQR.BIN", PREVIEW_DIR / "steam-qr-source.png")

    # 2. Story BGs, Characters, BGMs
    for idx, bg in enumerate(bg_paths):
        out = NITRO_DIR / "BG" / f"BG{idx:03d}.BIN"
        if bg == "chapter-title:1":
            write_bg_bin(render_chapter_title(1), out)
        elif bg == "chapter-title:2":
            write_bg_bin(render_chapter_title(2), out)
        else:
            with Image.open(PROJECT_ROOT / bg) as im:
                write_bg_bin(im, out)

    char_is_prop: dict[str, bool] = {}
    for idx, cp in enumerate(char_paths):
        char_is_prop[cp] = write_char_bin(PROJECT_ROOT / cp, NITRO_DIR / "CH" / f"CH{idx:03d}.BIN")

    for idx, bgm in enumerate(bgm_paths):
        convert_wav(PROJECT_ROOT / bgm, NITRO_DIR / "BGM" / f"B{idx:02d}.WAV")

    # 3. Story binary tables + codepoint collection
    codepoints: set[int] = set(range(0x20, 0x7F)) | {ord("\n")}
    for s in EXTRA_UI_STRINGS:
        for ch in s:
            codepoints.add(ord(ch))

    for tag, out_name in [("ja", "STORY_JA.BIN"), ("zh-Hans", "STORY_ZH.BIN")]:
        nodes = data["locales"][tag]["nodes"]
        pool: list[int] = []

        def intern_str(s: str | None) -> tuple[int, int]:
            if not s:
                return 0, 0
            off = len(pool)
            for ch in s:
                cp = ord(ch)
                codepoints.add(cp)
                pool.append(cp)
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
                    if is_prop:
                        cx = 128
                        by = 144
                        scale_pct = 100
                    elif three_standing and i in three_slot_cx:
                        cx = three_slot_cx[i]
                        by = 192
                        scale_pct = 84
                    else:
                        cx = max(36, min(220, round(a["pos_x"] * 2.56)))
                        by = max(48, min(192, 192 - round(a["pos_y"] * 1.92)))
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
                    rec += struct.pack("<hhhBB", -1, 0, 192, 0, 100)

            padded_edges = [edges[i] if i < len(edges) else 0xFFFF for i in range(4)]
            rec += struct.pack("<4H", *padded_edges)

            spk_off, spk_len = intern_str(n.get("speaker"))
            txt_off, txt_len = intern_str(n.get("text"))
            ch_offs, ch_lens = [], []
            for i in range(4):
                o, l = intern_str(choices[i] if i < len(choices) else None)
                ch_offs.append(o)
                ch_lens.append(l)

            rec += struct.pack("<4I", spk_off, spk_len, txt_off, txt_len)
            rec += struct.pack("<4I", *ch_offs)
            rec += struct.pack("<4I", *ch_lens)
            assert len(rec) == 88
            node_bytes += rec

        hdr = struct.pack(
            "<4s6I",
            b"MC2N",
            1,
            len(nodes),
            len(bg_paths),
            len(char_paths),
            len(bgm_paths),
            len(pool),
        )
        pool_bytes = struct.pack(f"<{len(pool)}I", *pool) if pool else b""
        (NITRO_DIR / out_name).write_bytes(hdr + node_bytes + pool_bytes)
        print(f"{out_name}: {len(nodes)} nodes, {len(pool)} codepoints")

    # 4. Glyph atlas font
    build_font_bin(codepoints, NITRO_DIR / "FONT.BIN")

    total = sum(p.stat().st_size for p in NITRO_DIR.rglob("*") if p.is_file())
    print(f"Total NDS NitroFS payload: {total / 1024 / 1024:.2f} MiB in {NITRO_DIR}")


if __name__ == "__main__":
    main()
