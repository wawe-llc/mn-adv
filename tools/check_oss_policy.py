#!/usr/bin/env python3
"""Open-source repository hygiene, font license, PUA, and secret audit.

Checks tracked files when run inside a Git repository with committed/staged
files, or walks the working tree (skipping target/, build/, .git/) otherwise.
"""
from __future__ import annotations

import hashlib
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

PINNED_FONTS = {
    "examples/mongolian-wind-demo/assets/fonts/LiberationSans.ttf":
        "e5b0af421ea2bfbc1ac8d251d647268087ae82786234c57f757d1f0b90fa8b49",
    "examples/mongolian-wind-demo/assets/fonts/NotoSansMongolian-Regular.ttf":
        "e458bbdef2ac9579315293070b8f72abc290a42a0279a99b50a9829a7ccd8245",
    "examples/mongolian-wind-demo/assets/fonts/NotoSansSC-Regular.otf":
        "2c76254f6fc379fddfce0a7e84fb5385bb135d3e399294f6eeb6680d0365b74b",
    "examples/mongolian-wind-demo/assets/fonts/OFL.txt":
        "b0158b3c0b16c20e22ea662850503a7980111c5c704501e942cc1a7ed12dc011",
}

FONT_EXTENSIONS = {
    ".ttf", ".otf", ".ttc", ".otc", ".woff", ".woff2", ".eot",
    ".fon", ".fnt", ".pfa", ".pfb", ".bdf", ".pcf", ".sfd", ".dfont",
}
FONT_MAGIC = (b"\x00\x01\x00\x00", b"OTTO", b"ttcf", b"wOFF", b"wOF2", b"true", b"typ1")
SECRET_EXTENSIONS = {".p8", ".p12", ".jks", ".keystore", ".pfx", ".mobileprovision", ".provisionprofile"}
TEXT_EXTENSIONS = {
    ".rs", ".toml", ".md", ".txt", ".json", ".yml", ".yaml", ".js", ".css",
    ".html", ".py", ".kt", ".kts", ".swift", ".h", ".plist", ".xml", ".mnadv",
    ".storekit", ".entitlements", ".xcprivacy", ".storyboard", ".properties",
    ".c", ".cpp", ".hpp", ".s", ".cmake", ".ld", ".cnf", ".sh", ".ps1", ".specs",
}
FORBIDDEN_BINARY_EXTENSIONS = {
    ".elf", ".dol", ".z64", ".o", ".d", ".map", ".pbp", ".sfo",
    ".pyc", ".cdi", ".iso", ".gba", ".nds",
    ".3dsx", ".cia", ".vpk", ".self", ".velf", ".sfb", ".cue", ".a", ".smdh",
    ".nro", ".nacp", ".rpx", ".wuhb", ".xbe", ".sfc", ".smc", ".nes", ".pce",
    ".gen", ".obj", ".sym", ".pic",
    ".exe", ".com", ".img", ".tap", ".t88", ".prg", ".crt", ".d64", ".dsk",
}
FORBIDDEN_PORT_PREFIXES = (
    "ports/switch/",
    "ports/ps5/",
    "ports/xbox-console/",
)

# Build forbidden substrings dynamically so this script does not flag itself.
FORBIDDEN_TERMS = [
    "nani" + "novel",
    "elrin" + "gus",
    ".na" + "ni",
    "addressable" + "assetsdata",
    "simple music " + "player",
    "paradox" + "notion",
    "pattern" + "climpek",
    "glen " + "hunter",
    "4289" + "610",
    "ep1_" + "full",
    "com.wawe." + "mc2",
    "192.168." + "0.118",
    "avg." + "wawe.jp",
    "sim" + "hei",
    "zhong" + "yi",
    "menk" + "soft",
    "mqg8" + "f02",
    "mongolian" + "white",
    "mx" + "hwt",
    "dele" + "hi",
    "gege" + "pixel",
    "sta" + "ge4",
    "sta" + "ge5",
    "sta" + "ge6",
    "mc" + "2_",
    "mc" + "2-",
    "<n" + "n/",
    "nn::" + "audio",
    "nn::" + "hid",
    "nn::" + "fs",
    "nn::" + "account",
    "trc " + "r5",
    "xr-" + "0",
    "trophy" + "2",
    "xgame" + "save",
    "xs" + "api",
    "d3d12" + ".x",
    "s.ff18" + ".com",
]

