#!/usr/bin/env python3
"""Pack Nintendo 64 assets (big-endian story & 14x14 4bpp font, 320x240 PNGs, 22050Hz WAVs)."""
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
ASSETS_DIR = ROOT / "build" / "n64" / "assets"
DFS_DIR = ROOT / "build" / "n64" / "dfs"
PREVIEW_DIR = ROOT / "build" / "n64" / "preview"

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
    "N64 Free Edition (Ch.1-2)",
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
    "言語切替：日本語 / 简体中文",
    "タイトルへ戻る",
    "继续游戏（返回剧情）",
    "存档到 SRAM",
    "从 SRAM 读取存档",
    "切换语言：日本語 / 简体中文",
    "返回标题界面",
    "A:決定 B:非表示 Z:セーブ R:言語 START:設定",
    "A:确定 B:隐藏 Z:存档 R:语言 START:菜单",
    "A:決定  B:戻る  R:言語  START:設定",
    "A:确定  B:返回  R:语言  START:菜单",
    "SRAM にセーブしました",
    "SRAM からロードしました",
    "SRAM セーブが見つかりません",
    "已保存至 SRAM",
    "已从 SRAM 读取存档",
    "未在 SRAM 找到存档",
    "Steam 製品版のご案内",
    "無料体験版（第1・2章）は",
    "ここまでです。",
    "第3章以降の物語・高画質CG・",
    "全6言語・実績は Steam 製品版",
    "でお楽しみいただけます。",
    "右の QR コードをスマホで",
    "読み取りストアページへ。",
    "A/B/START:戻る  R:言語切替",
    "Steam 完整版购买指引",
    "免费体验版（第1–2章）至此结束。",
    "第3章起的完整剧情、高清CG、",
    "6国语言与 Steam 成就",
    "可在 Steam 完整版体验。",
    "请使用手机扫描右侧二维码",
    "前往 Steam 商店主页。",
    "A/B/START:返回  R:切换语言",
    "https://mc2.wawe.jp/",
    "Steam URL:",
    "1/1",
    "0123456789/[]",
    "▼",
]

ACTOR_FLAG_FLIP = 0x01
ACTOR_FLAG_DIMMED = 0x02
ACTOR_FLAG_FRONT = 0x04
ACTOR_FLAG_PROP = 0x08

THREE_ACTOR_SLOTS = (62, 160, 258)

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


def align4(x: int) -> int:
    return (x + 3) & ~3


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


