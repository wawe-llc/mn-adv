#!/usr/bin/env python3
"""Pack ZX Spectrum 48K/128K (z88dk +zx) compact branching Ch.1-2 demo + QR into build/zxspectrum/."""
from __future__ import annotations

import json
import os
from collections import Counter, deque
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
EXPORT_JSON = ROOT / "build" / "retro" / "free-demo.json"
OUT_DIR = ROOT / "build" / "zxspectrum"
PROJECT_URL = os.environ.get("MN_ADV_PROJECT_URL", "https://mc2.wawe.jp/")

MAX_DATA_BYTES = 18000
SPEAKER_STRIDE = 18
SCENE_STRIDE = 20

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
        if freq < 3:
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


def select_subset(nodes_src: list[dict], target_count: int) -> list[int]:
    """Select a connected BFS branching subset starting at node 0."""
    seen: set[int] = set()
    order: list[int] = []
    q: deque[int] = deque([0])
    while q and len(order) < target_count:
        nid = q.popleft()
        if nid in seen or nid < 0 or nid >= len(nodes_src):
            continue
        seen.add(nid)
        order.append(nid)
        node = nodes_src[nid]
        edges = node.get("edges", [])
        cc = len(node.get("choices", [])[:4])
        limit = cc if cc > 0 else 1
        for e in edges[:limit]:
            ei = int(e)
            if 0 <= ei < len(nodes_src) and ei not in seen:
                q.append(ei)
    return order


def build_pack(nodes_src: list[dict], order: list[int]):
    remap = {old: new for new, old in enumerate(order)}
    bgs, bg_map = [], {}
    bgms, bgm_map = [], {}
    speakers, sp_map = [], {}
    raw_strs, str_map = [], {}
    choice_entries: list[int] = []

    def add_str(s: str) -> int:
        s = to_ascii(s)
        if s in str_map:
            return str_map[s]
        idx = len(raw_strs)
        raw_strs.append(s)
        str_map[s] = idx
        return idx

    nodes_out = []
    for old_id in order:
        node = nodes_src[old_id]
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
        edges_raw = (node.get("edges", []) + [0] * 4)[:4]
        edges_mapped = []
        any_valid = False
        for i in range(4):
            ei = int(edges_raw[i])
            if ei in remap:
                edges_mapped.append(remap[ei])
                if i < (len(choices) if choices else 1):
                    any_valid = True
            else:
                edges_mapped.append(0xFFFF)
        flags = 1 if (node.get("terminal") or not any_valid) else 0
        nodes_out.append((
            bg_map[bg], bgm_map.get(bgm, 0xFF), sp_id, len(choices),
            flags, choice_base & 0xFF, tx_id, edges_mapped,
        ))

    dte_table, comp_strs = dte_compress_all(raw_strs)
    pool = bytearray()
    str_offs: list[int] = []
    str_lens: list[int] = []
    for b in comp_strs:
        str_offs.append(len(pool))
        str_lens.append(len(b))
        pool.extend(b)

    total_bytes = (
        len(dte_table)
        + len(nodes_out) * 16
        + len(speakers) * SPEAKER_STRIDE
        + len(bgs) * SCENE_STRIDE
        + len(choice_entries) * 2
        + len(str_offs) * 2
        + len(str_lens)
        + len(pool)
    )
    return {
        "nodes": nodes_out,
        "bgs": bgs,
        "speakers": speakers,
        "choices": choice_entries,
        "dte": dte_table,
        "str_offs": str_offs,
        "str_lens": str_lens,
        "pool": bytes(pool),
        "raw_len": sum(len(s) for s in raw_strs),
        "total_bytes": total_bytes,
        "str_count": len(raw_strs),
    }


def fmt_u8_array(data: bytes) -> str:
    if not data:
        return "0x00"
    lines = []
    for i in range(0, len(data), 16):
        lines.append("    " + ", ".join(f"0x{b:02X}" for b in data[i : i + 16]))
    return ",\n".join(lines)


def fmt_u16_list(vals: list[int]) -> str:
    if not vals:
        return "    0u"
    lines = []
    for i in range(0, len(vals), 12):
        lines.append("    " + ", ".join(f"{v}u" for v in vals[i : i + 12]))
    return ",\n".join(lines)


