# mn-adv

[English](README.md) | [日本語](README.ja.md) | **简体中文** | [Монгол / ᠮᠣᠩᠭᠣᠯ](README.mn.md)

**源自蒙古题材商业作品的 Rust & Bevy 0.18 跨平台视觉小说 / ADV 引擎。**

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)

**mn-adv** 诞生于跨桌面、Web 与移动端的商业多语言视觉小说发行实践。它在单一 Rust + Bevy 工作区中集成了**标准 Unicode 传统竖排蒙文排版**（基于 HarfRust + tiny-skia，从上到下、从左到右分栏）、**零授权费 2D 网格动态立绘**（`bevy_mesh_avatar`）、完整**手柄 / 掌机导航支持**，以及**数据驱动的 `.mnadv` 脚本引擎**。

---

## 实机截图

| | |
| :---: | :---: |
| ![标题画面（英文 UI 与草原书法光效）](examples/mongolian-wind-demo/screenshots/title-en.jpg)<br><sub>标题画面（英文 UI 与草原书法光效）</sub> | ![英文界面实机画面与成就弹窗](examples/mongolian-wind-demo/screenshots/dialogue-en.jpg)<br><sub>英文界面实机画面与成就弹窗</sub> |
| ![日语本地化（崇正学堂教室）](examples/mongolian-wind-demo/screenshots/dialogue-ja.jpg)<br><sub>日语本地化（崇正学堂教室）</sub> | ![简体中文分支选项与 ADV 工具栏](examples/mongolian-wind-demo/screenshots/choices-zh.jpg)<br><sub>简体中文分支选项与 ADV 工具栏</sub> |
| ![标准 Unicode 传统竖排蒙文](examples/mongolian-wind-demo/screenshots/dialogue-mn-mong.jpg)<br><sub>标准 Unicode 传统竖排蒙文 (`mn-Mong`)</sub> | ![内置历史词条 / Tips 界面](examples/mongolian-wind-demo/screenshots/tips-en.jpg)<br><sub>内置历史词条 / Tips 界面</sub> |

<sub>以上截图直接采集自仓库内置的《蒙古之风：崇正学堂篇》第 1–2 话试玩版（[`examples/mongolian-wind-demo/`](examples/mongolian-wind-demo/)，素材许可详见 [`ASSETS_LICENSE.md`](examples/mongolian-wind-demo/ASSETS_LICENSE.md)）。</sub>

---

## 核心亮点

- **全平台就绪**：[`templates/`](templates/) 内置桌面端（Windows / macOS / Linux / Steam Deck）、WebAssembly、Android、iOS 打包模板。
- **原生传统竖排蒙文排版**：基于 `harfrust`、`ttf-parser` 与 `tiny-skia` 直接对标准 Unicode 蒙文（`U+1800–U+18AF`）进行塑形与竖排换行，彻底告别旧式 PUA 私有码字体。
- **原生 2D 网格立绘 (`bevy_mesh_avatar`)**：在 Bevy 0.18 内原生完成骨骼变形、物理摆动、眨眼与口型同步，无需任何商业 SDK 或 WebView。
- **声明式 `.mnadv` 脚本 (`mn-adv-script`)**：简洁纯文本语法，支持标签、命令、分支选项、变量、表达式与多语言脚本覆盖。
- **7 语言 UI 与本地化**：英语、日语、简体中文、繁体中文、俄语、传统蒙文与西里尔蒙文。
- **完整视觉小说功能**：自动播放、跳过模式（仅已读 / 全部）、带回溯的对话记录、手动与快速存档槽位、CG / 音乐画廊、词条（Tips）、成就系统与手柄导航。
- **可选加密资源包 (`mn-adv-asset-pack`)**：AES-256-GCM + zlib 索引式归档读取器。
- **C++20 主机核心与 30 款纯 C 家用机/复古电脑移植 (`ports/`)**：平台无关的 C++20 核心（`console-core/`），以及基于开源 SDK 的 **NES、SNES、Mega Drive、PC Engine、Dreamcast、Saturn、GBA、GameCube、Wii、Wii U、Switch (libnx)、N64、NDS、3DS、PC-FX、PS1、PS2、PS3 (PSL1GHT)、PSP、PS Vita、Original Xbox (nxdk)、IBM PC/MS-DOS、NEC PC-9801、NEC PC-8801、Commodore Amiga、Commodore 64、MSX2、ZX Spectrum、Apple IIe、Sharp X68000** 纯 C 运行时与离线打包器（全 30 平台均带试玩末尾图形二维码）。

---

## 工作区结构

