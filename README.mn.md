# mn-adv

[English](README.md) | [日本語](README.ja.md) | [简体中文](README.zh-CN.md) | **Монгол / ᠮᠣᠩᠭᠣᠯ**

> **ᠮᠣᠩᠭᠣᠯ ᠲᠣᠪᠴᠢ ᠲᠠᠨᠢᠯᠴᠠᠭᠤᠯᠭ᠎ᠠ**：Rust ᠪᠠ Bevy 0.18 ᠳᠡᠭᠡᠷ᠎ᠡ ᠪᠦᠲᠦᠭᠡᠭᠰᠡᠨ ᠣᠯᠠᠨ ᠲᠠᠪᠴᠠᠩᠲᠤ ᠬᠠᠷᠠᠭᠠᠨ ᠤ ᠲᠤᠭᠤᠵᠢ / ADV ᠬᠥᠳᠡᠯᠭᠡᠭᠦᠷ᠃ ᠰᠲ᠋ᠠᠨᠳᠠᠷᠲ Unicode ᠪᠣᠰᠣᠭ᠎ᠠ ᠮᠣᠩᠭᠣᠯ ᠪᠢᠴᠢᠭ᠌ ᠂ SDK ᠦᠭᠡᠢ 2D ᠲᠣᠣᠷ ᠳᠦᠷᠢ (`bevy_mesh_avatar`) ᠂ ᠲᠣᠭᠯᠠᠭᠠᠮ ᠤᠨ ᠭᠠᠷ ᠤᠳᠢᠷᠳᠠᠭᠴᠢ ᠪᠠ Web/Android/iOS/macOS ᠵᠠᠭᠪᠠᠷ ᠤᠳ ᠢ ᠪᠠᠭᠲᠠᠭᠠᠨ᠎ᠠ᠃

**Rust ба Bevy 0.18 дээр бүтээсэн, Монгол гаралтай олон талт визуал новелл / ADV хөдөлгүүр.**

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)

**mn-adv** нь ширээний компьютер, вэб, гар утсан дээр олон хэлтэй арилжааны визуал новелл бүтээн гаргах туршлагаас төрсөн. Нэгдсэн Rust + Bevy ажлын орон зайд **стандарт Unicode босоо монгол бичгийн өрөлт** (HarfRust + tiny-skia ашиглан дээрээс доош, зүүнээс баруун тийш баганалан зурна), **тусдаа SDK шаардлагагүй 2D тор хөдөлгөөнт дүр** (`bevy_mesh_avatar`), **удирдлагын бүрэн дэмжлэг**, **`.mnadv` өгөгдөлд суурилсан скрипт**-ийг нэгтгэсэн болно.

---

## Дэлгэцийн зургууд

| | |
| :---: | :---: |
| ![Эхлэл дэлгэц — Англи UI ба тал нутгийн бийрийн бичиг](examples/mongolian-wind-demo/screenshots/title-en.jpg)<br><sub>Эхлэл дэлгэц (Англи UI ба бийрийн гэрэлтэлт)</sub> | ![Англи хэл дээрх яриа ба амжилтын мэдэгдэл](examples/mongolian-wind-demo/screenshots/dialogue-en.jpg)<br><sub>Англи хэл дээрх яриа ба амжилтын мэдэгдэл</sub> |
| ![Япон хэлний орчуулга — Чунжэн академи](examples/mongolian-wind-demo/screenshots/dialogue-ja.jpg)<br><sub>Япон хэлний орчуулга (Чунжэн академи)</sub> | ![Хятад хэлний сонголт ба ADV хэрэгслийн самбар](examples/mongolian-wind-demo/screenshots/choices-zh.jpg)<br><sub>Хятад хэлний сонголт ба ADV хэрэгслийн самбар</sub> |
| ![Стандарт Unicode босоо монгол бичиг](examples/mongolian-wind-demo/screenshots/dialogue-mn-mong.jpg)<br><sub>Стандарт Unicode босоо монгол бичиг (`mn-Mong`)</sub> | ![Түүхэн тайлбар толь / Tips](examples/mongolian-wind-demo/screenshots/tips-en.jpg)<br><sub>Түүхэн тайлбар толь / Tips</sub> |

