#!/usr/bin/env python3
"""Pack Nintendo Wii assets (big-endian story BIN, glyph atlas, GX-swizzled textures, PCM WAV)."""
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
GC_EXPORT_JSON = ROOT / "build" / "retro" / "free-demo.json"
DC_EXPORT_JSON = ROOT / "build" / "retro" / "free-demo.json"
EXPORT_JSON = GC_EXPORT_JSON if GC_EXPORT_JSON.is_file() else DC_EXPORT_JSON
DISC_DATA = ROOT / "build" / "wii" / "apps" / "mn-adv" / "DATA"
PREVIEW_DIR = ROOT / "build" / "wii" / "preview"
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
    "Wii Demo (Ch.1-2)",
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
    "SD カード にセーブ",
    "SD カード からロード",
    "言語切替：日本語 / 简体中文",
    "タイトルへ戻る",
    "继续游戏（返回剧情）",
    "存档到SD 卡",
    "从SD 卡 读取存档",
    "切换语言：日本語 / 简体中文",
    "返回标题界面",
    "A/2:決定  B/1:非表示  -/X:セーブ  +/Y:言語  HOME:メニュー",
    "A/2:确定  B/1:隐藏框  -/X:存档  +/Y:语言  HOME:菜单",
    "SD カード にセーブしました",
    "SD カード からロードしました",
    "SD カード にセーブがありません",
    "SD カード の保存に失敗しました",
    "已保存至SD 卡",
    "已从SD 卡 读取存档",
    "SD 卡 中未找到存档",
    "SD 卡 保存失败",
    "Steam 製品版のご案内",
    "無料体験版（第1・2章）は",
    "ここまでです。",
    "第3章以降の物語・高画質CG・",
    "全6言語・実績は Steam 製品版",
    "でお楽しみいただけます。",
    "右の QR コードをスマホで",
    "読み取りストアページへ。",
    "A / B / HOME：戻る   +/Y：言語切替",
    "Steam 完整版购买指引",
    "免费体验版（第1–2章）至此结束。",
    "第3章起的完整剧情、高清CG、",
    "6国语言与 Steam 成就",
    "可在 Steam 完整版体验。",
    "请使用手机扫描右侧二维码",
    "前往 Steam 商店主页。",
    "A / B / HOME：返回   +/Y：切换语言",
    "https://mc2.wawe.jp/",
    "▼",
]

ACTOR_FLAG_FLIP = 0x01
ACTOR_FLAG_DIMMED = 0x02
ACTOR_FLAG_FRONT = 0x04
THREE_ACTOR_SLOTS = (128, 320, 512)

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


