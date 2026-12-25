# mn-adv

**English** | [日本語](README.ja.md) | [简体中文](README.zh-CN.md) | [Монгол / ᠮᠣᠩᠭᠣᠯ](README.mn.md)

**A Mongolian-born cross-platform Visual Novel / ADV engine written in Rust & Bevy 0.18.**

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)

**mn-adv** grew out of shipping a commercial multilingual visual novel across
desktop, web, and mobile. It pairs native **Standard Unicode Traditional Vertical
Mongolian** shaping (top-to-bottom, left-to-right columns via HarfRust + tiny-skia),
**zero-SDK 2D mesh avatars** (`bevy_mesh_avatar`), full **gamepad / handheld support**,
and **data-driven `.mnadv` scripts** — all in a single Rust + Bevy workspace.

> **日本語概要**：Rust & Bevy 0.18 製のクロスプラットフォーム対応ビジュアルノベル／ADV エンジンです。標準 Unicode 縦書きモンゴル文字組版、Live2D SDK 不要の 2D メッシュアバター (`bevy_mesh_avatar`)、ゲームパッド対応、Web/Android/iOS/macOS テンプレートを備えています。エンジンは `MIT OR Apache-2.0`、同梱の体験版アセット（第1〜2話）は WAWE LLC が著作権を留保します。
>
> **中文简介**：源自蒙古题材商业作品的 Rust + Bevy 0.18 跨平台视觉小说 / ADV 引擎。原生支持标准 Unicode 传统竖排蒙文排版、无 Live2D SDK 授权费的 2D 网格动态立绘（`bevy_mesh_avatar`）、完整手柄支持，以及 Web/Android/iOS/macOS 打包模板。引擎代码采用 `MIT OR Apache-2.0` 双许可；内置《蒙古之风》第 1–2 话试玩版素材版权归 WAWE LLC 所有（详见 [`ASSETS_LICENSE.md`](examples/mongolian-wind-demo/ASSETS_LICENSE.md)）。
>
> **ᠮᠣᠩᠭᠣᠯ ᠲᠣᠪᠴᠢ ᠲᠠᠨᠢᠯᠴᠠᠭᠤᠯᠭ᠎ᠠ**：Rust ᠪᠠ Bevy 0.18 ᠳᠡᠭᠡᠷ᠎ᠡ ᠪᠦᠲᠦᠭᠡᠭᠰᠡᠨ ᠣᠯᠠᠨ ᠲᠠᠪᠴᠠᠩᠲᠤ ᠬᠠᠷᠠᠭᠠᠨ ᠤ ᠲᠤᠭᠤᠵᠢ / ADV ᠬᠥᠳᠡᠯᠭᠡᠭᠦᠷ᠃

---

## Screenshots

| | |
| :---: | :---: |
| ![Title Screen — English UI & Steppe Calligraphy](examples/mongolian-wind-demo/screenshots/title-en.jpg)<br><sub>Title Screen (English UI & Steppe Calligraphy)</sub> | ![English Gameplay & Dialogue UI](examples/mongolian-wind-demo/screenshots/dialogue-en.jpg)<br><sub>English Gameplay & Achievement Toast</sub> |
| ![Japanese Localization — Chongzheng Academy](examples/mongolian-wind-demo/screenshots/dialogue-ja.jpg)<br><sub>Japanese Localization (Chongzheng Academy)</sub> | ![Chinese Branching Choices & ADV Toolbar](examples/mongolian-wind-demo/screenshots/choices-zh.jpg)<br><sub>Chinese Branching Choices & ADV Toolbar</sub> |
| ![Traditional Vertical Unicode Mongolian](examples/mongolian-wind-demo/screenshots/dialogue-mn-mong.jpg)<br><sub>Traditional Vertical Unicode Mongolian (`mn-Mong`)</sub> | ![Built-in Historical Glossary / Tips](examples/mongolian-wind-demo/screenshots/tips-en.jpg)<br><sub>Built-in Historical Glossary / Tips</sub> |

<sub>Captured live from the bundled *Mongolian Wind: Chongzheng Academy* Chapters 1–2 demo ([`examples/mongolian-wind-demo/`](examples/mongolian-wind-demo/), see [`ASSETS_LICENSE.md`](examples/mongolian-wind-demo/ASSETS_LICENSE.md)).</sub>

---

## Highlights

- **Cross-platform ready**: Desktop (Windows / macOS / Linux / Steam Deck), WebAssembly, Android, and iOS templates included under [`templates/`](templates/).
- **Native Traditional Mongolian vertical typography**: Uses `harfrust`, `ttf-parser`, and `tiny-skia` to shape and wrap Unicode Mongolian (`U+1800–U+18AF`) vertically with zero legacy PUA font hacks.
- **Native 2D mesh avatars (`bevy_mesh_avatar`)**: Bone deformation, physics sway, blinking, and kana lip-sync directly in Bevy 0.18 — no proprietary SDK or WebView required.
- **Declarative `.mnadv` scripts (`mn-adv-script`)**: Simple plain-text syntax with labels, commands, choices, variables, expressions, and multi-locale overrides.
- **7-language UI & localization**: English, Japanese, Simplified Chinese, Traditional Chinese, Russian, Traditional Mongolian, and Cyrillic Mongolian.
- **Full game-feel toolkit**: Auto-play, skip mode (read-only or all), backlog with rollback, manual + quick save slots, CG/music galleries, glossary (Tips), achievements, and controller navigation.
- **Optional encrypted asset container (`mn-adv-asset-pack`)**: AES-256-GCM + zlib indexed archive reader.
- **Console C++20 core & 30 pure-C console/retro computer ports (`ports/`)**: Platform-neutral C++20 core (`console-core/`) for integrating custom console hosts, plus open-SDK pure-C runtimes and offline packers (all 30 with demo-end graphical QR codes) for **NES, SNES, Mega Drive, PC Engine, Dreamcast, Saturn, GBA, GameCube, Wii, Wii U, Switch (libnx), N64, NDS, 3DS, PC-FX, PS1, PS2, PS3 (PSL1GHT), PSP, PS Vita, Original Xbox (nxdk), IBM PC/MS-DOS, NEC PC-9801, NEC PC-8801, Commodore Amiga, Commodore 64, MSX2, ZX Spectrum, Apple IIe, and Sharp X68000**.

