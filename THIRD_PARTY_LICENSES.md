# Third-Party Licenses & Notices

The **mn-adv** engine source code is dual-licensed under `MIT OR Apache-2.0`
(`LICENSE-MIT`, `LICENSE-APACHE`). The bundled **Mongolian Wind Chapters 1–2
Demo** story, artwork, music, and audio assets are **NOT** open source and are
governed separately by [`examples/mongolian-wind-demo/ASSETS_LICENSE.md`](examples/mongolian-wind-demo/ASSETS_LICENSE.md).

## Bundled Fonts (SIL Open Font License 1.1)

Only three unmodified fonts are bundled with `examples/mongolian-wind-demo/`.
Each is redistributed strictly under the **SIL Open Font License, Version 1.1**
(full text in `examples/mongolian-wind-demo/assets/fonts/OFL.txt`):

| File | Font Name | Copyright / Upstream | License |
| :--- | :--- | :--- | :--- |
| `NotoSansSC-Regular.otf` | Noto Sans CJK SC | © 2014–2021 Adobe / Google Noto (`https://github.com/notofonts/noto-cjk`) | SIL OFL 1.1 |
| `LiberationSans.ttf` | Liberation Sans | © 2010 Google Corporation, © 2012 Red Hat, Inc. (`https://github.com/liberationfonts/liberation-fonts`) | SIL OFL 1.1 |
| `NotoSansMongolian-Regular.ttf` | Noto Sans Mongolian | © 2023 The Noto Project Authors (`https://github.com/notofonts/mongolian`) | SIL OFL 1.1 |

## Core Rust Dependencies

| Crate | License | Notes |
| :--- | :--- | :--- |
| `bevy` 0.18.1 | `MIT OR Apache-2.0` | Game engine & rendering |
| `harfrust` 0.4.1 | `MIT` | OpenType text shaping (used for Unicode Traditional Mongolian) |
| `ttf-parser` 0.25 | `MIT OR Apache-2.0` | Font table & glyph parsing |
| `tiny-skia` 0.11.4 | `BSD-3-Clause` | 2D CPU rasterizer for vertical Mongolian text layers |
| `serde` / `serde_json` / `toml` | `MIT OR Apache-2.0` | Configuration and save serialization |
| `aes-gcm` / `flate2` | `MIT OR Apache-2.0` | Optional encrypted asset pack crate (`mn-adv-asset-pack`) |
| `image` | `MIT OR Apache-2.0` | Image decoding in `bevy_mesh_avatar` |
| `chrono` | `MIT OR Apache-2.0` | Save timestamps |

## Simplified-to-Traditional Chinese Dictionaries (Apache-2.0)

`crates/mn-adv-engine/data/opencc/` includes dictionary files from
[OpenCC](https://github.com/BYVoid/OpenCC) under the **Apache License 2.0**
(full text in `crates/mn-adv-engine/data/opencc/LICENSE.txt`).

## Original UI Icons

The 13 icons under `examples/mongolian-wind-demo/assets/ui/icons/` are generated
procedurally by [`tools/generate_oss_ui_icons.py`](tools/generate_oss_ui_icons.py)
and released under `MIT OR Apache-2.0` along with the engine.

## Retro Port UI Sound Effects (CC0 1.0)

`ports/shared/sfx/` includes `click1.ogg` and `mouseclick1.ogg` from the
Kenney **UI SFX Set** by Kenney Vleugels (`https://kenney.nl`), dedicated to
the public domain under **Creative Commons Zero (CC0 1.0)** (full notice in
`ports/shared/sfx/LICENSE_CC0.txt`).