def render_chapter_title(chapter_num: int) -> Image.Image:
    canvas = Image.new("RGB", (320, 240), (14, 14, 16))
    if CHAPTER_INK_SRC.is_file():
        with Image.open(CHAPTER_INK_SRC) as raw:
            ink = raw.convert("RGBA")
            scale = 170.0 / ink.height
            iw = max(1, round(ink.width * scale))
            ih = max(1, round(ink.height * scale))
            ink = ink.resize((iw, ih), Image.Resampling.LANCZOS)
            rgba = canvas.convert("RGBA")
            rgba.alpha_composite(ink, ((320 - iw) // 2, (240 - ih) // 2))
            canvas = rgba.convert("RGB")
    draw = ImageDraw.Draw(canvas)
    title = "第一話・東風に乗せて" if chapter_num == 1 else "第二話・学堂のひとこま"
    try:
        font = ImageFont.truetype(str(FONT_MAIN), 16, layout_engine=ImageFont.Layout.BASIC)
        bbox = draw.textbbox((0, 0), title, font=font)
        tw = bbox[2] - bbox[0]
        draw.text(((320 - tw) // 2, 110), title, font=font, fill=(238, 232, 220))
    except Exception:
        pass
    return canvas


def build_steam_qr_png(png_out: Path, preview_out: Path) -> None:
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
    scale = 4
    qr_px = m_size * scale  # 25 * 4 = 100
    card = 124  # 12px white padding around 100x100 QR + 2px cobalt border

    canvas = Image.new("RGBA", (card, card), (255, 255, 255, 255))
    draw = ImageDraw.Draw(canvas)
    blue = (40, 76, 125, 255)
    draw.rectangle((0, 0, card - 1, card - 1), outline=blue, width=2)
    off = (card - qr_px) // 2
    for r, row in enumerate(matrix):
        for c, bit in enumerate(row):
            if bit:
                x0 = off + c * scale
                y0 = off + r * scale
                draw.rectangle((x0, y0, x0 + scale - 1, y0 + scale - 1), fill=(0, 0, 0, 255))

    png_out.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(png_out, "PNG")
    preview_out.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(preview_out, "PNG")
    print(f"steamqr.png: card={card}x{card}, matrix={m_size}x{m_size}, module={scale}px, qr={qr_px}x{qr_px}")


def write_char_png(src_path: Path, out_path: Path) -> bool:
    with Image.open(src_path) as raw:
        sp = raw.convert("RGBA")
        orig_w, orig_h = sp.size
        bbox = sp.getbbox()
        is_prop = orig_w > orig_h * 1.2
        if is_prop:
            if bbox:
                sp = sp.crop(bbox)
            scale = min(160.0 / sp.width, 104.0 / sp.height)
            nw = max(1, round(sp.width * scale))
            nh = max(1, round(sp.height * scale))
            sp = sp.resize((nw, nh), Image.Resampling.LANCZOS)
        else:
            # Crop horizontal margins only so vertical child-vs-adult stature padding remains intact.
            if bbox:
                sp = sp.crop((bbox[0], 0, bbox[2], orig_h))
            scale = min(205.0 / sp.height, 148.0 / sp.width)
            nw = max(1, round(sp.width * scale))
            nh = max(1, round(sp.height * scale))
            sp = sp.resize((nw, nh), Image.Resampling.LANCZOS)

        pw = align4(nw)
        canvas = Image.new("RGBA", (pw, nh), (0, 0, 0, 0))
        canvas.alpha_composite(sp, ((pw - nw) // 2, 0))
        out_path.parent.mkdir(parents=True, exist_ok=True)
        canvas.save(out_path, "PNG")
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


def build_font_bin(sorted_cps: list[int], out_path: Path) -> None:
    """Build big-endian 14x14 4bpp anti-aliased glyph atlas FONT.BIN."""
    font_main = ImageFont.truetype(str(FONT_MAIN), 12, layout_engine=ImageFont.Layout.BASIC)
    font_fb = ImageFont.truetype(str(FONT_FALLBACK), 12, layout_engine=ImageFont.Layout.BASIC)
    baseline = 11

    records = bytearray()
    for cp in sorted_cps:
        if cp < 0x20:
            records += struct.pack(">IBbbB", cp, 0, 0, 0, 0)
            records += b"\x00" * 98
            continue
        ch = chr(cp)
        fnt = font_main
        try:
            mask = fnt.getmask(ch, mode="L")
            if ch not in (" ", "\u3000", "\t") and mask.size == (0, 0):
                fnt = font_fb
        except Exception:
            fnt = font_fb

        img = Image.new("L", (14, 14), 0)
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
        assert len(packed) == 98
        records += struct.pack(">IBbbB", cp, adv, -1, 0, 0)
        records += packed

    header = struct.pack(">4s3I", b"MC2F", 1, len(sorted_cps), 13)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(header + records)
    print(f"font.bin: {len(sorted_cps)} glyphs ({(len(header) + len(records)) / 1024:.1f} KiB)")


def main() -> None:
    data = json.loads(EXPORT_JSON.read_text("utf-8"))
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)
    DFS_DIR.mkdir(parents=True, exist_ok=True)
    (ASSETS_DIR / "bg").mkdir(exist_ok=True)
    (ASSETS_DIR / "ch").mkdir(exist_ok=True)
    (ASSETS_DIR / "wav").mkdir(exist_ok=True)
    (ASSETS_DIR / "sfx").mkdir(exist_ok=True)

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

    # 1. Title assets + Steam QR + Audio WAVs
    with Image.open(TITLE_BG_SRC) as im:
        cover_crop_320x240(im).save(ASSETS_DIR / "titlebg.png", "PNG")

    with Image.open(TITLE_LOGO_SRC) as raw_logo:
        logo = raw_logo.convert("RGBA")
        bbox = logo.getbbox()
        if bbox:
            logo = logo.crop(bbox)
        scale = min(196.0 / logo.width, 92.0 / logo.height)
        nw = max(1, round(logo.width * scale))
        nh = max(1, round(logo.height * scale))
        logo = logo.resize((nw, nh), Image.Resampling.LANCZOS)
        pw = align4(nw)
        logo_canvas = Image.new("RGBA", (pw, nh), (0, 0, 0, 0))
        logo_canvas.alpha_composite(logo, ((pw - nw) // 2, 0))
        logo_canvas.save(ASSETS_DIR / "titlelg.png", "PNG")

    build_steam_qr_png(ASSETS_DIR / "steamqr.png", PREVIEW_DIR / "steam-qr-source.png")

    convert_wav(TITLE_BGM_SRC, ASSETS_DIR / "wav" / "title.wav")
    for idx, bgm in enumerate(bgm_paths):
        convert_wav(PROJECT_ROOT / bgm, ASSETS_DIR / "wav" / f"b{idx:02d}.wav")
    convert_wav(SFX_CLICK_SRC, ASSETS_DIR / "sfx" / "click.wav")
    convert_wav(SFX_CONFIRM_SRC, ASSETS_DIR / "sfx" / "confirm.wav")

    # 2. Story BGs & Character PNGs
    for idx, bg in enumerate(bg_paths):
        out = ASSETS_DIR / "bg" / f"bg{idx:03d}.png"
        if bg == "chapter-title:1":
            render_chapter_title(1).save(out, "PNG")
        elif bg == "chapter-title:2":
            render_chapter_title(2).save(out, "PNG")
        else:
            with Image.open(PROJECT_ROOT / bg) as im:
                cover_crop_320x240(im).save(out, "PNG")

    char_is_prop: dict[str, bool] = {}
    for idx, cp in enumerate(char_paths):
        char_is_prop[cp] = write_char_png(PROJECT_ROOT / cp, ASSETS_DIR / "ch" / f"ch{idx:03d}.png")

    # 3. Collect all unique codepoints for shared glyph index table
    codepoints: set[int] = set(range(0x20, 0x7F)) | {ord("\n")}
    for s in EXTRA_UI_STRINGS:
        for ch in s:
            codepoints.add(ord(ch))
    for loc_obj in data["locales"].values():
        for n in loc_obj["nodes"]:
            for s in [n.get("speaker"), n.get("text")] + n.get("choices", []):
                if s:
                    for ch in s:
                        codepoints.add(ord(ch))

    sorted_cps = sorted(codepoints)
    cp_to_idx = {cp: i for i, cp in enumerate(sorted_cps)}

    # 4. Write big-endian STORY_JA.BIN and STORY_ZH.BIN using uint16_t glyph indices
    for tag, out_name in [("ja", "story_ja.bin"), ("zh-Hans", "story_zh.bin")]:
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
                    if is_prop:
                        cx = 160
                        by = 142
                        scale_pct = 100
                    elif three_standing and i in three_slot_cx:
                        cx = three_slot_cx[i]
                        by = 206
                        scale_pct = 84
                    else:
                        cx = max(36, min(284, round(a["pos_x"] * 3.2)))
                        by = max(120, min(228, 228 - round(a["pos_y"] * 2.3)))
                        scale_pct = 100

                    aflags = ACTOR_FLAG_FLIP if a.get("flip") else 0
                    if is_prop:
                        aflags |= ACTOR_FLAG_FRONT | ACTOR_FLAG_PROP
                    elif has_focus_speaker:
                        if a.get("id") == spk_aid:
                            aflags |= ACTOR_FLAG_FRONT
                        else:
                            aflags |= ACTOR_FLAG_DIMMED
                    rec += struct.pack(">hhhBB", cid, cx, by, aflags, scale_pct)
                else:
                    rec += struct.pack(">hhhBB", -1, 0, 240, 0, 100)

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
            b"MC2N",
            1,
            len(nodes),
            len(bg_paths),
            len(char_paths),
            len(bgm_paths),
            len(pool),
        )
        pool_bytes = struct.pack(f">{len(pool)}H", *pool) if pool else b""
        (DFS_DIR / out_name).write_bytes(hdr + node_bytes + pool_bytes)
        print(f"{out_name}: {len(nodes)} nodes, {len(pool)} glyph indices ({(len(hdr)+len(node_bytes)+len(pool_bytes))/1024:.1f} KiB)")

    # 5. Write font.bin
    build_font_bin(sorted_cps, DFS_DIR / "font.bin")
    print(f"Assets staged in {ASSETS_DIR} and {DFS_DIR}")


if __name__ == "__main__":
    main()
