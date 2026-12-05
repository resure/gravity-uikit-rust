#!/usr/bin/env python3
"""Build a labelled contact sheet from gallery screenshots.

Usage:
    python3 scripts/contact_sheet.py OUT.png COLS TITLE=PATH [TITLE=PATH ...]

Each `PATH` is scaled down to a thumbnail that fits the grid; captions are drawn above.
"""

from __future__ import annotations

import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

BACKGROUND = (238, 238, 238)
CELL_BG = (255, 255, 255)
TEXT = (40, 40, 40)
MARGIN = 16
GAP = 14
CAPTION = 26
MAX_CELL_W = 560
MAX_CELL_H = 420


def font(size: int) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    for candidate in (
        "/System/Library/Fonts/Helvetica.ttc",
        "/System/Library/Fonts/SFNS.ttf",
        "/System/Library/Fonts/Supplemental/Arial.ttf",
    ):
        if Path(candidate).exists():
            try:
                return ImageFont.truetype(candidate, size)
            except OSError:
                continue
    try:
        return ImageFont.load_default(size=size)
    except TypeError:
        return ImageFont.load_default()


def thumbnail(path: Path) -> Image.Image:
    image = Image.open(path).convert("RGB")
    scale = min(MAX_CELL_W / image.width, MAX_CELL_H / image.height, 1.0)
    return image.resize((max(1, int(image.width * scale)), max(1, int(image.height * scale))), Image.LANCZOS)


def main() -> int:
    if len(sys.argv) < 4:
        print(__doc__)
        return 2
    out = Path(sys.argv[1])
    columns = int(sys.argv[2])
    entries = []
    for argument in sys.argv[3:]:
        title, _, path = argument.partition("=")
        file = Path(path)
        if not file.exists():
            print(f"missing: {file}", file=sys.stderr)
            continue
        entries.append((title, thumbnail(file)))
    if not entries:
        print("nothing to draw", file=sys.stderr)
        return 1

    cell_w = max(image.width for _, image in entries) + GAP
    cell_h = max(image.height for _, image in entries) + CAPTION + GAP
    rows = (len(entries) + columns - 1) // columns
    width = MARGIN * 2 + cell_w * columns
    height = MARGIN * 2 + cell_h * rows
    canvas = Image.new("RGB", (width, height), BACKGROUND)
    draw = ImageDraw.Draw(canvas)
    caption_font = font(18)

    for index, (title, image) in enumerate(entries):
        column = index % columns
        row = index // columns
        x = MARGIN + column * cell_w
        y = MARGIN + row * cell_h
        draw.text((x, y), title, fill=TEXT, font=caption_font)
        # Draw a thin border around the thumbnail.
        draw.rectangle(
            [x - 1, y + CAPTION - 1, x + MAX_CELL_W + 1, y + CAPTION + MAX_CELL_H + 1],
            outline=(200, 200, 200),
        )
        canvas.paste(image, (x, y + CAPTION))
        draw.rectangle(
            [x - 1, y + CAPTION - 1, x + image.width, y + CAPTION + image.height],
            outline=(205, 205, 205),
        )
    canvas.save(out)
    print(f"wrote {out} ({width}x{height}, {len(entries)} tiles)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
