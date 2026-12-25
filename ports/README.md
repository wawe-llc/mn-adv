# Console & Retro Ports (`ports/`)

All files in `ports/` are dual-licensed under **`MIT OR Apache-2.0`** (except
the CC0 1.0 Kenney UI click SFX under `ports/shared/sfx/`).

> **NDA-free policy:** This repository intentionally excludes proprietary
> commercial console SDK adapters (e.g., proprietary Nintendo Switch SDK,
> PlayStation 5, and Xbox GDK shells). Only the platform-neutral C++20 core
> (`console-core/`) and open-SDK pure-C console/retro ports are included here.

---

## 1. Platform-Neutral C++20 Core (`console-core/`)

Zero-dependency C++20 runtime (`mn_adv_console_core`) implementing the `.mnadv`
script interpreter, expression evaluator, save/load JSON serialization, 2D draw
list generation (horizontal CJK/Latin/Cyrillic + pre-shaped vertical Unicode
Mongolian), platform button glyph mapping, 90% TV safe-zone helpers, and a
48 kHz stereo PCM audio mixer.

Commercial console teams can implement `mn_adv::PlatformHost` against their
own licensed SDK without touching engine logic.

### Export Bundle & Run Host Unit Tests

```sh
# 1. Export scripts, 7-language overlays, Tips, trophies & offline R8 font atlas
cargo run -p mn-adv-engine --bin mn_adv_console_pack -- build/console-bundle/mn_adv_bundle.json

# 2. Configure, build & execute C++20 test suite
cmake -S ports/console-core -B build/console-core-test
cmake --build build/console-core-test
./build/console-core-test/mn_adv_console_tests build/console-bundle/mn_adv_bundle.json
```

---

## 2. Pure-C Console & Retro Computer Ports (30 Platforms)

Export the compact two-chapter demo graph (`Stage1` + `stage3`, `ja` + `zh-Hans` + `en`)
once from Rust:

```sh
cargo run -p mn-adv-engine --example export_retro -- build/retro/free-demo.json
```

Every `pack_<platform>.py` script reads `build/retro/free-demo.json` plus
`MN_ADV_PROJECT_DIR` (defaults to `examples/mongolian-wind-demo`), uses the
pinned SIL OFL fonts (`NotoSansSC-Regular.otf`, `LiberationSans.ttf`) and the
CC0 UI SFX in `ports/shared/sfx/`, includes a scannable demo-end graphical QR
code on all 30 platforms (21 consoles + 9 retro computers), and outputs
target-ready packed data under `build/<platform>/`. Override the QR card URL
with `MN_ADV_PROJECT_URL` (default: `https://mc2.wawe.jp/`).

