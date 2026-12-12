#!/usr/bin/env python3
"""Builds the loading screen's pictures and the iOS launch screens from the two planet images in
assets/ui/loading-backdrop/ (landscape.png and portrait.png, no blur).

Writes content/ui/loading_backdrop_{landscape,portrait}.png (what the game draws while it loads and
fades out of) and web/splash/*.jpg (the apple-touch-startup-image files) and the links to them in web/index.html,
between its splash:start and splash:end comments.
Run from lib/:  python3 scripts/build-loading-backdrop.py
"""
from pathlib import Path

from PIL import Image, ImageOps

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "assets/ui/loading-backdrop"
CONTENT = ROOT / "content/ui"
SPLASH = ROOT / "web/splash"

# What the game loads: enough for a phone, small enough to ship with the rest of the download.
LANDSCAPE = (1280, 720)
PORTRAIT = (720, 1280)

# iPhone screens: (css width, css height, device pixel ratio), as the portrait media query says it.
IPHONES = [
    (440, 956, 3),
    (402, 874, 3),
    (430, 932, 3),
    (393, 852, 3),
    (428, 926, 3),
    (390, 844, 3),
    (414, 896, 3),
    (375, 812, 3),
    (414, 896, 2),
    (414, 736, 3),
    (375, 667, 2),
]


# The lines of web/index.html this script rewrites.
START = "<!-- splash:start -->"
END = "<!-- splash:end -->"


def fitted(image: Image.Image, size: tuple[int, int]) -> Image.Image:
    return ImageOps.fit(image, size, Image.LANCZOS)


def main() -> None:
    landscape = Image.open(SOURCE / "landscape.png").convert("RGB")
    portrait = Image.open(SOURCE / "portrait.png").convert("RGB")
    CONTENT.mkdir(parents=True, exist_ok=True)
    SPLASH.mkdir(parents=True, exist_ok=True)
    for name, image, size in [("landscape", landscape, LANDSCAPE), ("portrait", portrait, PORTRAIT)]:
        out = CONTENT / f"loading_backdrop_{name}.png"
        # Full colour: a palette posterises the clay's soft blues.
        fitted(image, size).save(out, optimize=True)
        print(f"{out.relative_to(ROOT)}: {out.stat().st_size // 1024} KB")

    links = []
    for width, height, ratio in IPHONES:
        for orientation, source in [("portrait", portrait), ("landscape", landscape)]:
            w, h = (width, height) if orientation == "portrait" else (height, width)
            name = f"iphone-{width}x{height}@{ratio}-{orientation}.jpg"
            fitted(source, (w * ratio, h * ratio)).save(SPLASH / name, quality=78, optimize=True, progressive=True)
            media = (
                f"(device-width: {width}px) and (device-height: {height}px) and "
                f"(-webkit-device-pixel-ratio: {ratio}) and (orientation: {orientation})"
            )
            links.append(f'    <link rel="apple-touch-startup-image" href="splash/{name}" media="{media}" />')
    page = ROOT / "web/index.html"
    text = page.read_text()
    head, rest = text.split(START, 1)
    _, tail = rest.split(END, 1)
    page.write_text(head + START + "\n" + "\n".join(links) + "\n    " + END + tail)
    total = sum(path.stat().st_size for path in SPLASH.glob("*.jpg"))
    print(f"web/splash: {len(links)} images, {total // 1024} KB")


if __name__ == "__main__":
    main()