<sub>Эдгээр зургийг хавсаргасан *Монголын салхи: Чунжэн академи* 1–2-р бүлгийн туршилтын хувилбараас шууд авсан болно ([`examples/mongolian-wind-demo/`](examples/mongolian-wind-demo/), лицензийн мэдээллийг [`ASSETS_LICENSE.md`](examples/mongolian-wind-demo/ASSETS_LICENSE.md) файлаас үзнэ үү).</sub>

---

## Онцлогууд

- **Олон тавцангийн бэлэн загвар**: Десктоп (Windows / macOS / Linux / Steam Deck), WebAssembly, Android, iOS загваруудыг [`templates/`](templates/) дотор агуулна.
- **Уугуул босоо монгол бичгийн өрөлт**: `harfrust`, `ttf-parser`, `tiny-skia` ашиглан хуучин PUA фонтгүйгээр Unicode монгол бичгийг (`U+1800–U+18AF`) босоо чиглэлд хэлбэржүүлэн мөр шилжүүлнэ.
- **Уугуул 2D тор дүр (`bevy_mesh_avatar`)**: Ясны хэлбэржилт, физик хөдөлгөөн, нүд анивчих, амны хөдөлгөөнийг Bevy 0.18 дотор шууд гүйцэтгэнэ — арилжааны SDK эсвэл WebView шаардлагагүй.
- **Энгийн `.mnadv` скрипт (`mn-adv-script`)**: Шошго, команд, сонголт, хувьсагч, илэрхийлэл болон олон хэлний орлуулалтыг дэмжинэ.
- **7 хэлний UI ба орчуулга**: Англи, Япон, Хялбаршуулсан хятад, Уламжлалт хятад, Орос, Уламжлалт монгол бичиг, Кирилл монгол хэл.
- **Визуал новеллийн иж бүрэн хэрэгсэл**: Автомат унших, алгасах горим, буцаан үзэх боломжтой ярианы түүх, гар ба түргэн хадгалалт, CG/хөгжмийн галерей, тайлбар толь (Tips), амжилт, геймпад удирдлага.
- **Шифрлэгдсэн нөөцийн сав (`mn-adv-asset-pack`, сонголттой)**: AES-256-GCM + zlib индексжүүлсэн архив уншигч.
- **C++20 консол цөм ба 30 цэвэр C консол/ретро компьютер порт (`ports/`)**: Тавцангаас үл хамаарах C++20 цөм (`console-core/`) болон **NES, SNES, Mega Drive, PC Engine, Dreamcast, Saturn, GBA, GameCube, Wii, Wii U, Switch (libnx), N64, NDS, 3DS, PC-FX, PS1, PS2, PS3 (PSL1GHT), PSP, PS Vita, Original Xbox (nxdk), MS-DOS, PC-9801, PC-8801, Amiga, C64, MSX2, ZX Spectrum, Apple IIe, Sharp X68000** (бүгд QR кодтой) нээлттэй SDK C хувилбар, офлайн баглагчид.

---

## Бүтэц

```text
mn-adv/
├── crates/
│   ├── mn-adv-script/      # Бие даасан .mnadv задлагч ба илэрхийлэл тооцоологч
│   ├── mn-adv-asset-pack/  # Сонголттой AES-256-GCM + zlib нөөцийн сав
│   ├── bevy_mesh_avatar/   # Бие даасан Bevy 0.18 2D тор дүр зурагч
│   └── mn-adv-engine/      # Өгөгдөлд суурилсан Bevy ADV цөм, UI ба гүүрүүд
├── examples/
│   ├── minimal/            # Жижиг эхлэлийн төсөл (< 15 KB)
│   └── mongolian-wind-demo/# «Монголын салхи» 1–2-р бүлгийн туршилтын хувилбар
├── templates/
│   ├── web/                # WebAssembly ачаалагчийн загвар
│   ├── android/            # Kotlin GameActivity + Billing + Gamepad гүүр
│   ├── ios/                # XcodeGen Swift + StoreKit 2 + GameController гүүр
│   └── macos/              # XcodeGen macOS + StoreKit 2 + GameController гүүр
├── ports/
│   ├── console-core/       # Тавцангаас үл хамаарах C++20 цөм ба PCM холигч (CMake)
│   ├── nes/ snes/ megadrive/ pce/ dreamcast/ saturn/ gba/ gc/
│   ├── wii/ wiiu/ switch-homebrew/ n64/ nds/ 3ds/ pcfx/
│   ├── ps1/ ps2/ ps3/ psp/ vita/ xbox/
│   ├── dos/ pc98/ pc88/ amiga/ c64/ msx/ zxspectrum/ apple2/ x68000/
│   └── shared/sfx/         # Ретро баглагчдын ашиглах CC0 дууны эффект
└── tools/
    ├── generate_oss_ui_icons.py
    └── check_oss_policy.py # OFL фонт, 0 PUA, 0 хориглосон ишлэл шалгагч
```