| Platform | Directory | Homebrew SDK / Toolchain | Asset Packer |
| :--- | :--- | :--- | :--- |
| Sega Dreamcast | `ports/dreamcast/` | KallistiOS (`kos.h`), SH-4 GCC, `mkdcdisc` | `python3 ports/dreamcast/tools/pack_dreamcast.py` |
| Sega Mega Drive / Genesis | `ports/megadrive/` | SGDK (`m68k-elf-gcc`, 2 MB cap + SRAM) | `python3 ports/megadrive/tools/pack_megadrive.py` |
| Sega Saturn | `ports/saturn/` | libyaul (`sh2eb-elf-gcc`, pass `MAKE_ISO_XORRISOFS=/usr/bin/xorrisofs`) | `python3 ports/saturn/tools/pack_saturn.py` |
| Famicom / NES | `ports/nes/` | cc65 (`-t nes`, MMC3 256 KB PRG + 8 KB CHR + SRAM) | `python3 ports/nes/tools/pack_nes.py` |
| Super Famicom / SNES | `ports/snes/` | PVSnesLib (`816-tcc` + `wla-65816`, 1 MB LoROM + SRAM) | `python3 ports/snes/tools/pack_snes.py` |
| Game Boy Advance | `ports/gba/` | `arm-none-eabi-gcc` + bare-metal `crt0.s` + `gbafix.py` | `python3 ports/gba/tools/pack_gba.py` |
| Nintendo GameCube | `ports/gc/` | devkitPPC / libogc + `build_gc_iso.py` | `python3 ports/gc/tools/pack_gc.py` |
| Nintendo Wii | `ports/wii/` | devkitPPC / libogc (`wiiuse` + `fat` + `gx` + `asnd`) | `python3 ports/wii/tools/pack_wii.py` |
| Nintendo 64 | `ports/n64/` | libdragon (`mksprite`, `audioconv64`) | `python3 ports/n64/tools/pack_n64.py` |
| Nintendo DS | `ports/nds/` | devkitARM / libnds | `python3 ports/nds/tools/pack_nds.py` |
| Nintendo 3DS | `ports/3ds/` | devkitARM / libctru (dual-screen + touch + NDSP) | `python3 ports/3ds/tools/pack_3ds.py` |
| Nintendo Wii U | `ports/wiiu/` | devkitPPC / `wut` (`OSScreen` + `VPAD` + `sndcore2`) | `python3 ports/wiiu/tools/pack_wiiu.py` |
| Nintendo Switch (homebrew) | `ports/switch-homebrew/` | devkitA64 / `libnx` (1280×720 linear FB + `audout`) | `python3 ports/switch-homebrew/tools/pack_switch.py` |
| NEC PC Engine / TG-16 | `ports/pce/` | cc65 (`-t pce`, HuC6280 256 KB banked HuCard) | `python3 ports/pce/tools/pack_pce.py` |
| NEC PC-FX | `ports/pcfx/` | V810 GCC + open IPL (`tools/open_ipl/`) | `python3 ports/pcfx/tools/pack_pcfx.py` |
| PlayStation 1 | `ports/ps1/` | PSn00bSDK + CMake + `mkpsxiso` | `python3 ports/ps1/tools/pack_ps1.py` |
| PlayStation 2 | `ports/ps2/` | PS2SDK + gsKit | `python3 ports/ps2/tools/pack_ps2.py` |
| PlayStation 3 | `ports/ps3/` | PSL1GHT (`rsx` + `io/pad` + `audio`) | `python3 ports/ps3/tools/pack_ps3.py` |
| PlayStation Portable | `ports/psp/` | PSPSDK | `python3 ports/psp/tools/pack_psp.py` |
| PlayStation Vita | `ports/vita/` | VitaSDK (960×544 framebuffer + touch + `sceAudioOut`) | `python3 ports/vita/tools/pack_vita.py` |
| Original Xbox | `ports/xbox/` | `nxdk` (`XVideo` + `XAudio` + `SDL_GameController`) | `python3 ports/xbox/tools/pack_xbox.py` |
| IBM PC / MS-DOS | `ports/dos/` | DJGPP (`i586-pc-msdosdjgpp-gcc`, VGA Mode 13h + OPL2) | `python3 ports/dos/tools/pack_dos.py` |
| NEC PC-9801 / PC-9821 | `ports/pc98/` | Open Watcom V2 (`wcc`/`wlink` 16-bit, 640×400 + OPN) | `python3 ports/pc98/tools/pack_pc98.py` |
| NEC PC-8801 | `ports/pc88/` | `z88dk` (`+pc88`, YM2203 OPN + 640×200 QR) | `python3 ports/pc88/tools/pack_pc88.py` |
| Commodore Amiga | `ports/amiga/` | `m68k-amigaos-gcc` (OCS/ECS 320×256 32-color) | `python3 ports/amiga/tools/pack_amiga.py` |
| Commodore 64 | `ports/c64/` | cc65 (`-t c64`, Magic Desk `.crt` + SID + PETSCII QR) | `python3 ports/c64/tools/pack_c64.py` |
| MSX / MSX2 | `ports/msx/` | `z88dk` (`+msx -subtype=msxdos`, AY-3-8910 + VDP QR) | `python3 ports/msx/tools/pack_msx.py` |
| ZX Spectrum 48K/128K | `ports/zxspectrum/` | `z88dk` (`+zx`, Beeper/AY-3-8912 + VRAM QR) | `python3 ports/zxspectrum/tools/pack_zx.py` |
| Apple IIe | `ports/apple2/` | cc65 (`-t apple2enh`, ProDOS + HGR QR) | `python3 ports/apple2/tools/pack_apple2.py` |
| Sharp X68000 | `ports/x68000/` | `elf2x68k` (`m68k-xelf-gcc`) + `mk_hdf.py` | `python3 ports/x68000/tools/pack_x68000.py` |

### Shared Assets

- `ports/shared/sfx/`: Kenney UI SFX (`click1.ogg`, `mouseclick1.ogg`, CC0 1.0).
- Procedural icons (`MIT OR Apache-2.0`): `ports/nds/icon.gif` (32×32), `ports/wii/icon.png` (128×48), `ports/wiiu/icon.png` (128×128), `ports/3ds/icon.png` (48×48), `ports/switch-homebrew/icon.jpg` (256×256), `ports/ps3/ICON0.PNG` (320×176), `ports/vita/sce_sys/icon0.png` (128×128).

### Python Packer Requirements

```sh
python3 -m pip install pillow numpy qrcode
# ffmpeg must also be available on PATH for audio conversion
```
