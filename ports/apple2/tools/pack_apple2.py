#!/usr/bin/env python3
"""Pack Apple IIe (cc65 ProDOS + HGR QR) demo assets into build/apple2/."""
from __future__ import annotations

import json
import os
import struct
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
EXPORT_JSON = ROOT / "build" / "retro" / "free-demo.json"
OUT_DIR = ROOT / "build" / "apple2"
OUT_DATA = OUT_DIR / "DATA"
PROJECT_URL = os.environ.get("MN_ADV_PROJECT_URL", "https://mc2.wawe.jp/")

SPEAKER_STRIDE = 24
SCENE_STRIDE = 24
CHAR_REPLACE = {
    "\u2018": "'", "\u2019": "'", "\u201c": '"', "\u201d": '"',
    "\u2013": "-", "\u2014": "--", "\u2026": "...", "\u00a0": " ",
    "\u3000": " ", "\uff01": "!", "\uff1f": "?", "\uff0c": ",",
    "\u3002": ".", "\u00e9": "e", "\u00e8": "e", "\u00fc": "u",
    "\u00f6": "o", "\u00e4": "a", "\u00b7": "-", "\u2022": "-",
}


def to_ascii(s: str) -> str:
    out = []
    for ch in s:
        if ch == "\r":
            continue
        if ch == "\n":
            out.append("\n")
        elif ch in CHAR_REPLACE:
            out.append(CHAR_REPLACE[ch])
        elif 0x20 <= ord(ch) <= 0x7E:
            out.append(ch)
    return "".join(out)


def scene_label(bg: str) -> str:
    if not bg:
        return "Steppe"
    if bg.startswith("chapter-title:"):
        return f"Chapter {bg.split(':', 1)[1]}"
    stem = Path(bg).stem.replace("_", " ").replace("-", " ")
    return stem[: SCENE_STRIDE - 1].title()


def dte_compress_all(strings: list[str]) -> tuple[bytes, list[bytes]]:
    seqs = [bytearray(s.encode("ascii")) for s in strings]
    table = bytearray(128 * 2)
    for code in range(0x80, 0x100):
        counts: Counter[tuple[int, int]] = Counter()
        for b in seqs:
            for i in range(len(b) - 1):
                counts[(b[i], b[i + 1])] += 1
        if not counts:
            break
        pair, freq = counts.most_common(1)[0]
        if freq < 4:
            break
        p0, p1 = pair
        table[(code - 0x80) * 2] = p0
        table[(code - 0x80) * 2 + 1] = p1
        for idx, b in enumerate(seqs):
            if len(b) < 2:
                continue
            nb = bytearray()
            i = 0
            while i < len(b):
                if i + 1 < len(b) and b[i] == p0 and b[i + 1] == p1:
                    nb.append(code)
                    i += 2
                else:
                    nb.append(b[i])
                    i += 1
            seqs[idx] = nb
    return bytes(table), [bytes(b) for b in seqs]