```text
mn-adv/
├── crates/
│   ├── mn-adv-script/      # 独立 .mnadv 解析器与表达式求值器
│   ├── mn-adv-asset-pack/  # 可选 AES-256-GCM + zlib 加密资源容器
│   ├── bevy_mesh_avatar/   # 独立 Bevy 0.18 2D 网格动态立绘渲染器
│   └── mn-adv-engine/      # 数据驱动 Bevy ADV 运行时、UI 与跨平台桥接
├── examples/
│   ├── minimal/            # 最小起步示例工程（< 15 KB）
│   └── mongolian-wind-demo/# 《蒙古之风》第 1–2 话试玩版（专有演示素材）
├── templates/
│   ├── web/                # WebAssembly 加载器模板
│   ├── android/            # Kotlin GameActivity + Billing + Gamepad 桥接
│   ├── ios/                # XcodeGen Swift + StoreKit 2 + GameController 桥接
│   └── macos/              # XcodeGen macOS + StoreKit 2 + GameController 桥接
├── ports/
│   ├── console-core/       # 平台无关 C++20 运行时与 PCM 混音器（CMake）
│   ├── nes/ snes/ megadrive/ pce/ dreamcast/ saturn/ gba/ gc/
│   ├── wii/ wiiu/ switch-homebrew/ n64/ nds/ 3ds/ pcfx/
│   ├── ps1/ ps2/ ps3/ psp/ vita/ xbox/
│   ├── dos/ pc98/ pc88/ amiga/ c64/ msx/ zxspectrum/ apple2/ x68000/
│   └── shared/sfx/         # 复古打包器共用的 CC0 点击音效
└── tools/
    ├── generate_oss_ui_icons.py
    └── check_oss_policy.py # 强制校验固定 OFL 字体、零 PUA、零违规插件引用
```

---

## 快速开始

需要 Rust 1.85+（stable）。

```sh
git clone https://github.com/wawe-llc/mn-adv.git
cd mn-adv

# 运行内置的《蒙古之风》第 1–2 话试玩版
cargo run --release -p mn-adv-engine --bin mn-adv

# 运行工作区全部测试
cargo test --workspace

# 检查 WebAssembly 目标
cargo check -p mn-adv-engine --bin mn-adv --target wasm32-unknown-unknown

# 运行仓库开源合规审计
python3 tools/check_oss_policy.py

# 导出并测试平台无关 C++20 主机核心
cargo run -p mn-adv-engine --bin mn_adv_console_pack -- build/console-bundle/mn_adv_bundle.json
cmake -S ports/console-core -B build/console-core-test
cmake --build build/console-core-test
./build/console-core-test/mn_adv_console_tests build/console-bundle/mn_adv_bundle.json

# 导出紧凑型复古演示图（30 个纯 C 端口详情见 ports/README.md）
cargo run -p mn-adv-engine --example export_retro -- build/retro/free-demo.json
```

### 安装预编译试玩版（macOS / Linux）

```sh
brew install wawe-llc/tap/mn-adv
```

Flatpak、AUR（`PKGBUILD`）与 Nixpkgs（`mn-adv.nix`）的 Linux 打包元数据位于 [`packaging/linux/`](packaging/linux/)。

### 指向你自己的游戏工程

通过环境变量 `MN_ADV_PROJECT` 指定任意 `game.toml`：

```sh
MN_ADV_PROJECT=examples/minimal/game.toml cargo run -p mn-adv-engine --bin mn-adv
```

---

## `.mnadv` 脚本格式

```text
; 行注释以分号开头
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

## 许可协议

**引擎代码与试玩版素材采用分离许可：**

| 路径 | 许可协议 |
| :--- | :--- |
| `crates/`、`templates/`、`ports/`（不含 `shared/sfx/`）、`tools/`、`examples/minimal/` | **`MIT OR Apache-2.0`**（[`LICENSE-MIT`](LICENSE-MIT)、[`LICENSE-APACHE`](LICENSE-APACHE)） |
| `ports/shared/sfx/` | **CC0 1.0 Public Domain**（Kenney UI SFX，详见 [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md)） |
| `examples/mongolian-wind-demo/assets/ui/icons/` | **`MIT OR Apache-2.0`**（程序生成） |
| `examples/mongolian-wind-demo/assets/fonts/` | **SIL Open Font License 1.1**（详见 [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md)） |
| `examples/mongolian-wind-demo/`（剧本、美术、音频） | **专有版权 — Copyright © 2026 WAWE LLC, All Rights Reserved**（详见 [`ASSETS_LICENSE.md`](examples/mongolian-wind-demo/ASSETS_LICENSE.md)） |

如需制作自己的商业或开源游戏，请以 `examples/minimal/` 为起点并替换为你自己的剧本、美术与音频素材。