ALLOWED_TERMS_BY_PATH = {
    "examples/mongolian-wind-demo/game.toml": {"4289" + "610"},
}

MAX_FILE_BYTES = 25 * 1024 * 1024
SKIP_PARTS = {".git", "target", "build", "dist", "__pycache__", "Save"}
SELF_REL = "tools/check_oss_policy.py"


def iter_files() -> list[tuple[str, Path]]:
    try:
        out = subprocess.check_output(["git", "ls-files", "-z"], cwd=ROOT, stderr=subprocess.DEVNULL)
        items = [raw.decode("utf-8") for raw in out.split(b"\0") if raw]
        if items:
            return [(rel, ROOT / rel) for rel in items if (ROOT / rel).is_file()]
    except Exception:
        pass
    found: list[tuple[str, Path]] = []
    for p in sorted(ROOT.rglob("*")):
        if not p.is_file():
            continue
        rel = p.relative_to(ROOT)
        if any(part in SKIP_PARTS for part in rel.parts):
            continue
        found.append((rel.as_posix(), p))
    return found


def has_pua(text: str) -> bool:
    return any("\ue000" <= ch <= "\uf8ff" for ch in text)


def main() -> int:
    errors: list[str] = []
    seen_fonts: set[str] = set()
    files = iter_files()

    for rel, path in files:
        if rel == SELF_REL:
            continue
        size = path.stat().st_size
        if size > MAX_FILE_BYTES:
            errors.append(f"File exceeds 25 MiB limit ({size} B): {rel}")

        suffix = path.suffix.lower()
        if suffix in SECRET_EXTENSIONS:
            errors.append(f"Forbidden secret/signing extension: {rel}")

        data = path.read_bytes()
        if rel in PINNED_FONTS:
            seen_fonts.add(rel)
            actual = hashlib.sha256(data).hexdigest()
            if actual != PINNED_FONTS[rel]:
                errors.append(f"Pinned OFL font/license checksum mismatch: {rel} ({actual})")
            continue

        if suffix in FONT_EXTENSIONS or data[:4] in FONT_MAGIC:
            errors.append(f"Unapproved font file: {rel}")

        rel_lower = rel.lower()
        for prefix in FORBIDDEN_PORT_PREFIXES:
            if rel_lower.startswith(prefix):
                errors.append(f"Forbidden commercial NDA port directory: {rel}")

        if suffix in FORBIDDEN_BINARY_EXTENSIONS:
            errors.append(f"Forbidden prebuilt binary extension: {rel}")
        if rel_lower.startswith("ports/") and suffix == ".bin":
            errors.append(f"Forbidden prebuilt .bin under ports/: {rel}")

        for term in FORBIDDEN_TERMS:
            if term in rel_lower:
                errors.append(f"Forbidden term '{term}' in path: {rel}")

        if suffix in TEXT_EXTENSIONS or path.name.lower() == "makefile":
            text = data.decode("utf-8", errors="ignore")
            text_lower = text.lower()
            allowed = ALLOWED_TERMS_BY_PATH.get(rel, ())
            for term in FORBIDDEN_TERMS:
                if term in allowed:
                    continue
                if term in text_lower:
                    errors.append(f"Forbidden term '{term}' in file: {rel}")
            if suffix in {".mnadv", ".txt", ".json", ".toml"} and has_pua(text):
                errors.append(f"Private-use area (PUA) codepoints found in: {rel}")

    for missing in sorted(set(PINNED_FONTS) - seen_fonts):
        errors.append(f"Missing pinned OFL font/license file: {missing}")

    if errors:
        print(f"OSS policy FAILED ({len(errors)} issue(s)):", file=sys.stderr)
        for err in errors[:100]:
            print(f"  - {err}", file=sys.stderr)
        if len(errors) > 100:
            print(f"  ... and {len(errors) - 100} more", file=sys.stderr)
        return 1

    print(f"OSS policy PASSED ({len(files)} files checked; 3 pinned OFL fonts, 0 PUA, 0 forbidden refs).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