---

## Шуурхай эхлүүлэх

Rust 1.85+ (stable) шаардлагатай.

```sh
git clone https://github.com/wawe-llc/mn-adv.git
cd mn-adv

# Хавсаргасан «Монголын салхи» 1–2-р бүлгийн туршилтын хувилбарыг ажиллуулах
cargo run --release -p mn-adv-engine --bin mn-adv

# Бүх тестүүдийг ажиллуулах
cargo test --workspace

# WebAssembly зорилтот бүтцийг шалгах
cargo check -p mn-adv-engine --bin mn-adv --target wasm32-unknown-unknown

# Нээлттэй эхийн бодлогын шалгалт хийх
python3 tools/check_oss_policy.py

# C++20 консол цөмийн өгөгдөл экспортлох ба тестлэх
cargo run -p mn-adv-engine --bin mn_adv_console_pack -- build/console-bundle/mn_adv_bundle.json
cmake -S ports/console-core -B build/console-core-test
cmake --build build/console-core-test
./build/console-core-test/mn_adv_console_tests build/console-bundle/mn_adv_bundle.json

# Ретро туршилтын өгөгдөл экспортлох (30 портын дэлгэрэнгүй: ports/README.md)
cargo run -p mn-adv-engine --example export_retro -- build/retro/free-demo.json
```

### Бэлэн туршилтын хувилбар суулгах (macOS / Linux)

```sh
brew install wawe-llc/tap/mn-adv
```

Flatpak, AUR (`PKGBUILD`), Nixpkgs (`mn-adv.nix`)-ийн Linux багцлалтын файлууд [`packaging/linux/`](packaging/linux/) хавтсанд байрлана.

### Өөрийн төслийг зааж өгөх

`MN_ADV_PROJECT` орчны хувьсагчид өөрийн `game.toml` файлын замыг заана:

```sh
MN_ADV_PROJECT=examples/minimal/game.toml cargo run -p mn-adv-engine --bin mn-adv
```

---

## `.mnadv` скрипт загвар

```text
; Тайлбар мөр цэгтэй таслалаар (;) эхэлнэ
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

## Лиценз

**Хөдөлгүүрийн код болон туршилтын хувилбарын эд хөрөнгө тусдаа лицензтэй:**

| Зам | Лиценз |
| :--- | :--- |
| `crates/`, `templates/`, `ports/` (`shared/sfx/`-ээс бусад), `tools/`, `examples/minimal/` | **`MIT OR Apache-2.0`** ([`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE)) |
| `ports/shared/sfx/` | **CC0 1.0 Public Domain** (Kenney UI SFX, [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md) үзнэ үү) |
| `examples/mongolian-wind-demo/assets/ui/icons/` | **`MIT OR Apache-2.0`** (програмаар үүсгэсэн) |
| `examples/mongolian-wind-demo/assets/fonts/` | **SIL Open Font License 1.1** ([`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md) үзнэ үү) |
| `examples/mongolian-wind-demo/` (зохиол, зураг, хөгжим) | **Өмчлөлийн — Copyright © 2026 WAWE LLC, All Rights Reserved** ([`ASSETS_LICENSE.md`](examples/mongolian-wind-demo/ASSETS_LICENSE.md) үзнэ үү) |

Өөрийн арилжааны эсвэл нээлттэй эхийн тоглоом бүтээхийн тулд `examples/minimal/` төслөөс эхэлж, өөрийн зохиол, зураг, дуу оруулна уу.
