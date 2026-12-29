#!/usr/bin/env python3
"""Builds the square icons of the items and the tools the UI kit shows, with their ink outline.

The sources are the BARE clay renders of lib/assets/item/<id>/bare.png (artifacts/vox/clay/vox_icons.py:
an item is the voxel piece the game drops for it, a tool its leaned model; each one drawn small in
the middle of a 1024 x 853 canvas). This script crops the icon, fits it to a transparent square and
draws the ink line around it, the same way for every icon, so an item and a tool always carry the
very same outline and changing the line never means rendering anything again:

    OUTLINE  the line's width, in pixels of a SIZE x SIZE icon (the kit's `--ac-line` is 4)
    WOBBLE   how far it strays from a true offset curve (the kit's `#ac-wobble` filter)

The icons are committed (content/ui/items/<id>.png, the one copy: the game loads them from there and the catalogue too) so build-web.sh stays free of Python; run this
again whenever an icon source or the outline changes, then `node lib/scripts/export-ui.cjs`.

`glove` is the animated hand of the guide (artifacts/vox/clay/vox_glove.py), a sheet instead of an icon.

Run from anywhere: python3 lib/scripts/build-ui-icons.py [wood stone_pickaxe glove …]   (needs Pillow, numpy)
"""

import math
import sys
import zlib
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

SIZE = 128
INK = (0x1A, 0x12, 0x0D)  # --ac-ink
OUTLINE = 4.5
WOBBLE = 0.9
WOBBLE_CELL = 11
SUPER = 2  # the line is drawn at SUPER x SIZE and shrunk, to keep its edge smooth
SHADOW = (5, 7)  # the kit's hard ink drop shadow (`--ac-icon-shadow`: 2px 3px at the ~46px the HUD shows), in icon pixels
# The icons the HUD shows very small take a wider line, so it is as thick on screen as the others'.
SMALL = {"ail_burn": 13, "ail_venom": 13, "ail_daze": 13, "alert": 8, "sun": 8, "moon": 8, "pin": 9}

# The midday sun of the game (`DAY` in crates/iso/src/lighting/phases.rs) towards the light, in the axes
# of the normal maps, and the shader's `AMBIENT + gain * max(n . sun, 0)` (rendering/scene_material.rs).
AMBIENT = 0.375
SUN = np.array([0.6048, 0.1562, 0.7809])
GAIN = (1.0 - AMBIENT) / SUN[2]

# The glove's sheet: its cells, its line, the pixel of the render its fingertip touches the glass at (TIP of
# artifacts/vox/clay/vox_glove.py, a little inside the finger) and where that pixel goes in a cell. The last two and
# the grid are repeated in src/ui/glove_draw.rs.
GLOVE_CELL, GLOVE_COLUMNS, GLOVE_MARGIN, GLOVE_LINE = 256, 4, 10, 6
GLOVE_TIP = (441, 80)
GLOVE_HOT = (0.16, 0.2)

lib = Path(__file__).resolve().parent.parent
source = lib / "assets" / "item"
target = lib / "content" / "ui" / "items"
gloves = lib / "assets" / "hand" / "glove"


def wobble(shape, cell, seed):
    """Smooth noise in [-1, 1] of one wobble per `cell` pixels, the same for the same seed."""
    rng = np.random.default_rng(seed)
    rows, cols = shape[0] // cell + 3, shape[1] // cell + 3
    coarse = Image.fromarray((rng.random((rows, cols)) * 255).astype(np.uint8))
    big = coarse.resize((cols * cell, rows * cell), Image.BICUBIC)
    return np.asarray(big, dtype=np.float32)[: shape[0], : shape[1]] / 127.5 - 1.0


