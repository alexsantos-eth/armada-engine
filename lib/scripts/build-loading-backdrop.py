#!/usr/bin/env python3
"""Blurs the capture of the world (assets/ui/loading-backdrop/capture.png) into the loading screen's
backdrop (content/ui/loading_backdrop.png).

The capture comes from scenes/pr-loading-backdrop.json (crop it so no HUD is left in it). Run
from lib/:  python3 scripts/build-loading-backdrop.py
"""
from pathlib import Path

from PIL import Image, ImageEnhance, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "assets/ui/loading-backdrop/capture.png"
OUT = ROOT / "content/ui/loading_backdrop.png"

# Small on purpose: a blur has no detail to keep, and the game stretches it over the screen.
WIDTH = 384
BLUR = 5
DIM = 0.62


def main() -> None:
    image = Image.open(SOURCE).convert("RGB")
    height = round(WIDTH * image.height / image.width)
    image = image.resize((WIDTH, height), Image.LANCZOS)
    image = image.filter(ImageFilter.GaussianBlur(BLUR))
    image = ImageEnhance.Brightness(image).enhance(DIM)
    OUT.parent.mkdir(parents=True, exist_ok=True)
    image.save(OUT, optimize=True)
    print(f"{OUT.relative_to(ROOT)}: {image.width}x{image.height}")


if __name__ == "__main__":
    main()