---

## Workspace Layout

```text
mn-adv/
├── crates/
│   ├── mn-adv-script/      # Standalone .mnadv parser & expression evaluator
│   ├── mn-adv-asset-pack/  # Optional AES-256-GCM + zlib asset container
│   ├── bevy_mesh_avatar/   # Standalone Bevy 0.18 2D mesh avatar renderer
│   └── mn-adv-engine/      # Data-driven Bevy ADV runtime, UI & platform bridges
├── examples/
│   ├── minimal/            # Tiny starter project (< 15 KB)
│   └── mongolian-wind-demo/# Mongolian Wind Ch.1–2 Demo (proprietary demo assets)
├── templates/
│   ├── web/                # WebAssembly loader template
│   ├── android/            # Kotlin GameActivity + Billing + Gamepad bridge
│   ├── ios/                # XcodeGen Swift + StoreKit 2 + GameController bridge
│   └── macos/              # XcodeGen macOS + StoreKit 2 + GameController bridge
├── ports/
│   ├── console-core/       # Platform-neutral C++20 runtime & PCM mixer (CMake)
│   ├── nes/ snes/ megadrive/ pce/ dreamcast/ saturn/ gba/ gc/
│   ├── wii/ wiiu/ switch-homebrew/ n64/ nds/ 3ds/ pcfx/
│   ├── ps1/ ps2/ ps3/ psp/ vita/ xbox/
│   ├── dos/ pc98/ pc88/ amiga/ c64/ msx/ zxspectrum/ apple2/ x68000/
│   └── shared/sfx/         # CC0 UI click SFX used by retro packers
└── tools/
    ├── generate_oss_ui_icons.py
    └── check_oss_policy.py # Enforces OFL font pinning, zero PUA, zero plugin assets
```

---

## Quick Start

Requires Rust 1.85+ (stable).

```sh
git clone https://github.com/wawe-llc/mn-adv.git
cd mn-adv

# Run the bundled Mongolian Wind Chapters 1–2 Demo
cargo run --release -p mn-adv-engine --bin mn-adv

# Run all workspace tests
cargo test --workspace

# Check the WebAssembly target
cargo check -p mn-adv-engine --bin mn-adv --target wasm32-unknown-unknown

# Run the repository policy audit
python3 tools/check_oss_policy.py

# Export & test the platform-neutral C++20 console core
cargo run -p mn-adv-engine --bin mn_adv_console_pack -- build/console-bundle/mn_adv_bundle.json
cmake -S ports/console-core -B build/console-core-test
cmake --build build/console-core-test
./build/console-core-test/mn_adv_console_tests build/console-bundle/mn_adv_bundle.json

# Export the compact retro demo graph (see ports/README.md for all 30 pure-C ports)
cargo run -p mn-adv-engine --example export_retro -- build/retro/free-demo.json
```

### Install Prebuilt Demo (macOS / Linux)

```sh
brew install wawe-llc/tap/mn-adv
```

Linux packaging metadata for Flatpak, AUR (`PKGBUILD`), and Nixpkgs (`mn-adv.nix`) lives under [`packaging/linux/`](packaging/linux/).

### Point the Engine at Your Own Project

Set `MN_ADV_PROJECT` to any `game.toml`:

```sh
MN_ADV_PROJECT=examples/minimal/game.toml cargo run -p mn-adv-engine --bin mn-adv
```

---

## `.mnadv` Script Format

```text
; Line comments start with a semicolon
# start
guide: Welcome to mn-adv!
guide: Hello, {player_name}.
@choice "Continue" goto:.next
@choice "Say hello in Mongolian" goto:.mn
@stop

# mn
guide: ᠰᠠᠢᠨ ᠪᠠᠢᠨ᠎ᠠ ᠤᠤ᠃
@goto .next

# next
guide: Enjoy building your visual novel!
@stop
```

---

## Licensing

**Engine Code vs. Demo Assets are licensed separately:**

| Path | License |
| :--- | :--- |
| `crates/`, `templates/`, `ports/` (excl. `shared/sfx/`), `tools/`, `examples/minimal/` | **`MIT OR Apache-2.0`** ([`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE)) |
| `ports/shared/sfx/` | **CC0 1.0 Public Domain** (Kenney UI SFX, see [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md)) |
| `examples/mongolian-wind-demo/assets/ui/icons/` | **`MIT OR Apache-2.0`** (procedurally generated) |
| `examples/mongolian-wind-demo/assets/fonts/` | **SIL Open Font License 1.1** (see [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md)) |
| `examples/mongolian-wind-demo/` (story, art, audio) | **Proprietary — Copyright © 2026 WAWE LLC, All Rights Reserved** (see [`ASSETS_LICENSE.md`](examples/mongolian-wind-demo/ASSETS_LICENSE.md)) |

To create your own commercial or open-source game, start from `examples/minimal/`
and supply your own story, artwork, and audio.
