#!/usr/bin/env python3
"""Create a bootable Sharp X68000 Human68k SASI .HDF image from a staging directory."""
from __future__ import annotations

import argparse
import math
import struct
from pathlib import Path


def split_83(name: str) -> tuple[bytes, bytes]:
    upper = name.upper()
    if "." in upper:
        stem, ext = upper.rsplit(".", 1)
    else:
        stem, ext = upper, ""
    if len(stem) > 8 or len(ext) > 3:
        raise ValueError(f"Filename not 8.3 compatible for FAT16: {name!r}")
    return stem.encode("ascii").ljust(8, b" "), ext.encode("ascii").ljust(3, b" ")


def make_dirent(name8: bytes, ext3: bytes, attr: int, cluster: int, size: int) -> bytes:
    # Human68k FAT16 directory entry (32 bytes, little-endian cluster & size)
    # Time: 12:00:00 (0x6000), Date: 1993-03-20 ((1993-1980)<<9 | 3<<5 | 20 = 0x1A74)
    return struct.pack(
        "<8s3sB10sHHHI",
        name8,
        ext3,
        attr,
        b"\x00" * 10,
        0x6000,
        0x1A74,
        cluster & 0xFFFF,
        size & 0xFFFFFFFF,
    )


def extract_boot_templates(xm6g_exe: Path) -> tuple[bytes, bytes]:
    data = xm6g_exe.read_bytes()
    p2 = data.find(b"Hudson soft 2.00")
    p3 = data.find(b"X68000 HARD DISK IPL MENU")
    if p2 < 0 or p3 < 0:
        raise RuntimeError("Could not locate SASI IPL / PBR templates inside xm6g.exe")
    pbr = bytearray(data[p2 - 2 : p2 - 2 + 516])
    pbr_full = bytearray(1024)
    pbr_full[: len(pbr)] = pbr
    sasi_ipl = data[p3 - 0x48 : p3 - 0x48 + 1024]
    return bytes(sasi_ipl), bytes(pbr_full)


