#!/usr/bin/env python3
"""Pack Commodore 64 (cc65 Magic Desk Type 19 .crt + .prg) demo assets into build/c64/."""
from __future__ import annotations

import json
import os
import struct
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
EXPORT_JSON = ROOT / "build" / "retro" / "free-demo.json"
OUT_DIR = ROOT / "build" / "c64"
PROJECT_URL = os.environ.get("MN_ADV_PROJECT_URL", "https://mc2.wawe.jp/")

BANK_SIZE = 8192
STORY_BANK_BASE = 4
NODES_PER_BANK = 512  # 512 * 16 = 8192 bytes exact
CRT_TOTAL_BANKS = 32  # 32 * 8 KB = 256 KB Magic Desk cartridge (262,720 B .crt)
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


def parse_prg_sys_addr(prg: bytes) -> int:
    # cc65 C64 PRG starts with load addr 0x0801 followed by BASIC stub: [next_lo, next_hi, line_lo, line_hi, 0x9E, ascii_digits...]
    idx = prg.find(b"\x9e", 2, 24)
    if idx >= 0:
        digits = bytearray()
        for b in prg[idx + 1 : idx + 10]:
            if 0x30 <= b <= 0x39:
                digits.append(b)
            elif digits:
                break
        if digits:
            return int(digits.decode("ascii"))
    return 0x080D


def build_boot_bank0(payload_len: int, entry_addr: int) -> bytes:
    """Build Magic Desk Bank 0 ($8000) cold-boot loader copying Banks 1..3 PRG payload to $0801."""
    num_pages = (payload_len + 255) // 256
    assert num_pages <= 96, f"C64 PRG payload exceeds 3 banks (24 KB): {payload_len} bytes"

    # Tiny 6502 trampoline copied to cassette buffer $033C so bank switching never pulls ROM out from under PC.
    # Uses zero-page $FB/$FC (src ptr = $8000) and $FD/$FE (dst ptr = $0801).
    # Memory map:
    #   $033C: start
    tramp = bytearray()
    def emit(*bs: int) -> None:
        tramp.extend(bs)

    # Register init: bank=1, pages_left=num_pages
    # Wait: use $FA as pages_left, $F9 as current bank, $F8 as bank_pages_left (32 pages = 8 KB)
    emit(0xA9, 0x01, 0x85, 0xF9)             # lda #1 ; sta $f9 (bank)
    emit(0xA9, num_pages, 0x85, 0xFA)        # lda #num_pages ; sta $fa
    emit(0xA9, 0x20, 0x85, 0xF8)             # lda #32 ; sta $f8 (pages per 8KB bank)
    emit(0xA9, 0x00, 0x85, 0xFB)             # lda #$00 ; sta $fb (src lo)
    emit(0xA9, 0x80, 0x85, 0xFC)             # lda #$80 ; sta $fc (src hi)
    emit(0xA9, 0x01, 0x85, 0xFD)             # lda #$01 ; sta $fd (dst lo)
    emit(0xA9, 0x08, 0x85, 0xFE)             # lda #$08 ; sta $fe (dst hi)
    emit(0xA5, 0xF9, 0x8D, 0x00, 0xDE)       # lda $f9 ; sta $de00 (select bank 1)
    # page_loop offset
    page_loop_off = len(tramp)
    emit(0xA0, 0x00)                         # ldy #0
    # byte_loop offset
    byte_loop_off = len(tramp)
    emit(0xB1, 0xFB)                         # lda ($fb),y
    emit(0x91, 0xFD)                         # sta ($fd),y
    emit(0xC8)                               # iny
    br_byte = byte_loop_off - (len(tramp) + 2)
    emit(0xD0, br_byte & 0xFF)               # bne byte_loop
    emit(0xE6, 0xFC)                         # inc $fc
    emit(0xE6, 0xFE)                         # inc $fe
    emit(0xC6, 0xFA)                         # dec $fa
    # beq done (placeholder)
    beq_done_idx = len(tramp)
    emit(0xF0, 0x00)
    emit(0xC6, 0xF8)                         # dec $f8
    # bne page_loop
    br_page = page_loop_off - (len(tramp) + 2)
    emit(0xD0, br_page & 0xFF)
    # next bank
    emit(0xE6, 0xF9)                         # inc $f9
    emit(0xA5, 0xF9, 0x8D, 0x00, 0xDE)       # lda $f9 ; sta $de00
    emit(0xA9, 0x80, 0x85, 0xFC)             # lda #$80 ; sta $fc
    emit(0xA9, 0x20, 0x85, 0xF8)             # lda #32 ; sta $f8
    br_page2 = page_loop_off - (len(tramp) + 2)
    emit(0xD0, br_page2 & 0xFF)              # bne page_loop (always taken since $f8=32)
    # done
    done_off = len(tramp)
    tramp[beq_done_idx + 1] = (done_off - (beq_done_idx + 2)) & 0xFF
    emit(0xA9, 0x04, 0x8D, 0x00, 0xDE)       # lda #4 ; sta $de00 (default story bank 4)
    emit(0x58)                               # cli
    emit(0x4C, entry_addr & 0xFF, (entry_addr >> 8) & 0xFF)  # jmp entry_addr
    assert len(tramp) <= 192

    bank0 = bytearray([0xFF] * BANK_SIZE)
    # Cart header at $8000: cold reset $8009, warm reset $8009, "CBM80"
    bank0[0:9] = bytes([0x09, 0x80, 0x09, 0x80, 0xC3, 0xC2, 0xCD, 0x38, 0x30])

    # Boot routine at $8009
    boot = bytearray()
    boot.extend([0x78, 0xD8, 0xA2, 0xFF, 0x9A])  # sei ; cld ; ldx #$ff ; txs
    boot.extend([0x20, 0x84, 0xFF])              # jsr IOINIT
    boot.extend([0x20, 0x87, 0xFF])              # jsr RAMTAS
    boot.extend([0x20, 0x8A, 0xFF])              # jsr RESTOR
    boot.extend([0x20, 0x81, 0xFF])              # jsr CINT
    # Copy trampoline from $8040 -> $033C
    tramp_src = 0x8040
    boot.extend([0xA2, 0x00])                    # ldx #0
    cp_off = len(boot)
    boot.extend([0xBD, tramp_src & 0xFF, (tramp_src >> 8) & 0xFF])  # lda $8040,x
    boot.extend([0x9D, 0x3C, 0x03])              # sta $033C,x
    boot.extend([0xE8])                          # inx
    boot.extend([0xE0, len(tramp)])              # cpx #len(tramp)
    boot.extend([0xD0, (cp_off - (len(boot) + 2)) & 0xFF])  # bne cp_loop
    boot.extend([0x4C, 0x3C, 0x03])              # jmp $033C
    assert 9 + len(boot) <= 0x40
    bank0[9 : 9 + len(boot)] = boot
    bank0[0x40 : 0x40 + len(tramp)] = tramp
    return bytes(bank0)


