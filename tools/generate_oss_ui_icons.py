"""Generate 13 original MIT/Apache-2.0 UI icons for mn-adv.

Replaces all third-party editor plugin textures with crisp, minimal vector-style
icons drawn procedurally with Pillow. No external artwork is read or copied.
"""
from __future__ import annotations

import math
from pathlib import Path
from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parents[1] / "examples/mongolian-wind-demo/assets/ui/icons"
BLUE = (30, 80, 150, 255)
GOLD = (228, 184, 96, 255)
WHITE = (244, 246, 250, 255)
MUTED = (180, 195, 218, 255)
TRANSPARENT = (0, 0, 0, 0)


def make_pattern_bg() -> None:
    size = 64
    img = Image.new("RGBA", (size, size), (24, 30, 42, 255))
    d = ImageDraw.Draw(img)
    step = 16
    for y in range(0, size, step):
        for x in range(0, size, step):
            d.polygon(
                [(x + 8, y + 1), (x + 15, y + 8), (x + 8, y + 15), (x + 1, y + 8)],
                outline=(44, 56, 76, 120),
            )
            d.ellipse((x + 7, y + 7, x + 9, y + 9), fill=(58, 72, 96, 120))
    img.save(OUT / "pattern_bg.png")


def make_waiting_input() -> None:
    s = 128
    img = Image.new("RGBA", (s, s), TRANSPARENT)
    d = ImageDraw.Draw(img)
    d.polygon([(64, 18), (110, 64), (64, 110), (18, 64)], fill=(255, 255, 255, 36), outline=GOLD, width=6)
    d.polygon([(64, 42), (90, 68), (64, 94), (38, 68)], fill=GOLD)
    img.resize((64, 64), Image.Resampling.LANCZOS).save(OUT / "waiting_input.png")


def make_rollback(name: str, color: tuple[int, int, int, int]) -> None:
    s = 128
    img = Image.new("RGBA", (s, s), TRANSPARENT)
    d = ImageDraw.Draw(img)
    d.arc((20, 20, 108, 108), start=35, end=315, fill=color, width=10)
    # Arrowhead at ~315 degrees (upper-right area pointing back counter-clockwise)
    d.polygon([(78, 14), (104, 38), (68, 44)], fill=color)
    # Clock hands
    d.line((64, 64, 64, 38), fill=color, width=8)
    d.line((64, 64, 84, 76), fill=color, width=8)
    img.resize((64, 64), Image.Resampling.LANCZOS).save(OUT / name)


def make_loading_indicator() -> None:
    s = 128
    img = Image.new("RGBA", (s, s), TRANSPARENT)
    d = ImageDraw.Draw(img)
    d.arc((16, 16, 112, 112), start=0, end=270, fill=WHITE, width=10)
    d.ellipse((100, 56, 116, 72), fill=WHITE)
    img.resize((64, 64), Image.Resampling.LANCZOS).save(OUT / "loading_indicator.png")


def make_save_slot_empty() -> None:
    w, h = 480, 270
    img = Image.new("RGBA", (w, h), (232, 236, 244, 255))
    d = ImageDraw.Draw(img)
    d.rectangle((8, 8, w - 9, h - 9), outline=(145, 168, 202, 200), width=4)
    d.rectangle((18, 18, w - 19, h - 19), outline=(182, 198, 222, 180), width=2)
    cx, cy = w // 2, h // 2
    d.polygon([(cx, cy - 28), (cx + 28, cy), (cx, cy + 28), (cx - 28, cy)], outline=(120, 148, 188, 180), width=4)
    d.line((cx - 10, cy, cx + 10, cy), fill=(120, 148, 188, 180), width=4)
    d.line((cx, cy - 10, cx, cy + 10), fill=(120, 148, 188, 180), width=4)
    img.save(OUT / "save_slot_empty.png")