def main() -> None:
    OUT_DATA.mkdir(parents=True, exist_ok=True)
    data = json.loads(EXPORT_JSON.read_text(encoding="utf-8"))
    nodes_src = data["locales"]["en"]["nodes"]

    bgs, bg_map = [], {}
    bgms, bgm_map = [], {}
    speakers, sp_map = [], {}
    raw_strs, str_map = [], {}
    choice_entries = []

    def add_str(s: str) -> int:
        s = to_ascii(s)
        if s in str_map:
            return str_map[s]
        idx = len(raw_strs)
        raw_strs.append(s)
        str_map[s] = idx
        return idx

    node_recs = bytearray()
    for node in nodes_src:
        bg = node.get("background") or ""
        if bg not in bg_map:
            bg_map[bg] = len(bgs)
            bgs.append(bg)
        bgm = node.get("bgm") or ""
        if bgm and bgm not in bgm_map:
            bgm_map[bgm] = len(bgms)
            bgms.append(bgm)
        sp = to_ascii(node.get("speaker") or "")[: SPEAKER_STRIDE - 1]
        if sp:
            if sp not in sp_map:
                sp_map[sp] = len(speakers)
                speakers.append(sp)
            sp_id = sp_map[sp]
        else:
            sp_id = 0xFF
        tx_id = add_str(node.get("text") or "")
        choices = node.get("choices", [])[:4]
        choice_base = len(choice_entries) if choices else 0
        for ch in choices:
            choice_entries.append(add_str(ch))
        edges = (node.get("edges", []) + [0] * 4)[:4]
        flags = 1 if node.get("terminal") else 0
        node_recs += struct.pack(
            "<BBBBBBH4H",
            bg_map[bg], bgm_map.get(bgm, 0xFF), sp_id, len(choices), flags, choice_base & 0xFF,
            tx_id, *[int(e) & 0xFFFF for e in edges],
        )

    dte_table, comp_strs = dte_compress_all(raw_strs)
    sp_blob = b"".join(s.encode("ascii")[: SPEAKER_STRIDE - 1].ljust(SPEAKER_STRIDE, b"\x00") for s in speakers)
    sc_blob = b"".join(scene_label(b).encode("ascii")[: SCENE_STRIDE - 1].ljust(SCENE_STRIDE, b"\x00") for b in bgs)
    ch_blob = struct.pack(f"<{len(choice_entries)}H", *choice_entries) if choice_entries else b""

    pool = bytearray()
    str_tab = bytearray()
    for b in comp_strs:
        str_tab += struct.pack("<IH", len(pool), len(b))
        pool.extend(b)

    dte_off = 36
    sp_off = dte_off + len(dte_table)
    sc_off = sp_off + len(sp_blob)
    ch_off = sc_off + len(sc_blob)
    nodes_off = ch_off + len(ch_blob)
    strtab_off = nodes_off + len(node_recs)

    hdr = struct.pack(
        "<4sHHBBH6I",
        b"MNAV", len(nodes_src), len(raw_strs), len(speakers), len(bgs), len(choice_entries),
        dte_off, sp_off, sc_off, ch_off, nodes_off, strtab_off,
    )
    story_bytes = hdr + dte_table + sp_blob + sc_blob + ch_blob + bytes(node_recs) + bytes(str_tab) + bytes(pool)
    (OUT_DATA / "STORY.BIN").write_bytes(story_bytes)

    import qrcode
    qr = qrcode.QRCode(version=None, error_correction=qrcode.constants.ERROR_CORRECT_L, box_size=1, border=0)
    qr.add_data(PROJECT_URL)
    qr.make(fit=True)
    m = qr.get_matrix()
    qr_sz = len(m)
    qr_bits = bytearray((qr_sz * qr_sz + 7) // 8)
    for r, row in enumerate(m):
        for c, bit in enumerate(row):
            if bit:
                bi = r * qr_sz + c
                qr_bits[bi >> 3] |= 1 << (7 - (bi & 7))
    qr_c = ", ".join(f"0x{b:02X}" for b in qr_bits)

    qr_h = f"""#ifndef MNADV_APPLE2_QR_H
#define MNADV_APPLE2_QR_H

#define A2_QR_SIZE  {qr_sz}u
#define A2_QR_BYTES {len(qr_bits)}u

#ifdef MNADV_A2_QR_IMPL
static const unsigned char g_a2_qr_bits[A2_QR_BYTES] = {{
    {qr_c}
}};
#endif

#endif
"""
    (OUT_DIR / "apple2_qr.h").write_text(qr_h, encoding="utf-8")
    print(f"Apple IIe packed: {len(nodes_src)} nodes, {len(raw_strs)} uniq strs, STORY.BIN={len(story_bytes)/1024:.1f} KiB, QR={qr_sz}x{qr_sz} -> {OUT_DIR}")


if __name__ == "__main__":
    main()