def make_crt(prg_path: Path, crt_path: Path) -> None:
    prg = prg_path.read_bytes()
    assert len(prg) > 2 and prg[0] == 0x01 and prg[1] == 0x08, "Expected C64 PRG loaded at $0801"
    payload = prg[2:]
    assert len(payload) <= 3 * BANK_SIZE, f"PRG payload too large for Banks 1..3: {len(payload)} bytes"
    entry_addr = parse_prg_sys_addr(prg)

    banks = [bytearray([0xFF] * BANK_SIZE) for _ in range(CRT_TOTAL_BANKS)]
    banks[0] = bytearray(build_boot_bank0(len(payload), entry_addr))

    for bi in range(3):
        chunk = payload[bi * BANK_SIZE : (bi + 1) * BANK_SIZE]
        banks[1 + bi][: len(chunk)] = chunk

    for bnum in range(STORY_BANK_BASE, CRT_TOTAL_BANKS):
        bf = OUT_DIR / f"bank{bnum:02d}.bin"
        if bf.exists():
            data = bf.read_bytes()
            assert len(data) <= BANK_SIZE, f"{bf} overflows 8 KB bank"
            banks[bnum][: len(data)] = data

    name = b"MONGOLIAN WIND DEMO".ljust(32, b"\x00")
    crt_hdr = struct.pack(">16sIHHBB6s32s", b"C64 CARTRIDGE   ", 0x40, 0x0100, 19, 0, 1, b"\x00" * 6, name)
    assert len(crt_hdr) == 64

    out = bytearray(crt_hdr)
    for bnum, bdata in enumerate(banks):
        out += struct.pack(">4sIHHHH", b"CHIP", 16 + BANK_SIZE, 0, bnum, 0x8000, BANK_SIZE)
        out += bdata
    crt_path.write_bytes(bytes(out))
    print(f"C64 Magic Desk CRT: entry=${entry_addr:04X}, prg={len(prg)} B, crt={len(out)} B -> {crt_path}")


