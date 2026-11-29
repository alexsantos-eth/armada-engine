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
import sys

import numpy as np
from PIL import Image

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


def main():
    folder, manifest_path, target = sys.argv[1:4]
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
        small = (-(-cut.width // SCALE), -(-cut.height // SCALE))
        cut = cut.resize(small, Image.LANCZOS)
        flat = bleed(cut, BLEED)
        left, top = frame["x"] // SCALE, frame["y"] // SCALE
        atlas.paste(flat.convert("RGBA"), (left, top))
        packed += 1
    atlas.save(target)
    print("Normal atlas: %s (%dx%d, %d sprites)" % (target, atlas.width, atlas.height, packed))


if __name__ == "__main__":
    main()