def rgb_to_gx_rgb565(img: Image.Image) -> bytes:
    """Convert RGB PIL Image (W%4==0, H%4==0) into big-endian GX_TF_RGB565 4x4 tiled bytes."""
    w, h = img.size
    assert w % 4 == 0 and h % 4 == 0
    arr = np.asarray(img.convert("RGB"), dtype=np.uint16)
    r = (arr[:, :, 0] >> 3) & 0x1F
    g = (arr[:, :, 1] >> 2) & 0x3F
    b = (arr[:, :, 2] >> 3) & 0x1F
    px = ((r << 11) | (g << 5) | b).astype(">u2")
    tiles = px.reshape(h // 4, 4, w // 4, 4).transpose(0, 2, 1, 3)
    return tiles.tobytes()


def bleed_transparent_rgb(arr: np.ndarray) -> np.ndarray:
    """Propagate RGB from opaque neighbors into alpha==0 pixels to prevent dark fringes on bilinear filter."""
    out = arr.copy()
    alpha = out[:, :, 3]
    empty = alpha == 0
    if not np.any(empty):
        return out
    rgb = out[:, :, :3].astype(np.uint16)
    acc = np.zeros_like(rgb)
    cnt = np.zeros(alpha.shape, dtype=np.uint16)
    for dy, dx in ((-1, 0), (1, 0), (0, -1), (0, 1)):
        sy = slice(max(0, dy), rgb.shape[0] + min(0, dy))
        sx = slice(max(0, dx), rgb.shape[1] + min(0, dx))
        ty = slice(max(0, -dy), rgb.shape[0] + min(0, -dy))
        tx = slice(max(0, -dx), rgb.shape[1] + min(0, -dx))
        mask = alpha[sy, sx] > 0
        acc[ty, tx][mask] += rgb[sy, sx][mask]
        cnt[ty, tx][mask] += 1
    fill_mask = empty & (cnt > 0)
    out[fill_mask, :3] = (acc[fill_mask] // cnt[fill_mask, None]).astype(np.uint8)
    return out


def rgba_to_gx_rgba8(img: Image.Image, bleed: bool = False) -> bytes:
    """Convert RGBA PIL Image (W%4==0, H%4==0) into big-endian GX_TF_RGBA8 4x4x2 tiled bytes."""
    w, h = img.size
    assert w % 4 == 0 and h % 4 == 0
    arr = np.asarray(img.convert("RGBA"), dtype=np.uint8)
    if bleed:
        arr = bleed_transparent_rgb(arr)
    tiles = arr.reshape(h // 4, 4, w // 4, 4, 4).transpose(0, 2, 1, 3, 4)
    ar = tiles[:, :, :, :, [3, 0]].reshape(h // 4, w // 4, 32)
    gb = tiles[:, :, :, :, [1, 2]].reshape(h // 4, w // 4, 32)
    return np.concatenate([ar, gb], axis=2).tobytes()


def cover_crop_640x480(img: Image.Image) -> Image.Image:
    w, h = img.size
    src_ratio = w / h
    dst_ratio = 640.0 / 480.0
    if src_ratio > dst_ratio:
        sh = 480
        sw = max(640, round(480 * src_ratio))
    else:
        sw = 640
        sh = max(480, round(640 / src_ratio))
    resized = img.convert("RGB").resize((sw, sh), Image.Resampling.LANCZOS)
    left = (sw - 640) // 2
    top = (sh - 480) // 2
    return resized.crop((left, top, left + 640, top + 480))


def write_bg_raw(src_img: Image.Image, out_path: Path) -> None:
    cropped = cover_crop_640x480(src_img)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(rgb_to_gx_rgb565(cropped))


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


def build_steam_qr_assets(raw_out: Path, png_out: Path) -> None:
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
    quiet = 4
    total_modules = m_size + quiet * 2
    box = 200
    scale = max(1, (box - 8) // total_modules)
    qr_px = m_size * scale

    canvas = Image.new("RGBA", (box, box), (255, 255, 255, 255))
    draw = ImageDraw.Draw(canvas)
    blue = (40, 76, 125, 255)
    draw.rectangle((0, 0, box - 1, box - 1), outline=blue, width=2)
    off = (box - qr_px) // 2
    for r, row in enumerate(matrix):
        for c, bit in enumerate(row):
            if bit:
                x0 = off + c * scale
                y0 = off + r * scale
                draw.rectangle((x0, y0, x0 + scale - 1, y0 + scale - 1), fill=(0, 0, 0, 255))

    raw_out.parent.mkdir(parents=True, exist_ok=True)
    raw_out.write_bytes(rgba_to_gx_rgba8(canvas, bleed=False))
    png_out.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(png_out, "PNG")
    print(f"STEAMQR.RAW: {box}x{box} GX_TF_RGBA8, matrix={m_size}x{m_size}, module_px={scale}, quiet_px={off}px -> {raw_out}")


def write_char_raw(src_path: Path, out_path: Path) -> bool:
    with Image.open(src_path) as raw:
        sp = raw.convert("RGBA")
        orig_w, orig_h = sp.size
        bbox = sp.getbbox()
        is_prop = orig_w > orig_h * 1.2
        if is_prop:
            if bbox:
                sp = sp.crop(bbox)
            scale = min(320.0 / sp.width, 210.0 / sp.height)
            nw = max(1, round(sp.width * scale))
            nh = max(1, round(sp.height * scale))
            sp = sp.resize((nw, nh), Image.Resampling.LANCZOS)
            x = (512 - nw) // 2
            y = 64 + (220 - nh) // 2
        else:
            if bbox:
                sp = sp.crop((bbox[0], 0, bbox[2], orig_h))
            scale = min(410.0 / sp.height, 315.0 / sp.width)
            nw = max(1, round(sp.width * scale))
            nh = max(1, round(sp.height * scale))
            sp = sp.resize((nw, nh), Image.Resampling.LANCZOS)
            x = (512 - nw) // 2
            y = 480 - nh
    canvas = Image.new("RGBA", (512, 480), (0, 0, 0, 0))
    canvas.alpha_composite(sp, (x, y))
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(rgba_to_gx_rgba8(canvas, bleed=True))
    return is_prop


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
        "22050",
        "-acodec",
        "pcm_s16le",
        "-fflags",
        "+bitexact",
        str(dst),
    ]
    subprocess.run(cmd, check=True)


def build_font_bin(codepoints: set[int], out_path: Path) -> None:
    font_main = ImageFont.truetype(str(FONT_MAIN), 20, layout_engine=ImageFont.Layout.BASIC)
    font_fb = ImageFont.truetype(str(FONT_FALLBACK), 20, layout_engine=ImageFont.Layout.BASIC)
    sorted_cps = sorted(codepoints)
    ascent, _descent = font_main.getmetrics()
    baseline = min(19, max(16, ascent))

    records = bytearray()
    for cp in sorted_cps:
        if cp < 0x20:
            records += struct.pack(">IBbbB", cp, 0, 0, 0, 0)
            records += b"\x00" * 288
            continue
        ch = chr(cp)
        fnt = font_main
        try:
            mask = fnt.getmask(ch, mode="L")
            if ch not in (" ", "\u3000", "\t") and mask.size == (0, 0):
                fnt = font_fb
        except Exception:
            fnt = font_fb

        img = Image.new("L", (24, 24), 0)
        draw = ImageDraw.Draw(img)
        if not ch.isspace():
            try:
                draw.text((1, baseline), ch, font=fnt, fill=255, anchor="ls")
            except Exception:
                pass
        try:
            adv = max(4, min(24, int(round(fnt.getlength(ch)))))
        except Exception:
            adv = 12 if cp < 128 else 20
        if cp == 0x3000:
            adv = 20
        elif cp == 0x20:
            adv = 7

        arr = np.asarray(img, dtype=np.uint8)
        q = (arr >> 4) & 0x0F
        packed = ((q[:, 0::2] << 4) | q[:, 1::2]).astype(np.uint8).tobytes()
        assert len(packed) == 288
        records += struct.pack(">IBbbB", cp, adv, -1, 0, 0)
        records += packed

    header = struct.pack(">4s3I", b"MC2F", 1, len(sorted_cps), 24)
    out_path.write_bytes(header + records)
    print(f"FONT.BIN: {len(sorted_cps)} glyphs ({(len(header) + len(records)) / 1024:.1f} KiB)")


def main() -> None:
    data = json.loads(EXPORT_JSON.read_text("utf-8"))
    DISC_DATA.mkdir(parents=True, exist_ok=True)
    (DISC_DATA / "BG").mkdir(exist_ok=True)
    (DISC_DATA / "CH").mkdir(exist_ok=True)
    (DISC_DATA / "BGM").mkdir(exist_ok=True)
    (DISC_DATA / "SFX").mkdir(exist_ok=True)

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

    # 1. Title screen graphics + audio + SFX
    with Image.open(TITLE_BG_SRC) as im:
        write_bg_raw(im, DISC_DATA / "TITLEBG.RAW")
    with Image.open(TITLE_LOGO_SRC) as raw_logo:
        logo = raw_logo.convert("RGBA")
        bbox = logo.getbbox()
        if bbox:
            logo = logo.crop(bbox)
        scale = min(400.0 / logo.width, 230.0 / logo.height)
        nw = max(1, round(logo.width * scale))
        nh = max(1, round(logo.height * scale))
        logo = logo.resize((nw, nh), Image.Resampling.LANCZOS)
        logo_canvas = Image.new("RGBA", (512, 256), (0, 0, 0, 0))
        logo_canvas.alpha_composite(logo, ((512 - nw) // 2, (256 - nh) // 2))
        (DISC_DATA / "TITLELG.RAW").write_bytes(rgba_to_gx_rgba8(logo_canvas, bleed=True))

    convert_wav(TITLE_BGM_SRC, DISC_DATA / "BGM" / "TITLE.WAV")
    convert_wav(SFX_CLICK_SRC, DISC_DATA / "SFX" / "CLICK.WAV")
    convert_wav(SFX_CONFIRM_SRC, DISC_DATA / "SFX" / "CONFIRM.WAV")

    build_steam_qr_assets(DISC_DATA / "STEAMQR.RAW", PREVIEW_DIR / "steam-qr-source.png")

    # 2. Story BGs, Characters, BGMs
    for idx, bg in enumerate(bg_paths):
        out = DISC_DATA / "BG" / f"BG{idx:03d}.RAW"
        if bg == "chapter-title:1":
            write_bg_raw(render_chapter_title(1), out)
        elif bg == "chapter-title:2":
            write_bg_raw(render_chapter_title(2), out)
        else:
            with Image.open(PROJECT_ROOT / bg) as im:
                write_bg_raw(im, out)

    char_is_prop: dict[str, bool] = {}
    for idx, cp in enumerate(char_paths):
        char_is_prop[cp] = write_char_raw(PROJECT_ROOT / cp, DISC_DATA / "CH" / f"CH{idx:03d}.RAW")

    for idx, bgm in enumerate(bgm_paths):
        convert_wav(PROJECT_ROOT / bgm, DISC_DATA / "BGM" / f"B{idx:02d}.WAV")

    # 3. Big-endian Story binary tables + collect unique codepoints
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
            rec += struct.pack(">hhBBBB", bg_id, bgm_id, len(actors), len(choices), flags, 0)
            for i in range(3):
                if i < len(actors):
                    a = actors[i]
                    path = a.get("path")
                    cid = char_map.get(path, -1) if path else -1
                    is_prop = char_is_prop.get(path, False) if path else False
                    if three_standing and i in three_slot_cx:
                        cx = three_slot_cx[i]
                        by = 440
                        scale_pct = 85
                    else:
                        cx = max(64, min(576, round(a["pos_x"] * 6.4)))
                        by = max(120, min(480, 480 - round(a["pos_y"] * 4.8)))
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
                    rec += struct.pack(">hhhBB", -1, 0, 480, 0, 100)

            padded_edges = [edges[i] if i < len(edges) else 0xFFFF for i in range(4)]
            rec += struct.pack(">4H", *padded_edges)

            spk_off, spk_len = intern_str(n.get("speaker"))
            txt_off, txt_len = intern_str(n.get("text"))
            ch_offs, ch_lens = [], []
            for i in range(4):
                o, l = intern_str(choices[i] if i < len(choices) else None)
                ch_offs.append(o)
                ch_lens.append(l)

            rec += struct.pack(">4I", spk_off, spk_len, txt_off, txt_len)
            rec += struct.pack(">4I", *ch_offs)
            rec += struct.pack(">4I", *ch_lens)
            assert len(rec) == 88, f"Expected 88 bytes/node, got {len(rec)}"
            node_bytes += rec

        hdr = struct.pack(
            ">4s6I",
            b"MC2G",
            1,
            len(nodes),
            len(bg_paths),
            len(char_paths),
            len(bgm_paths),
            len(pool),
        )
        pool_bytes = struct.pack(f">{len(pool)}I", *pool) if pool else b""
        (DISC_DATA / out_name).write_bytes(hdr + node_bytes + pool_bytes)
        print(f"{out_name}: {len(nodes)} nodes, {len(pool)} codepoints")

    # 4. Glyph atlas font
    build_font_bin(codepoints, DISC_DATA / "FONT.BIN")

    total = sum(p.stat().st_size for p in DISC_DATA.rglob("*") if p.is_file())
    print(f"Total GC disc payload: {total / 1024 / 1024:.2f} MiB in {DISC_DATA}")


if __name__ == "__main__":
    main()

# Copy Homebrew Channel metadata & icon
import shutil as _shutil
if __name__ == "__main__":
    _app_dir = DISC_DATA.parent
    _app_dir.mkdir(parents=True, exist_ok=True)
    for _meta in ("meta.xml", "icon.png"):
        _src = ROOT / "ports" / "wii" / _meta
        if _src.is_file():
            _shutil.copy2(_src, _app_dir / _meta)
