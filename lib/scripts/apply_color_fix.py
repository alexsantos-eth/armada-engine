#!/usr/bin/env python3
"""
Downloads miniquad's mq_js_bundle.js and patches it to force colorSpace: "srgb" when it
creates the WebGL/WebGL2 context.

Without it, macOS (Retina / P3 displays) stretches the framebuffer's sRGB values to a wider
gamut, and the web version looks dull or washed out next to the native one.

It also turns the canvas antialias off except in /space: the scene arrives already drawn in a texture, so
in the game it only cost memory and GPU time on phones (the native build does not use it either).

Usage:
    python3 lib/scripts/apply_color_fix.py

The script is idempotent: a bundle that already has the patch is left alone.
"""

from pathlib import Path
import sys
import urllib.request

BUNDLE_URL = "https://not-fl3.github.io/miniquad-samples/mq_js_bundle.js"
WEB_DIR = Path(__file__).resolve().parent.parent / "web"
BUNDLE_PATH = WEB_DIR / "mq_js_bundle.js"

# Attributes injected in both contexts.
ATTRS = (
    '{alpha:false,antialias:location.pathname.startsWith("/space"),'
    'premultipliedAlpha:false,colorSpace:"srgb"}'
)

OLD_WEBGL1 = 'gl=canvas.getContext("webgl");'
NEW_WEBGL1 = f'gl=canvas.getContext("webgl",{ATTRS});'

OLD_WEBGL2 = 'gl=canvas.getContext("webgl2");'
NEW_WEBGL2 = f'gl=canvas.getContext("webgl2",{ATTRS});'


def download() -> str:
    with urllib.request.urlopen(BUNDLE_URL, timeout=30) as resp:
        return resp.read().decode("utf-8")


def is_patched(text: str) -> bool:
    return f'colorSpace:"srgb"' in text or 'colorSpace: "srgb"' in text


def patch(text: str) -> str:
    if is_patched(text):
        return text

    original = text
    text = text.replace(OLD_WEBGL1, NEW_WEBGL1)
    text = text.replace(OLD_WEBGL2, NEW_WEBGL2)

    if text == original:
        raise RuntimeError("The getContext pattern to patch was not found.")
    return text


def main() -> None:
    WEB_DIR.mkdir(parents=True, exist_ok=True)

    print(f"Downloading {BUNDLE_URL} ...")
    text = download()

    if is_patched(text):
        print("The bundle already has the colorSpace:srgb patch. Nothing to do.")
        return

    patched = patch(text)
    BUNDLE_PATH.write_text(patched, encoding="utf-8")
    print(f"Patch applied and saved to {BUNDLE_PATH}")


if __name__ == "__main__":
    try:
        main()
    except Exception as exc:
        print(f"Error: {exc}", file=sys.stderr)
        sys.exit(1)
