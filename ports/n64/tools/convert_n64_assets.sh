#!/usr/bin/env bash
set -euo pipefail

export N64_INST=/n64_toolchain
export PATH="$N64_INST/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"

ASSETS="/work/build/n64/assets"
DFS="/work/build/n64/dfs"

mkdir -p "$DFS/bg" "$DFS/ch" "$DFS/bgm" "$DFS/sfx"

echo "Converting sprites (RGBA16, compressed level 1)..."
mksprite -f RGBA16 -c 1 -o "$DFS" "$ASSETS/titlebg.png"
mksprite -f RGBA16 -c 1 -o "$DFS" "$ASSETS/titlelg.png"
mksprite -f RGBA16 -c 1 -o "$DFS" "$ASSETS/steamqr.png"
mksprite -f RGBA16 -c 1 -o "$DFS/bg" "$ASSETS/bg/"*.png
mksprite -f RGBA16 -c 1 -o "$DFS/ch" "$ASSETS/ch/"*.png

echo "Converting BGM & SFX (VADPCM 22050Hz mono)..."
audioconv64 --wav-mono --wav-resample 22050 --wav-compress 1 --wav-loop true -o "$DFS/bgm" "$ASSETS/wav/"*.wav
audioconv64 --wav-mono --wav-resample 22050 --wav-compress 1 --wav-loop false -o "$DFS/sfx" "$ASSETS/sfx/"*.wav

echo "DragonFS payload size:"
du -sh "$DFS"
du -sh "$DFS/bg" "$DFS/ch" "$DFS/bgm" "$DFS/sfx"
