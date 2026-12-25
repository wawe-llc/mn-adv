#!/usr/bin/env python3
"""Pack NEC PC Engine / TurboGrafx-16 (cc65 256 KB HuCard) demo assets into build/pce/."""
from __future__ import annotations

import json
import os
import struct
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
EXPORT_JSON = ROOT / "build" / "retro" / "free-demo.json"
OUT_DIR = ROOT / "build" / "pce"
PROJECT_URL = os.environ.get("MN_ADV_PROJECT_URL", "https://mc2.wawe.jp/")

BANK_SIZE = 8192
NODE_BANK_BASE = 4
NODES_PER_BANK = 512  # 512 * 16 = 8192 bytes exact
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
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    data = json.loads(EXPORT_JSON.read_text(encoding="utf-8"))
    nodes_src = data["locales"]["en"]["nodes"]

    bgs: list[str] = []
    bg_map: dict[str, int] = {}
    bgms: list[str] = []
    bgm_map: dict[str, int] = {}
    speakers: list[str] = []
    sp_map: dict[str, int] = {}
    raw_strs: list[str] = []
    str_map: dict[str, int] = {}
    choice_entries: list[int] = []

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
        bg_id = bg_map[bg]

        bgm = node.get("bgm") or ""
        if bgm and bgm not in bgm_map:
            bgm_map[bgm] = len(bgms)
            bgms.append(bgm)
        bgm_id = bgm_map.get(bgm, 0xFF)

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
            bg_id, bgm_id, sp_id, len(choices), flags, choice_base & 0xFF,
            tx_id, *[int(e) & 0xFFFF for e in edges],
        )

    # Node banks (starting at bank 4)
    node_chunk_size = NODES_PER_BANK * 16
    node_banks = [bytes(node_recs[i : i + node_chunk_size]) for i in range(0, len(node_recs), node_chunk_size)]
    next_bank = NODE_BANK_BASE + len(node_banks)

    # Meta bank: 256 B DTE table + 6 B * len(raw_strs)
    dte_table, comp_strs = dte_compress_all(raw_strs)
    meta_bank = next_bank
    next_bank += 1

    # Text meta bank: speakers + scene labels + choice string ID table
    text_meta_bank = next_bank
    next_bank += 1
    tmeta = bytearray()
    for sp in speakers:
        enc = sp.encode("ascii")[: SPEAKER_STRIDE - 1]
        tmeta += enc + b"\x00" * (SPEAKER_STRIDE - len(enc))
    for bg in bgs:
        enc = scene_label(bg).encode("ascii")[: SCENE_STRIDE - 1]
        tmeta += enc + b"\x00" * (SCENE_STRIDE - len(enc))
    if choice_entries:
        tmeta += struct.pack(f"<{len(choice_entries)}H", *choice_entries)
    assert len(tmeta) <= BANK_SIZE, f"text_meta overflow: {len(tmeta)}"

    # String data banks
    str_bank_base = next_bank
    str_banks: list[bytearray] = [bytearray()]
    str_tab = bytearray()
    for b in comp_strs:
        if len(str_banks[-1]) + len(b) > BANK_SIZE:
            str_banks.append(bytearray())
        bi = len(str_banks) - 1
        off = len(str_banks[-1])
        str_banks[-1].extend(b)
        str_tab += struct.pack("<BBHH", str_bank_base + bi, 0, off, len(b))

    meta_blob = dte_table + str_tab
    assert len(meta_blob) <= BANK_SIZE, f"meta_bank overflow: {len(meta_blob)}"
    last_bank = str_bank_base + len(str_banks) - 1
    assert last_bank <= 31, f"PCE 256KB bank overflow: last_bank={last_bank}"

    asm_lines = ["; Generated by ports/pce/tools/pack_pce.py"]
    for i, nb in enumerate(node_banks):
        bnum = NODE_BANK_BASE + i
        fn = OUT_DIR / f"bank{bnum:02d}.bin"
        fn.write_bytes(nb)
        asm_lines += [f'.segment "BANK{bnum:02d}"', f'.incbin "../../build/pce/bank{bnum:02d}.bin"']

    (OUT_DIR / f"bank{meta_bank:02d}.bin").write_bytes(meta_blob)
    asm_lines += [f'.segment "BANK{meta_bank:02d}"', f'.incbin "../../build/pce/bank{meta_bank:02d}.bin"']

    (OUT_DIR / f"bank{text_meta_bank:02d}.bin").write_bytes(tmeta)
    asm_lines += [f'.segment "BANK{text_meta_bank:02d}"', f'.incbin "../../build/pce/bank{text_meta_bank:02d}.bin"']

    for i, sb in enumerate(str_banks):
        bnum = str_bank_base + i
        fn = OUT_DIR / f"bank{bnum:02d}.bin"
        fn.write_bytes(sb)
        asm_lines += [f'.segment "BANK{bnum:02d}"', f'.incbin "../../build/pce/bank{bnum:02d}.bin"']

    (OUT_DIR / "banks.s").write_text("\n".join(asm_lines) + "\n", encoding="utf-8")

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

    meta_h = f"""#ifndef MNADV_PCE_META_H
#define MNADV_PCE_META_H

#define PCE_NODE_COUNT         {len(nodes_src)}u
#define PCE_NODES_PER_BANK     {NODES_PER_BANK}u
#define PCE_NODE_BANK_BASE     {NODE_BANK_BASE}u
#define PCE_META_BANK          {meta_bank}u
#define PCE_TEXT_META_BANK     {text_meta_bank}u
#define PCE_STR_COUNT          {len(raw_strs)}u
#define PCE_SPEAKER_COUNT      {len(speakers)}u
#define PCE_SPEAKER_STRIDE     {SPEAKER_STRIDE}u
#define PCE_SCENE_COUNT        {len(bgs)}u
#define PCE_SCENE_STRIDE       {SCENE_STRIDE}u
#define PCE_CHOICE_ENTRY_COUNT {len(choice_entries)}u
#define PCE_QR_SIZE            {qr_sz}u
#define PCE_QR_BYTES           {len(qr_bits)}u

#ifdef MNADV_PCE_QR_IMPL
static const unsigned char g_pce_qr_bits[PCE_QR_BYTES] = {{
    {qr_c}
}};
#endif

#endif
"""
    (OUT_DIR / "pce_meta.h").write_text(meta_h, encoding="utf-8")
    raw_len = sum(len(s) for s in raw_strs)
    comp_len = sum(len(s) for s in str_banks)
    print(
        f"PCE packed: {len(nodes_src)} nodes ({len(node_banks)} banks), "
        f"{len(raw_strs)} uniq strs ({raw_len} -> {comp_len} B DTE, {len(str_banks)} banks), "
        f"banks {NODE_BANK_BASE}..{last_bank}/31 -> {OUT_DIR}"
    )


if __name__ == "__main__":
    main()
