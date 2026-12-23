#!/usr/bin/env python3
"""Build a self-boot Nintendo GameCube GCM (.iso) image from main.dol, apploader.bin, and disc_data."""
from __future__ import annotations

import argparse
import struct
from pathlib import Path

BOOT_BIN_SIZE = 0x0440
BI2_BIN_SIZE = 0x2000
APPLOADER_OFFSET = 0x2440
SECTOR_ALIGN = 2048
DISC_ALIGN = 32768


def align_up(val: int, align: int) -> int:
    return (val + align - 1) & ~(align - 1)


def build_fst(root_dir: Path, data_start_offset: int) -> tuple[bytes, list[tuple[Path, int, int]]]:
    """Build GameCube FST table + string table and compute disc offsets for all files."""
    entries: list[list] = []  # [is_dir, name_off, field1, field2]
    str_table = bytearray()
    file_placements: list[tuple[Path, int, int]] = []

    # Entry 0: root directory
    entries.append([1, 0, 0, 0])

    cur_disc_off = data_start_offset

    def add_str(name: str) -> int:
        off = len(str_table)
        str_table.extend(name.encode("utf-8") + b"\x00")
        return off

    def walk(dir_path: Path, parent_idx: int) -> None:
        nonlocal cur_disc_off
        children = sorted(dir_path.iterdir(), key=lambda p: (not p.is_dir(), p.name))
        for child in children:
            name_off = add_str(child.name)
            if child.is_dir():
                dir_idx = len(entries)
                entries.append([1, name_off, parent_idx, 0])
                walk(child, dir_idx)
                entries[dir_idx][3] = len(entries)
            elif child.is_file():
                fsize = child.stat().st_size
                cur_disc_off = align_up(cur_disc_off, SECTOR_ALIGN)
                entries.append([0, name_off, cur_disc_off, fsize])
                file_placements.append((child, cur_disc_off, fsize))
                cur_disc_off += align_up(fsize, SECTOR_ALIGN)

    walk(root_dir, 0)
    entries[0][3] = len(entries)

    fst_entries_bytes = bytearray()
    for is_dir, name_off, f1, f2 in entries:
        type_and_name = ((is_dir & 0xFF) << 24) | (name_off & 0x00FFFFFF)
        fst_entries_bytes.extend(struct.pack(">III", type_and_name, f1, f2))

    fst_bytes = bytes(fst_entries_bytes) + bytes(str_table)
    return fst_bytes, file_placements


def build_iso(
    dol_path: Path,
    apploader_path: Path,
    disc_data_dir: Path,
    out_iso: Path,
    game_id: str = "GM2E",
    maker_id: str = "00",
    title: str = "mn-adv Demo",
) -> None:
    dol_bytes = dol_path.read_bytes()
    appldr_raw = apploader_path.read_bytes()
    appldr_padded = appldr_raw + b"\x00" * (align_up(len(appldr_raw), 32) - len(appldr_raw))

    appldr_hdr = bytearray(32)
    appldr_hdr[0:16] = b"2026/12/07".ljust(16, b"\x00")
    struct.pack_into(">III", appldr_hdr, 16, 0x81200000, len(appldr_padded), 0)

    dol_offset = align_up(APPLOADER_OFFSET + len(appldr_hdr) + len(appldr_padded), SECTOR_ALIGN)
    fst_offset = align_up(dol_offset + len(dol_bytes), SECTOR_ALIGN)

    # First pass to get exact FST size so we know where data files begin
    fst_probe, _ = build_fst(disc_data_dir, fst_offset)
    data_start = align_up(fst_offset + len(fst_probe), SECTOR_ALIGN)
    fst_bytes, placements = build_fst(disc_data_dir, data_start)
    assert len(fst_bytes) == len(fst_probe)

    boot_bin = bytearray(BOOT_BIN_SIZE)
    boot_bin[0:4] = game_id.encode("ascii")[:4].ljust(4, b"\x00")
    boot_bin[4:6] = maker_id.encode("ascii")[:2].ljust(2, b"\x00")
    struct.pack_into(">I", boot_bin, 0x001C, 0xC2339F3D)
    title_bytes = title.encode("ascii", "replace")[:0x3DF]
    boot_bin[0x0020 : 0x0020 + len(title_bytes)] = title_bytes
    struct.pack_into(">IIII", boot_bin, 0x0420, dol_offset, fst_offset, len(fst_bytes), len(fst_bytes))

    bi2_bin = bytearray(BI2_BIN_SIZE)
    # 0x04: Simulated memory size (24 MiB), 0x18: Country code (1 = USA/NTSC)
    struct.pack_into(">I", bi2_bin, 0x04, 0x01800000)
    struct.pack_into(">I", bi2_bin, 0x18, 1)

    total_end = placements[-1][1] + align_up(placements[-1][2], SECTOR_ALIGN) if placements else data_start
    total_size = align_up(total_end, DISC_ALIGN)

    out_iso.parent.mkdir(parents=True, exist_ok=True)
    with open(out_iso, "wb") as f:
        f.write(boot_bin)
        f.write(bi2_bin)
        assert f.tell() == APPLOADER_OFFSET
        f.write(appldr_hdr)
        f.write(appldr_padded)

        f.seek(dol_offset)
        f.write(dol_bytes)

        f.seek(fst_offset)
        f.write(fst_bytes)

        for src_path, disc_off, fsize in placements:
            f.seek(disc_off)
            with open(src_path, "rb") as sf:
                f.write(sf.read())

        if f.tell() < total_size:
            f.seek(total_size - 1)
            f.write(b"\x00")

    print(
        f"Built GC ISO: {out_iso} ({total_size / 1024 / 1024:.2f} MiB, "
        f"dol@0x{dol_offset:X}, fst@0x{fst_offset:X} [{len(fst_bytes)}B], {len(placements)} files)"
    )


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--dol", type=Path, required=True)
    ap.add_argument("--apploader", type=Path, required=True)
    ap.add_argument("--data", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    args = ap.parse_args()
    build_iso(args.dol, args.apploader, args.data, args.out)


if __name__ == "__main__":
    main()
