#!/usr/bin/env python3
"""Packs the normal maps into content/images/atlas-normals.png, laid out like atlas.png.

    pack-normals.py <rasterized_dir> <manifest.json> <atlas-normals.png>

The rasterizer leaves each normal map in `<rasterized_dir>/normals/<id>.png`, the same size as
the sprite `<rasterized_dir>/<id>.png`. A sprite's atlas frame is its opaque bounding box, so each
map is cut to the same box and pasted at the same place, at half resolution: a normal changes
slowly across a face, and the atlas is the one texture that costs memory on a phone. The shader
reads it with the sprite's own UVs.

Alpha is the flag "this sprite has normals": 255 over the whole frame (colours are spread a few
pixels past the silhouette so filtering never blends in black), 0 everywhere else. A sprite
without a map keeps alpha 0 and the shader leaves it as it is drawn."""
import json
import os
import re
import sys

import numpy as np
from PIL import Image, ImageFilter

SCALE = 2          # the normal atlas is 1/SCALE of the colour atlas on each side
BLEED = 3          # half-resolution pixels the colours are spread past the silhouette


def bleed(image, steps):
    """`image`'s RGB with the colour of its opaque pixels spread `steps` pixels into the transparent
    ones (the mean of the opaque neighbours, ring by ring)."""
    pixels = np.asarray(image.convert("RGBA"), dtype=np.float32)
    colour, known = pixels[..., :3].copy(), pixels[..., 3] > 0
    for _ in range(steps):
        total, count = np.zeros_like(colour), np.zeros(known.shape, np.float32)
        for dy in (-1, 0, 1):
            for dx in (-1, 0, 1):
                shifted = np.roll(np.roll(known, dy, 0), dx, 1)
                total += np.roll(np.roll(colour * known[..., None], dy, 0), dx, 1)
                count += shifted
        fill = ~known & (count > 0)
        colour[fill] = total[fill] / count[fill, None]
        known = known | fill
    return Image.fromarray(colour.round().astype(np.uint8), "RGB")


# Ground blocks sit side by side, and the render leaves the outermost columns of their normal maps
# tilted away from the face. Lit, that column reads as a dark line on every vertical join of two
# blocks' sides, and it blinks as the camera moves and either sprite lands on top. Those columns
# are made to repeat the face next to them.
TERRAIN_BLOCK = re.compile(
    r"^/assets/(grass|ground|sand|ice|snow|path|widepath|snowpath|snowwidepath)/block[^/]*\.png$"
)
EDGE_COLUMNS = 2


def settle_edge_columns(normals, columns=EDGE_COLUMNS):
    """`normals` (RGBA image) with its `columns` outermost columns on each side copied from the
    column next to them (alpha is kept)."""
    pixels = np.asarray(normals.convert("RGBA")).copy()
    pixels[:, :columns, :3] = pixels[:, columns : columns + 1, :3]
    pixels[:, -columns:, :3] = pixels[:, -columns - 1 : -columns, :3]
    return Image.fromarray(pixels, "RGBA")


def widen_sheets(folder, images):
    """Gives each sheet that has normal maps its normals: the sheet texture `<images>/<name>.png`
    becomes twice as wide, the colour on the left as it was and the normals on the right with the
    same cells, so a pose's normals sit half a texture to the right of the pose (u + 0.5).
    Where a pose has no pixels the normals are left transparent: alpha 0 means "no map"."""
    root = os.path.join(folder, "normal_sheets")
    if not os.path.isdir(root):
        return 0
    done = 0
    for name in sorted(os.listdir(root)):
        texture = os.path.join(images, name + ".png")
        if not os.path.exists(texture):
            continue
        colour = Image.open(texture).convert("RGBA")
        if colour.width % 2 == 1:
            continue
        cells = os.path.join(folder, "sheets", name)
        relief = Image.new("RGBA", colour.size, (0, 0, 0, 0))
        for cell in sorted(os.listdir(os.path.join(root, name))):
            row, column = (int(n) for n in cell[: -len(".png")].split("-"))
            sprite = Image.open(os.path.join(cells, cell)).convert("RGBA")
            normals = Image.open(os.path.join(root, name, cell)).convert("RGBA")
            if normals.size != sprite.size:
                normals = normals.resize(sprite.size, Image.LANCZOS)
            box = (column * sprite.width, row * sprite.height)
            flat = bleed(normals, BLEED).convert("RGBA")
            flat.putalpha(normals.getchannel("A").point(lambda a: 255 if a > 0 else 0).filter(ImageFilter.MaxFilter(2 * BLEED + 1)))
            relief.paste(flat, box)
        both = Image.new("RGBA", (colour.width * 2, colour.height), (0, 0, 0, 0))
        both.paste(colour, (0, 0))
        both.paste(relief, (colour.width, 0))
        both.save(texture, optimize=True)
        done += 1
    return done


def main():
    folder, manifest_path, target = sys.argv[1:4]
    images = os.path.dirname(os.path.abspath(target))
    with open(manifest_path, encoding="utf-8") as file:
        manifest = json.load(file)
    size = manifest["atlasSize"]
    atlas = Image.new("RGBA", (-(-size["width"] // SCALE), -(-size["height"] // SCALE)), (0, 0, 0, 0))
    packed = 0
    for entry in manifest["entries"]:
        name = entry["id"]
        normals = os.path.join(folder, "normals", name + ".png")
        sprite = os.path.join(folder, name + ".png")
        if not (os.path.exists(normals) and os.path.exists(sprite)):
            continue
        frame = entry["frame"]
        colour = Image.open(sprite).convert("RGBA")
        box = colour.getchannel("A").getbbox()
        if box is None or (box[2] - box[0], box[3] - box[1]) != (frame["width"], frame["height"]):
            print("warning: %s: frame does not match the sprite, no normals" % name, file=sys.stderr)
            continue
        cut = Image.open(normals).convert("RGBA").crop(box)
        if TERRAIN_BLOCK.match(entry["source"]):
            cut = settle_edge_columns(cut)
        small = (-(-cut.width // SCALE), -(-cut.height // SCALE))
        cut = cut.resize(small, Image.LANCZOS)
        flat = bleed(cut, BLEED)
        left, top = frame["x"] // SCALE, frame["y"] // SCALE
        atlas.paste(flat.convert("RGBA"), (left, top))
        packed += 1
    atlas.save(target)
    print("Normal atlas: %s (%dx%d, %d sprites)" % (target, atlas.width, atlas.height, packed))
    print("Sheets given normals: %d" % widen_sheets(folder, images))


if __name__ == "__main__":
    main()
