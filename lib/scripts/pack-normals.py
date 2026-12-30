#!/usr/bin/env python3
"""Packs the normal maps into the atlas pages, under the colour of each page.

    pack-normals.py <rasterized_dir> <manifest.json> <atlas.png>

The rasterizer leaves each normal map in `<rasterized_dir>/normals/<id>.png`, the same size as
the sprite `<rasterized_dir>/<id>.png`. A sprite's atlas frame is its opaque bounding box, so each
map is cut to the same box and pasted at the same place, at half resolution: a normal changes
slowly across a face, and the atlas is the one texture that costs memory on a phone. A page holds
`rows` rows of colour and, under them, the normals of those rows at half size: the normal of the
colour texel (x, y) is the texel (x / 2, rows + y / 2), so the shader finds it from the sprite's own
UVs (u / 2, 2/3 + v / 2) on every page.

Alpha is the flag "this sprite has normals": 255 over the whole frame (colours are spread a few
pixels past the silhouette so filtering never blends in black), 0 everywhere else. A sprite
without a map keeps alpha 0 and the shader leaves it as it is drawn."""
import json
import os
import re
import sys

import numpy as np
from PIL import Image, ImageFilter

SCALE = 2          # a page's normals are 1/SCALE of its colour on each side
PAGE_ROWS = 2730   # colour rows of a full page (ATLAS_PAGE_ROWS in iso::assets)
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


def page_path(atlas, page):
    """The file of page `page` of the atlas at `atlas`: the atlas itself, then `-1`, `-2` beside it."""
    if page == 0:
        return atlas
    stem, extension = os.path.splitext(atlas)
    return "%s-%d%s" % (stem, page, extension)


def main():
    folder, manifest_path, target = sys.argv[1:4]
    images = os.path.dirname(os.path.abspath(target))
    with open(manifest_path, encoding="utf-8") as file:
        manifest = json.load(file)
    height = manifest["atlasSize"]["height"]
    count = max(1, -(-height // PAGE_ROWS))
    pages = [Image.open(page_path(target, page)).convert("RGBA") for page in range(count)]
    rows = [page.height * 2 // 3 for page in pages]
    packed = 0
    for entry in manifest["entries"]:
        name = entry["id"]
        if "texture" in entry:
            continue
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
        page = frame["y"] // PAGE_ROWS
        left = frame["x"] // SCALE
        top = rows[page] + (frame["y"] - page * PAGE_ROWS) // SCALE
        pages[page].paste(flat.convert("RGBA"), (left, top))
        packed += 1
    for number, page in enumerate(pages):
        page.save(page_path(target, number))
    print("Atlas pages: %d, with normals for %d sprites" % (count, packed))
    print("Sheets given normals: %d" % widen_sheets(folder, images))


if __name__ == "__main__":
    main()