def fmt_u8_list(vals: list[int]) -> str:
    if not vals:
        return "    0u"
    lines = []
    for i in range(0, len(vals), 16):
        lines.append("    " + ", ".join(f"{v}u" for v in vals[i : i + 16]))
    return ",\n".join(lines)


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    data = json.loads(EXPORT_JSON.read_text(encoding="utf-8"))
    nodes_src = data["locales"]["en"]["nodes"]

    # Binary search largest connected branching Ch.1-2 subset fitting within MAX_DATA_BYTES
    lo, hi = 32, min(len(nodes_src), 900)
    best = None
    while lo <= hi:
        mid = (lo + hi) // 2
        order = select_subset(nodes_src, mid)
        pack = build_pack(nodes_src, order)
        if pack["total_bytes"] <= MAX_DATA_BYTES and max(pack["str_lens"], default=0) <= 255 and len(pack["choices"]) <= 255:
            best = pack
            lo = mid + 1
        else:
            hi = mid - 1
    assert best is not None, "Failed to fit ZX Spectrum subset into RAM budget"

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

    sp_blob = bytearray()
    for s in best["speakers"]:
        sp_blob += s.encode("ascii")[: SPEAKER_STRIDE - 1].ljust(SPEAKER_STRIDE, b"\x00")
    sc_blob = bytearray()
    for bg in best["bgs"]:
        sc_blob += scene_label(bg).encode("ascii")[: SCENE_STRIDE - 1].ljust(SCENE_STRIDE, b"\x00")

    node_rows = []
    for bg_id, bgm_id, sp_id, cc, flags, cb, tx_id, edges in best["nodes"]:
        e_str = ", ".join(f"0x{e:04X}u" for e in edges)
        node_rows.append(f"    {{ {bg_id}u, {bgm_id}u, {sp_id}u, {cc}u, {flags}u, {cb}u, {tx_id}u, {{ {e_str} }} }}")

    nodes_c = ",\n".join(node_rows)
    ch_c = fmt_u16_list(best["choices"])
    offs_c = fmt_u16_list(best["str_offs"])
    lens_c = fmt_u8_list(best["str_lens"])

    header = f"""#ifndef MNADV_ZX_STORY_H
#define MNADV_ZX_STORY_H

#define ZX_NODE_COUNT      {len(best["nodes"])}u
#define ZX_STR_COUNT       {best["str_count"]}u
#define ZX_SPEAKER_COUNT   {len(best["speakers"])}u
#define ZX_SPEAKER_STRIDE  {SPEAKER_STRIDE}u
#define ZX_SCENE_COUNT     {len(best["bgs"])}u
#define ZX_SCENE_STRIDE    {SCENE_STRIDE}u
#define ZX_CHOICE_COUNT    {len(best["choices"])}u
#define ZX_QR_SIZE         {qr_sz}u
#define ZX_QR_BYTES        {len(qr_bits)}u

typedef struct {{
    unsigned char bg_id;
    unsigned char bgm_id;
    unsigned char sp_id;
    unsigned char choice_count;
    unsigned char flags;
    unsigned char choice_base;
    unsigned int tx_id;
    unsigned int edges[4];
}} ZxNode;

#ifdef MNADV_ZX_STORY_IMPL
static const unsigned char g_zx_dte[256] = {{
    {fmt_u8_array(best["dte"])}
}};
static const unsigned char g_zx_speakers[{max(1, len(sp_blob))}] = {{
    {fmt_u8_array(bytes(sp_blob)) if sp_blob else "0x00"}
}};
static const unsigned char g_zx_scenes[{max(1, len(sc_blob))}] = {{
    {fmt_u8_array(bytes(sc_blob)) if sc_blob else "0x00"}
}};
static const unsigned int g_zx_choices[{max(1, len(best["choices"]))}] = {{
    {ch_c}
}};
static const ZxNode g_zx_nodes[ZX_NODE_COUNT] = {{
{nodes_c}
}};
static const unsigned int g_zx_str_offs[ZX_STR_COUNT] = {{
    {offs_c}
}};
static const unsigned char g_zx_str_lens[ZX_STR_COUNT] = {{
    {lens_c}
}};
static const unsigned char g_zx_str_pool[{len(best["pool"])}] = {{
    {fmt_u8_array(best["pool"])}
}};
static const unsigned char g_zx_qr_bits[ZX_QR_BYTES] = {{
    {fmt_u8_array(bytes(qr_bits))}
}};
#endif

#endif
"""
    (OUT_DIR / "zx_story.h").write_text(header, encoding="utf-8")
    print(
        f"ZX Spectrum packed: {len(best['nodes'])} nodes, {best['str_count']} uniq strs "
        f"({best['raw_len']} -> {len(best['pool'])} B DTE), total_data={best['total_bytes']} B, "
        f"QR={qr_sz}x{qr_sz} -> {OUT_DIR}"
    )


if __name__ == "__main__":
    main()
