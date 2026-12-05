#!/usr/bin/env python3
"""Compose a side-by-side comparison image (reference vs. our gallery).

Usage:
    python3 scripts/montage.py OUT.png LEFT.png RIGHT.png [--labels REFERENCE,OURS]

Both inputs are scaled to the same height (limited to 2000px) and placed next to each other on a
neutral background with captions, so a reviewer can compare them in one image.
"""

from __future__ import annotations

import sys

from PIL import Image, ImageDraw, ImageFont

BACKGROUND = (240, 240, 240)
TEXT = (60, 60, 60)
MARGIN = 24
GAP = 24
CAPTION_HEIGHT = 44
MAX_HEIGHT = 1800


def load(path: str, max_height: int) -> Image.Image:
    image = Image.open(path).convert("RGB")
    scale = min(1.0, max_height / image.height)
    if scale < 1.0:
        image = image.resize(
            (max(1, int(image.width * scale)), max(1, int(image.height * scale))),
            Image.LANCZOS,
        )
    return image


def main() -> int:
    if len(sys.argv) < 4:
        print(__doc__)
        return 2
    out_path = sys.argv[1]
    left_path, right_path = sys.argv[2], sys.argv[3]
    labels = ("REFERENCE (Gravity UI web)", "OURS (GPUI)")
    if "--labels" in sys.argv:
        index = sys.argv.index("--labels")
        if index + 1 < len(sys.argv):
            labels = tuple(sys.argv[index + 1].split(",", 1))

    height = min(MAX_HEIGHT, max(Image.open(left_path).height, Image.open(right_path).height))
    left = load(left_path, height)
    right = load(right_path, height)
    common_height = max(left.height, right.height)

    width = MARGIN * 2 + GAP + left.width + right.width
    canvas = Image.new("RGB", (width, common_height + MARGIN * 2 + CAPTION_HEIGHT), BACKGROUND)
    draw = ImageDraw.Draw(canvas)
    try:
        font = ImageFont.load_default(size=22)
    except TypeError:  # older Pillow
        font = ImageFont.load_default()

    draw.text((MARGIN, MARGIN), labels[0], fill=TEXT, font=font)
    draw.text((MARGIN + left.width + GAP, MARGIN), labels[1], fill=TEXT, font=font)
    top = MARGIN + CAPTION_HEIGHT
    canvas.paste(left, (MARGIN, top))
    canvas.paste(right, (MARGIN + left.width + GAP, top))
    canvas.save(out_path)
    print(f"wrote {out_path}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
