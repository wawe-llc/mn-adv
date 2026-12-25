# mn-adv

[English](README.md) | **日本語** | [简体中文](README.zh-CN.md) | [Монгол / ᠮᠣᠩᠭᠣᠯ](README.mn.md)

**Rust & Bevy 0.18 製のモンゴル発クロスプラットフォーム対応ビジュアルノベル／ADV エンジンです。**

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)

**mn-adv** は、デスクトップ・Web・モバイル向けに商用多言語ビジュアルノベルを制作・配信する過程から生まれました。**標準 Unicode 縦書きモンゴル文字組版**（HarfRust + tiny-skia による上から下・左から右の列組版）、**独自 SDK 不要の 2D メッシュアバター**（`bevy_mesh_avatar`）、**ゲームパッド／携帯機対応**、および**データ駆動の `.mnadv` スクリプト**を単一の Rust + Bevy ワークスペースに統合しています。

---

## スクリーンショット

| | |
| :---: | :---: |
| ![タイトル画面（英語 UI・草原書道エフェクト）](examples/mongolian-wind-demo/screenshots/title-en.jpg)<br><sub>タイトル画面（英語 UI・草原書道エフェクト）</sub> | ![英語 UI プレイ画面・実績通知](examples/mongolian-wind-demo/screenshots/dialogue-en.jpg)<br><sub>英語 UI プレイ画面・実績通知</sub> |
| ![日本語ローカライズ（崇正学堂）](examples/mongolian-wind-demo/screenshots/dialogue-ja.jpg)<br><sub>日本語ローカライズ（崇正学堂）</sub> | ![中国語分岐選択肢・ADV ツールバー](examples/mongolian-wind-demo/screenshots/choices-zh.jpg)<br><sub>中国語分岐選択肢・ADV ツールバー</sub> |
| ![標準 Unicode 伝統縦書きモンゴル文字](examples/mongolian-wind-demo/screenshots/dialogue-mn-mong.jpg)<br><sub>標準 Unicode 伝統縦書きモンゴル文字 (`mn-Mong`)</sub> | ![内蔵歴史用語集（Tips）](examples/mongolian-wind-demo/screenshots/tips-en.jpg)<br><sub>内蔵歴史用語集（Tips）</sub> |

<sub>同梱の『モンゴルの風 ― 崇正学堂編 ―』体験版（第 1〜2 話）の実機スクリーンショットです（[`examples/mongolian-wind-demo/`](examples/mongolian-wind-demo/)、権利表記は [`ASSETS_LICENSE.md`](examples/mongolian-wind-demo/ASSETS_LICENSE.md) をご覧ください）。</sub>

---

## 主な特徴

- **マルチプラットフォーム対応**：デスクトップ（Windows / macOS / Linux / Steam Deck）、WebAssembly、Android、iOS のテンプレートを [`templates/`](templates/) に同梱。
- **標準 Unicode 伝統縦書きモンゴル文字組版**：`harfrust`、`ttf-parser`、`tiny-skia` により、レガシー PUA フォントに依存せず Unicode モンゴル文字（`U+1800–U+18AF`）を縦書きシェイピング・折り返し描画。
- **ネイティブ 2D メッシュアバター (`bevy_mesh_avatar`)**：ボーン変形、物理揺れ、まばたき、仮名ベースのリップシンクを Bevy 0.18 上で直接実行。プロプライエタリ SDK や WebView は不要。
- **宣言型 `.mnadv` スクリプト (`mn-adv-script`)**：ラベル、コマンド、選択肢、変数、式評価、多言語オーバーライドを備えたシンプルなプレーンテキスト形式。
- **7 言語 UI・ローカライズ**：英語、日本語、簡体字中国語、繁体字中国語、ロシア語、伝統モンゴル文字、キリル文字モンゴル語。
- **ADV 標準機能一式**：オート再生、スキップ（既読／全て）、ロールバック付きバックログ、手動／クイックセーブ、CG／音楽ギャラリー、用語集（Tips）、実績、コントローラー操作。
- **暗号化アセットコンテナ（任意、`mn-adv-asset-pack`）**：AES-256-GCM + zlib インデックス付きアーカイブリーダー。
- **C++20 コンソールコア＆30 種の純 C コンソール・レトロ PC 移植 (`ports/`)**：独自コンソール統合向け C++20 コア（`console-core/`）に加え、**NES / SNES / Mega Drive / PC Engine / Dreamcast / Saturn / GBA / GameCube / Wii / Wii U / Switch (libnx) / N64 / NDS / 3DS / PC-FX / PS1 / PS2 / PS3 (PSL1GHT) / PSP / PS Vita / Original Xbox (nxdk) / MS-DOS / PC-9801 / PC-8801 / Amiga / C64 / MSX2 / ZX Spectrum / Apple IIe / Sharp X68000** 向けオープン SDK 純 C ランタイムおよびオフラインパッカーを収録（全 30 機種体験版末尾グラフィカル QR コード対応）。

