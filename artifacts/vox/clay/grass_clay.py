#!/usr/bin/env python3
# grass_clay.py — the grass tops with something growing on them: clutter as clay pieces from the
# voxel kit, laid over the grass block that already exists. The block itself is never drawn.
#
#   python3 grass_clay.py [block.png] [out_dir] [only …]   (run from artifacts/vox/clay/)
#   python3 grass_clay.py --ground [only …]                 the bare ground's: block_dry.png
#
#   → block_flowers.png, block_flowers_2.png, block_leaves.png,
#     block_mushrooms.png, block_pebbles.png,
#     block_wildflowers_red.png, block_wildflowers_white.png
#
# The decorations are assembled as a voxel model standing on the ground plane of a 1x1x1 volume
# (their z = 0 is the block's foot), rendered with the same camera and template as every other
# clay sprite, and composited onto the block. On the 1x1x1 template the block's top face sits
# exactly where the ground plane of a decoration does — one block of height cancels the shift —
# so the render drops onto the block at one vertical offset and to the pixel.
#
# The decorations stay inside the block's silhouette (low, and within the flat top), so the
# opaque bounds of each variant are the plain block's bounds, the packed atlas measures every
# variant's ink as the block's, and the terrain draws them exactly where it draws the block.
#
# Rendering needs Blender (the `blender` on the PATH, /Applications/Blender.app on macOS, or the
# `bpy` pip module); each sprite takes about half a minute. Needs Pillow for the composite.
import os
import shutil
import subprocess
import sys
import tempfile

from PIL import Image

import asset_tree
from vox_prefabs import moved, piece, tile_volume, write

HERE = os.path.dirname(os.path.abspath(__file__))
GROUND = len(sys.argv) > 1 and sys.argv[1] == "--ground"
ASSETS = os.path.join(HERE, "..", "..", "..", "lib", "assets", "ground" if GROUND else "grass")
if GROUND:
    BASE, OUT_DIR, ONLY = os.path.join(ASSETS, "block", "sprite.png"), ASSETS, sys.argv[2:]
else:
    BASE = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ASSETS, "block", "sprite.png")
    OUT_DIR = sys.argv[2] if len(sys.argv) > 2 else ASSETS
    ONLY = sys.argv[3:]  # rebuild only these variants, e.g. block_pebbles
RENDER = os.path.join(HERE, "vox_render.py")
# The block's top face is one block (341 template px) above the decoration's foot plane, less
# the few voxels the clay lawn sits under the top of the block (terrain_clay.py), so the
# decorations stand on the lawn and not on the tips of its tufts.
TOP_SHIFT = 341 - (85 - 79) * 4
# The bare ground's top is flat at 81 (terrain_clay.py), its clods reach 85.
GROUND_SHIFT = 341 - (85 - 81) * 4

# (x, y) spots on the top, in voxels, kept within the flat top and the silhouette
A, B, C, D, E, F = (-30, -28), (22, -35), (-38, 17), (10, 5), (35, 27), (-10, 38)


def flowers(variant, spots):
    return [b for x, y in spots for b in put("flower_big", x, y, 0, variant)]


def wildflowers(variant, spots):
    return [b for x, y in spots for b in put("wildflower", x, y, 0, variant)]


def leaves():
    colours = ("ochre", "rust", "ochre", "rust", "ochre", "rust", "ochre")
    spots = [(-35, -25), (15, -38), (-40, 20), (2, 0), (38, 15), (-8, 40), (27, 42)]
    return [b for (x, y), variant in zip(spots, colours) for b in put("fallen_leaf", x, y, 0, variant)]


def pebbles():
    return (put("pebble_l", -28, -10, 0) + put("pebble_m", -8, 9, 0)
            + put("pebble_s", 20, -9, 0) + put("pebble_m", 36, 26, 0))


def mushrooms():
    return put("mushroom", -21, -8, 0) + put("mushroom", 14, 13, 0)


def put(name, x, y, z, variant=""):
    return moved(piece(name, variant), x, y, z)


VARIANTS = {
    "block_flowers.png": flowers("yellow", (A, B, D)),
    "block_flowers_2.png": flowers("pink", (A, C, E)),
    "block_wildflowers_red.png": wildflowers("red", (A, C, E)),
    "block_wildflowers_white.png": wildflowers("white", (A, B, F)),
    "block_leaves.png": leaves(),
    "block_pebbles.png": pebbles(),
    "block_mushrooms.png": mushrooms(),
}


def dry_tufts():
    """block_dry (on the bare ground): tufts of dead grass, straw sprouts round a darker one, and
    two pebbles."""
    out = []
    for n, (x, y) in enumerate(((-30, -22), (18, -34), (-34, 20), (6, 2), (34, 22), (-6, 38))):
        out += put("sprout", x, y, 0, "straw" if n % 3 == 0 else "dry")
        out += put("sprout", x + 7, y - 6, 0, "dry")
    return out + put("pebble_m", -12, -36, 0) + put("pebble_s", 30, -6, 0)


GROUND_VARIANTS = {
    "block_dry.png": dry_tufts(),
}


def blender():
    path = shutil.which("blender")
    if path:
        return path
    fallback = "/Applications/Blender.app/Contents/MacOS/Blender"
    return fallback if os.path.exists(fallback) else None


def render(model, sprite):
    script = RENDER
    binary = blender()
    command = [binary, "-b", "-P", script, "--", model, sprite] if binary else [sys.executable, script, model, sprite]
    subprocess.run(command, check=True, stdout=subprocess.DEVNULL)


def main():
    base = Image.open(BASE).convert("RGBA")
    maps = (os.path.join(os.path.dirname(BASE), "normal.png") if os.path.basename(BASE) == "sprite.png"
            else BASE[:-len(".png")] + ".normal.png")
    base_normals = Image.open(maps).convert("RGBA") if os.path.exists(maps) else None
    full_h = 853  # the 1x1x1 template's height in units; the render comes out 1024 x 853
    shift = round((GROUND_SHIFT if GROUND else TOP_SHIFT) * base.height / full_h)
    os.makedirs(OUT_DIR, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        for name, boxes in (GROUND_VARIANTS if GROUND else VARIANTS).items():
            if ONLY and name not in ONLY and name not in (n + ".png" for n in ONLY):
                continue
            stem = os.path.splitext(name)[0]
            # Each variant is an asset folder of its own (`grass/block_pebbles/`) with its model in it.
            folder = os.path.join(OUT_DIR, stem)
            os.makedirs(folder, exist_ok=True)
            model = os.path.join(folder, "block.vox")
            render_png = os.path.join(tmp, name)
            write(model, boxes, bounds=tile_volume((1, 1, 1)))
            render(model, render_png)
            decor = Image.open(render_png).convert("RGBA").resize(base.size, Image.LANCZOS)
            out = base.copy()
            out.alpha_composite(decor, (0, -shift))
            out.save(os.path.join(folder, "sprite.png"))
            if base_normals:             # the normal map is laid up the same way
                relief = Image.open(render_png[:-len(".png")] + ".normal.png").convert("RGBA")
                relief = relief.resize(base.size, Image.LANCZOS)
                flat = base_normals.copy()
                flat.alpha_composite(relief, (0, -shift))
                flat.save(os.path.join(folder, "normal.png"))
            if OUT_DIR == ASSETS:
                asset_tree.write_data(os.path.basename(ASSETS) + "/" + stem)
            print("ok", os.path.join(folder, "sprite.png"))


if __name__ == "__main__":
    main()