def build_hdf(
    src_dir: Path,
    out_hdf: Path,
    size_mb: int,
    xm6g_exe: Path,
    sasi_ipl_path: Path | None = None,
    pbr_path: Path | None = None,
) -> None:
    if sasi_ipl_path and sasi_ipl_path.is_file() and pbr_path and pbr_path.is_file():
        sasi_ipl = sasi_ipl_path.read_bytes()
        pbr_tmpl = bytearray(1024)
        pbr_raw = pbr_path.read_bytes()
        pbr_tmpl[: len(pbr_raw)] = pbr_raw
    else:
        sasi_ipl, pbr_raw = extract_boot_templates(xm6g_exe)
        pbr_tmpl = bytearray(pbr_raw)

    sasi_sizes = {
        10: 0x9F5400,    # 10,441,728 bytes (40,788 * 256B)
        20: 0x13C9800,   # 20,748,288 bytes (81,048 * 256B)
        40: 0x2793000,   # 41,496,576 bytes (162,096 * 256B)
    }
    if size_mb not in sasi_sizes:
        raise ValueError(f"XM6 SASI requires size_mb in {list(sasi_sizes.keys())}, got {size_mb}")
    total_bytes = sasi_sizes[size_mb]
    phys_sec_size = 256
    lsec_size = 1024
    part_start_phys = 0x20  # 32 physical sectors = 8192 bytes
    total_phys_secs = total_bytes // phys_sec_size
    part_phys_secs = total_phys_secs - part_start_phys
    total_lsecs = part_phys_secs // 4  # 1024-byte logical sectors
    assert total_lsecs < 65536, f"Partition too large for 16-bit BPB sectors: {total_lsecs}"

    lsecs_per_cluster = 2 if size_mb <= 40 else 4
    part_name = b"Human/02" if lsecs_per_cluster == 2 else b"Human/04"
    cluster_size = lsec_size * lsecs_per_cluster
    num_fats = 2
    reserved_lsecs = 1
    root_entries = 512
    root_dir_lsecs = (root_entries * 32) // lsec_size  # 16 logical sectors

    # Match HUMAN.SYS 0x1948..0x196a FAT size calculation exactly
    raw_clusters = (total_lsecs // lsecs_per_cluster) + 2
    secs_per_fat = ((raw_clusters * 4) + 2047) >> 11
    data_start_lsec = reserved_lsecs + num_fats * secs_per_fat + root_dir_lsecs
    data_clusters = (total_lsecs - data_start_lsec) // lsecs_per_cluster
    assert 4086 < data_clusters <= 65520, f"Cluster count {data_clusters} out of FAT16 range"

    # Patch PBR BPB (big-endian at offset 0x12..0x21)
    struct.pack_into(
        ">HBBHHHBBI",
        pbr_tmpl,
        0x12,
        lsec_size,
        lsecs_per_cluster,
        num_fats,
        reserved_lsecs,
        root_entries,
        total_lsecs,
        0xF8,
        secs_per_fat,
        part_start_phys,
    )

    fat = [0] * (data_clusters + 2)
    fat[0] = 0xF8FF
    fat[1] = 0xFFFF
    next_cluster = 2

    img = bytearray(total_bytes)

    # 1. SASI IPL at 0x0000
    img[0 : len(sasi_ipl)] = sasi_ipl

    # 2. X68K partition table at physical sector 4 (0x0400)
    # Header: "X68K", start=0x20, end=total_phys_secs, end=total_phys_secs
    ptab = bytearray(256)
    struct.pack_into(">4sIII", ptab, 0x00, b"X68K", part_start_phys, total_phys_secs, total_phys_secs)
    # Entry 0: "Human/02" or "Human/04", flag_start=0x00000020 (bootable), size=part_phys_secs
    struct.pack_into(">8sII", ptab, 0x10, part_name, part_start_phys, part_phys_secs)
    img[0x0400 : 0x0500] = ptab

    # 3. PBR at partition start (0x2000)
    part_base = part_start_phys * phys_sec_size
    img[part_base : part_base + 1024] = pbr_tmpl

    data_base = part_base + data_start_lsec * lsec_size

    def alloc_clusters(n_clusters: int) -> int:
        nonlocal next_cluster
        if n_clusters == 0:
            return 0
        start = next_cluster
        if start + n_clusters - 2 > data_clusters:
            raise RuntimeError(f"HDF image full (need {n_clusters} more clusters)")
        for i in range(n_clusters - 1):
            fat[start + i] = start + i + 1
        fat[start + n_clusters - 1] = 0xFFFF
        next_cluster += n_clusters
        return start

    def write_cluster_data(start_cluster: int, payload: bytes) -> None:
        n_clusters = (len(payload) + cluster_size - 1) // cluster_size
        c = start_cluster
        for i in range(n_clusters):
            off = data_base + (c - 2) * cluster_size
            chunk = payload[i * cluster_size : (i + 1) * cluster_size]
            img[off : off + len(chunk)] = chunk
            c = fat[c]

    def populate_dir(dir_path: Path, parent_cluster: int, is_root: bool) -> tuple[int, bytes]:
        entries = bytearray()
        dir_cluster = 0 if is_root else alloc_clusters(1)

        if not is_root:
            entries += make_dirent(b".       ", b"   ", 0x10, dir_cluster, 0)
            entries += make_dirent(b"..      ", b"   ", 0x10, parent_cluster, 0)

        # Put HUMAN.SYS and COMMAND.X first in root so HUMAN.SYS is contiguous at cluster 2!
        children = list(dir_path.iterdir())
        def sort_key(p: Path) -> tuple[int, str]:
            up = p.name.upper()
            if is_root and up == "HUMAN.SYS":
                return (0, up)
            if is_root and up == "COMMAND.X":
                return (1, up)
            if is_root and up == "AUTOEXEC.BAT":
                return (2, up)
            return (3 if p.is_file() else 4, up)

        for p in sorted(children, key=sort_key):
            name8, ext3 = split_83(p.name)
            if p.is_dir():
                sub_cl, _ = populate_dir(p, dir_cluster, is_root=False)
                entries += make_dirent(name8, ext3, 0x10, sub_cl, 0)
            else:
                raw = p.read_bytes()
                n_cl = (len(raw) + cluster_size - 1) // cluster_size
                cl = alloc_clusters(n_cl)
                if n_cl > 0:
                    write_cluster_data(cl, raw)
                attr = 0x20
                if is_root and p.name.upper() == "HUMAN.SYS":
                    attr = 0x27  # Archive + ReadOnly + Hidden + System
                entries += make_dirent(name8, ext3, attr, cl, len(raw))

        if is_root:
            if len(entries) > root_entries * 32:
                raise RuntimeError("Root directory overflow")
            return 0, bytes(entries)

        # Subdirectory may span >1 cluster if many files
        n_dir_cl = max(1, (len(entries) + cluster_size - 1) // cluster_size)
        if n_dir_cl > 1:
            # Re-allocate contiguous/chained clusters for multi-cluster subdir
            extra = alloc_clusters(n_dir_cl - 1)
            fat[dir_cluster] = extra
        write_cluster_data(dir_cluster, bytes(entries))
        return dir_cluster, b""

    _, root_bytes = populate_dir(src_dir, 0, is_root=True)

    # Write FAT1 and FAT2 (Human68k native HDD FAT16 is big-endian)
    fat_bytes = struct.pack(f">{len(fat)}H", *fat)
    fat_padded = fat_bytes.ljust(secs_per_fat * lsec_size, b"\x00")
    fat1_off = part_base + reserved_lsecs * lsec_size
    fat2_off = fat1_off + secs_per_fat * lsec_size
    img[fat1_off : fat1_off + len(fat_padded)] = fat_padded
    img[fat2_off : fat2_off + len(fat_padded)] = fat_padded

    # Write Root Directory
    root_off = fat2_off + secs_per_fat * lsec_size
    img[root_off : root_off + len(root_bytes)] = root_bytes

    out_hdf.parent.mkdir(parents=True, exist_ok=True)
    out_hdf.write_bytes(img)
    used_mb = (next_cluster - 2) * cluster_size / (1024 * 1024)
    print(f"mk_hdf: wrote {out_hdf} ({total_bytes} bytes, {used_mb:.2f} MiB used / {size_mb} MiB, {next_cluster - 2}/{data_clusters} clusters)")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--src", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--size-mb", type=int, default=40)
    ap.add_argument("--xm6g", type=Path, required=True)
    args = ap.parse_args()
    build_hdf(args.src, args.out, args.size_mb, args.xm6g)


if __name__ == "__main__":
    main()