---

## ワークスペース構成

```text
mn-adv/
├── crates/
│   ├── mn-adv-script/      # 単体 .mnadv パーサー・式評価器
│   ├── mn-adv-asset-pack/  # 任意 AES-256-GCM + zlib アセットコンテナ
│   ├── bevy_mesh_avatar/   # 単体 Bevy 0.18 2D メッシュアバターレンダラー
│   └── mn-adv-engine/      # データ駆動 Bevy ADV ランタイム・UI・各プラットフォーム橋渡し
├── examples/
│   ├── minimal/            # 最小スタータープロジェクト（15 KB 未満）
│   └── mongolian-wind-demo/# 『モンゴルの風』第1〜2話体験版（商用体験版アセット）
├── templates/
│   ├── web/                # WebAssembly ローダーテンプレート
│   ├── android/            # Kotlin GameActivity + Billing + Gamepad 橋渡し
│   ├── ios/                # XcodeGen Swift + StoreKit 2 + GameController 橋渡し
│   └── macos/              # XcodeGen macOS + StoreKit 2 + GameController 橋渡し
├── ports/
│   ├── console-core/       # プラットフォーム非依存 C++20 ランタイム・PCM ミキサー（CMake）
│   ├── nes/ snes/ megadrive/ pce/ dreamcast/ saturn/ gba/ gc/
│   ├── wii/ wiiu/ switch-homebrew/ n64/ nds/ 3ds/ pcfx/
│   ├── ps1/ ps2/ ps3/ psp/ vita/ xbox/
│   ├── dos/ pc98/ pc88/ amiga/ c64/ msx/ zxspectrum/ apple2/ x68000/
│   └── shared/sfx/         # レトロパッカー用 CC0 UI クリック効果音
└── tools/
    ├── generate_oss_ui_icons.py
    └── check_oss_policy.py # OFL フォント固定・PUA 禁止・不要プラグイン混入検査
```

---

## クイックスタート

Rust 1.85+（stable）が必要です。

```sh
git clone https://github.com/wawe-llc/mn-adv.git
cd mn-adv

# 同梱の『モンゴルの風』第1〜2話体験版を起動
cargo run --release -p mn-adv-engine --bin mn-adv

# ワークスペース全体のテストを実行
cargo test --workspace

# WebAssembly ビルドチェック
cargo check -p mn-adv-engine --bin mn-adv --target wasm32-unknown-unknown

# リポジトリポリシー検査を実行
python3 tools/check_oss_policy.py

# C++20 コンソールコアのエクスポートとテスト
cargo run -p mn-adv-engine --bin mn_adv_console_pack -- build/console-bundle/mn_adv_bundle.json
cmake -S ports/console-core -B build/console-core-test
cmake --build build/console-core-test
./build/console-core-test/mn_adv_console_tests build/console-bundle/mn_adv_bundle.json

# レトロ移植向けデモデータのエクスポート（30 機種詳細は ports/README.md 参照）
cargo run -p mn-adv-engine --example export_retro -- build/retro/free-demo.json
```

### ビルド済み体験版のインストール（macOS / Linux）

```sh
brew install wawe-llc/tap/mn-adv
```

Flatpak / AUR（`PKGBUILD`）/ Nixpkgs（`mn-adv.nix`）用の Linux パッケージ定義は [`packaging/linux/`](packaging/linux/) にあります。

### 独自プロジェクトを読み込む

環境変数 `MN_ADV_PROJECT` に任意の `game.toml` を指定します：

```sh
MN_ADV_PROJECT=examples/minimal/game.toml cargo run -p mn-adv-engine --bin mn-adv
```

---

## `.mnadv` スクリプト形式

```text
; 行コメントはセミコロンで始まります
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

## ライセンス

**エンジンコードと体験版アセットのライセンスは分離されています：**

| パス | ライセンス |
| :--- | :--- |
| `crates/`, `templates/`, `ports/`（`shared/sfx/` を除く）, `tools/`, `examples/minimal/` | **`MIT OR Apache-2.0`**（[`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE)） |
| `ports/shared/sfx/` | **CC0 1.0 Public Domain**（Kenney UI SFX、[`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md) 参照） |
| `examples/mongolian-wind-demo/assets/ui/icons/` | **`MIT OR Apache-2.0`**（プロシージャル生成） |
| `examples/mongolian-wind-demo/assets/fonts/` | **SIL Open Font License 1.1**（[`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md) 参照） |
| `examples/mongolian-wind-demo/`（シナリオ・イラスト・音楽・効果音） | **プロプライエタリ — Copyright © 2026 WAWE LLC, All Rights Reserved**（[`ASSETS_LICENSE.md`](examples/mongolian-wind-demo/ASSETS_LICENSE.md) 参照） |

商用・オープンソース問わず自作ゲームを開発する場合は、`examples/minimal/` を起点として独自のシナリオ・画像・音声をご用意ください。