def outline(image, width, wander, cell, seed):
    """`image` (RGBA) with an ink line `width` px wide drawn around its opaque part.

    The shape is blurred and cut at the level a straight edge has at `width` from it; moving the
    level with smooth noise makes the line wander `wander` px either way.
    """
    rgba = image.convert("RGBA")
    solid = np.asarray(rgba.getchannel("A")) > 8
    sigma = width * 0.55
    soft = Image.fromarray((solid * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(sigma))
    field = np.asarray(soft, dtype=np.float32) / 255.0
    # The blurred value of a straight edge at distance d outside the shape is erfc(d / s√2) / 2.
    noise = wobble(field.shape, cell, seed)
    steps = np.linspace(-1.0, 1.0, 65)
    levels = np.array([0.5 * math.erfc((width + wander * n) / (sigma * math.sqrt(2))) for n in steps])
    inked = field > np.interp(noise, steps, levels)
    ink = Image.new("RGBA", rgba.size, INK + (0,))
    ink.putalpha(Image.fromarray((inked * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(0.8 * width / 11)))
    return Image.alpha_composite(ink, rgba)


def with_shadow(image):
    """`image` over a solid ink copy of itself shifted by SHADOW (the kit's hard offset shadow)."""
    shadow = Image.new("RGBA", image.size, INK + (0,))
    shadow.putalpha(image.getchannel("A").point(lambda a: 255 if a > 8 else 0))
    moved = Image.new("RGBA", image.size, (0, 0, 0, 0))
    moved.paste(shadow, (SHADOW[0] * SUPER, SHADOW[1] * SUPER))
    return Image.alpha_composite(moved, image)


def relit(path):
    """The bare render shaded by its normal map under the game's midday sun, as the shader does.

    The renders are flat albedo with no sun (their relief lives in bare.normal.png), so without this
    an icon shows none of the relief the same piece has in the world.
    """
    image = Image.open(path).convert("RGBA")
    maps = path.with_name(path.stem + ".normal.png")
    if not maps.exists():
        return image
    normals = np.asarray(Image.open(maps).convert("RGBA"), dtype=np.float32)
    vector = normals[..., :3] / 255.0 * 2.0 - 1.0
    vector /= np.maximum(np.linalg.norm(vector, axis=2, keepdims=True), 1e-4)
    light = AMBIENT + GAIN * np.maximum((vector * SUN).sum(axis=2), 0.0)
    light = np.where(normals[..., 3] > 0, light, 1.0)[..., None]
    rgb = np.asarray(image, dtype=np.float32)[..., :3] / 255.0
    shaded = np.clip(rgb**2.2 * light, 0.0, 1.0) ** (1 / 2.2)
    out = np.asarray(image).copy()
    out[..., :3] = (shaded * 255.0 + 0.5).astype(np.uint8)
    return Image.fromarray(out, "RGBA")


def icon(path):
    """The inked SIZE x SIZE icon of one bare render."""
    line = SMALL.get(path.parent.name, OUTLINE)
    margin = round(line + WOBBLE) + 3  # transparent border kept clear for the line
    image = relit(path)
    box = image.getchannel("A").point(lambda a: 255 if a > 8 else 0).getbbox()
    item = image.crop(box)
    inner = (SIZE - 2 * margin - max(SHADOW)) * SUPER
    scale = inner / max(item.size)
    item = item.resize((max(1, round(item.width * scale)), max(1, round(item.height * scale))), Image.LANCZOS)
    square = Image.new("RGBA", (SIZE * SUPER, SIZE * SUPER), (0, 0, 0, 0))
    # centred together with its shadow, so the drop shadow stays inside the square
    square.paste(item, ((square.width - item.width - SHADOW[0] * SUPER) // 2, (square.height - item.height - SHADOW[1] * SUPER) // 2))
    seed = zlib.crc32(path.parent.name.encode())
    inked = outline(square, line * SUPER, WOBBLE * SUPER, WOBBLE_CELL * SUPER, seed)
    return with_shadow(inked).resize((SIZE, SIZE), Image.LANCZOS)


def glove():
    """The sheet of the glove that shows where to touch: its frames inked like the icons, GLOVE_COLUMNS to a row,
    each cut so that the point it touches is at GLOVE_HOT of its cell."""
    frames = [Image.open(path).convert("RGBA").getchannel("A").point(lambda a: 255 if a > 8 else 0).getbbox()
              for path in sorted(gloves.glob("tap_?.png"))]
    left, top = min(b[0] for b in frames), min(b[1] for b in frames)
    right, bottom = max(b[2] for b in frames), max(b[3] for b in frames)
    (hx, hy), (fx, fy) = GLOVE_TIP, GLOVE_HOT
    room = 1 - 2 * GLOVE_MARGIN / GLOVE_CELL
    side = max((hx - left) / fx, (hy - top) / fy, (right - hx) / (1 - fx), (bottom - hy) / (1 - fy)) / room
    x, y = hx - fx * side, hy - fy * side
    cell = GLOVE_CELL * SUPER
    rows = math.ceil(len(frames) / GLOVE_COLUMNS)
    sheet = Image.new("RGBA", (GLOVE_COLUMNS * GLOVE_CELL, rows * GLOVE_CELL), (0, 0, 0, 0))
    for n in range(len(frames)):
        hand = relit(gloves / f"tap_{n}.png").transform((cell, cell), Image.AFFINE, (side / cell, 0, x, 0, side / cell, y), Image.BICUBIC)
        inked = with_shadow(outline(hand, GLOVE_LINE * SUPER, WOBBLE * SUPER, 2 * WOBBLE_CELL * SUPER, 7))
        at = (n % GLOVE_COLUMNS * GLOVE_CELL, n // GLOVE_COLUMNS * GLOVE_CELL)
        sheet.paste(inked.resize((GLOVE_CELL, GLOVE_CELL), Image.LANCZOS), at)
    sheet.save(target / "glove.png", optimize=True)
    print(f"glove -> {len(frames)} frames of {GLOVE_CELL}px")


def main(names):
    target.mkdir(parents=True, exist_ok=True)
    if not names or "glove" in names:
        glove()
        names = [n for n in names if n != "glove"]
        if not names and len(sys.argv) > 1:
            return
    paths = [source / n / "bare.png" for n in names] or sorted(source.glob("*/bare.png"))
    for path in paths:
        icon(path).save(target / f"{path.parent.name}.png", optimize=True)
        print(f"{path.parent.name} -> {SIZE}px")


if __name__ == "__main__":
    main(sys.argv[1:])