def make_circle_stroke() -> None:
    s = 128
    img = Image.new("RGBA", (s, s), TRANSPARENT)
    d = ImageDraw.Draw(img)
    d.ellipse((8, 8, s - 9, s - 9), outline=WHITE, width=8)
    img.resize((64, 64), Image.Resampling.LANCZOS).save(OUT / "circle_stroke.png")


def make_album_placeholder() -> None:
    s = 256
    img = Image.new("RGBA", (s, s), (22, 42, 74, 255))
    d = ImageDraw.Draw(img)
    for r in range(28, 118, 20):
        d.ellipse((s // 2 - r, s // 2 - r, s // 2 + r, s // 2 + r), outline=(66, 108, 164, 150), width=3)
    d.ellipse((s // 2 - 22, s // 2 - 22, s // 2 + 22, s // 2 + 22), fill=GOLD)
    d.ellipse((s // 2 - 6, s // 2 - 6, s // 2 + 6, s // 2 + 6), fill=(22, 42, 74, 255))
    img.save(OUT / "album_placeholder.png")


def make_play() -> None:
    s = 128
    img = Image.new("RGBA", (s, s), TRANSPARENT)
    d = ImageDraw.Draw(img)
    d.polygon([(38, 22), (104, 64), (38, 106)], fill=WHITE)
    img.resize((64, 64), Image.Resampling.LANCZOS).save(OUT / "play.png")


def make_pause() -> None:
    s = 128
    img = Image.new("RGBA", (s, s), TRANSPARENT)
    d = ImageDraw.Draw(img)
    d.rounded_rectangle((32, 24, 54, 104), radius=6, fill=WHITE)
    d.rounded_rectangle((74, 24, 96, 104), radius=6, fill=WHITE)
    img.resize((64, 64), Image.Resampling.LANCZOS).save(OUT / "pause.png")


def make_next() -> None:
    s = 128
    img = Image.new("RGBA", (s, s), TRANSPARENT)
    d = ImageDraw.Draw(img)
    d.polygon([(26, 26), (80, 64), (26, 102)], fill=WHITE)
    d.rounded_rectangle((88, 26, 104, 102), radius=4, fill=WHITE)
    img.resize((64, 64), Image.Resampling.LANCZOS).save(OUT / "next.png")


def make_shuffle() -> None:
    s = 128
    img = Image.new("RGBA", (s, s), TRANSPARENT)
    d = ImageDraw.Draw(img)
    d.line([(20, 38), (46, 38), (80, 90), (102, 90)], fill=WHITE, width=9, joint="curve")
    d.line([(20, 90), (46, 90), (80, 38), (102, 38)], fill=WHITE, width=9, joint="curve")
    d.polygon([(96, 24), (114, 38), (96, 52)], fill=WHITE)
    d.polygon([(96, 76), (114, 90), (96, 104)], fill=WHITE)
    img.resize((64, 64), Image.Resampling.LANCZOS).save(OUT / "shuffle.png")


def make_replay() -> None:
    s = 128
    img = Image.new("RGBA", (s, s), TRANSPARENT)
    d = ImageDraw.Draw(img)
    d.arc((22, 22, 106, 106), start=25, end=310, fill=WHITE, width=10)
    d.polygon([(78, 14), (104, 38), (70, 44)], fill=WHITE)
    img.resize((64, 64), Image.Resampling.LANCZOS).save(OUT / "replay.png")


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    make_pattern_bg()
    make_waiting_input()
    make_rollback("rollback.png", BLUE)
    make_rollback("backlog_rollback.png", MUTED)
    make_loading_indicator()
    make_save_slot_empty()
    make_circle_stroke()
    make_album_placeholder()
    make_play()
    make_pause()
    make_next()
    make_shuffle()
    make_replay()
    files = sorted(OUT.glob("*.png"))
    assert len(files) == 13, f"expected 13 icons, got {len(files)}"
    print(f"Generated {len(files)} original UI icons in {OUT}")


if __name__ == "__main__":
    main()