def pack_assets() -> None:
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

    node_chunk_size = NODES_PER_BANK * 16
    node_banks = [bytes(node_recs[i : i + node_chunk_size]) for i in range(0, len(node_recs), node_chunk_size)]
    next_bank = STORY_BANK_BASE + len(node_banks)

    dte_table, comp_strs = dte_compress_all(raw_strs)
    meta_bank = next_bank
    next_bank += 1

    text_meta_bank = next_bank
    next_bank += 1
    tmeta = bytearray()
    for sp in speakers:
        tmeta += sp.encode("ascii")[: SPEAKER_STRIDE - 1].ljust(SPEAKER_STRIDE, b"\x00")
    for bg in bgs:
        tmeta += scene_label(bg).encode("ascii")[: SCENE_STRIDE - 1].ljust(SCENE_STRIDE, b"\x00")
    if choice_entries:
        tmeta += struct.pack(f"<{len(choice_entries)}H", *choice_entries)
    assert len(tmeta) <= BANK_SIZE, f"text_meta overflow: {len(tmeta)}"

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
    assert last_bank < CRT_TOTAL_BANKS, f"C64 bank overflow: last_bank={last_bank}"

    for old in OUT_DIR.glob("bank*.bin"):
        old.unlink()
    for i, nb in enumerate(node_banks):
        (OUT_DIR / f"bank{STORY_BANK_BASE + i:02d}.bin").write_bytes(nb)
    (OUT_DIR / f"bank{meta_bank:02d}.bin").write_bytes(meta_blob)
    (OUT_DIR / f"bank{text_meta_bank:02d}.bin").write_bytes(tmeta)
    for i, sb in enumerate(str_banks):
        (OUT_DIR / f"bank{str_bank_base + i:02d}.bin").write_bytes(sb)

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

    meta_h = f"""#ifndef MNADV_C64_META_H
#define MNADV_C64_META_H

#define C64_NODE_COUNT         {len(nodes_src)}u
#define C64_NODES_PER_BANK     {NODES_PER_BANK}u
#define C64_NODE_BANK_BASE     {STORY_BANK_BASE}u
#define C64_META_BANK          {meta_bank}u
#define C64_TEXT_META_BANK     {text_meta_bank}u
#define C64_STR_COUNT          {len(raw_strs)}u
#define C64_SPEAKER_COUNT      {len(speakers)}u
#define C64_SPEAKER_STRIDE     {SPEAKER_STRIDE}u
#define C64_SCENE_COUNT        {len(bgs)}u
#define C64_SCENE_STRIDE       {SCENE_STRIDE}u
#define C64_CHOICE_ENTRY_COUNT {len(choice_entries)}u
#define C64_QR_SIZE            {qr_sz}u
#define C64_QR_BYTES           {len(qr_bits)}u

#ifdef MNADV_C64_QR_IMPL
static const unsigned char g_c64_qr_bits[C64_QR_BYTES] = {{
    {qr_c}
}};
#endif

#endif
"""
    (OUT_DIR / "c64_meta.h").write_text(meta_h, encoding="utf-8")
    raw_len = sum(len(s) for s in raw_strs)
    comp_len = sum(len(s) for s in str_banks)
    print(
        f"C64 packed: {len(nodes_src)} nodes ({len(node_banks)} banks), "
        f"{len(raw_strs)} uniq strs ({raw_len} -> {comp_len} B DTE, {len(str_banks)} banks), "
        f"banks {STORY_BANK_BASE}..{last_bank}/{CRT_TOTAL_BANKS - 1} -> {OUT_DIR}"
    )


def main() -> None:
    if len(sys.argv) == 4 and sys.argv[1] == "--mkcrt":
        make_crt(Path(sys.argv[2]), Path(sys.argv[3]))
    else:
        pack_assets()


if __name__ == "__main__":
    main()
