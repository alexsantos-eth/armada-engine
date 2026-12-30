#!/usr/bin/env python3
"""Builds the half-size artwork phones load, out of the full one already packed.

    lite-atlas.py <manifest.json> <atlas.png> <lite_dir> <lite.json>

A phone draws a tile about 176 px wide, and the full artwork keeps 320 px per tile: four times the
GPU memory and the download for detail that never reaches the screen. This writes, under
`<lite_dir>`:

- `atlas.png` (and `atlas-1.png`... if one page is not enough): every sprite of the shared atlas at
  half size, packed again into the same kind of page (4096 px wide, 2730 rows of colour and their
  normals at half size under them).
- one `<sheet>.png` per sheet of poses, each cell at half size, its normals still on the right half.

`<lite.json>` says where each sprite landed; everything else (ink, anchors, poses) is the manifest's
own, which is measured in tiles and not in pixels (`iso::assets::LiteAtlas` joins the two).

Growing: while everything fits one page, that page is one texture on every GPU. Past it, the sprites
of `SELDOM` (defences, turrets, debris: nothing the open world is made of) go last, so what spills to
the next page is what is drawn least. The script says how full the last page is."""
import importlib.util
import json
import os
import re
import sys
from concurrent.futures import ProcessPoolExecutor

import numpy as np
from PIL import Image

SCALE = 2          # the lite artwork is 1/SCALE of the full one on each side
PAGE_WIDTH = 4096  # ATLAS_PAGE_WIDTH in iso::assets
PAGE_ROWS = 2730   # ATLAS_PAGE_ROWS in iso::assets
PADDING = 1        # transparent pixels kept after every sprite
RINGS = 2          # rings of edge colour spread around every silhouette
SELDOM = ("defence", "turret", "debris")   # categories that spill to the next page first
NEARLY_FULL = 0.95
# The blocks of ground, drawn side by side: see `settle_ground`.
GROUND = re.compile(
    r"^/assets/(grass|ground|sand|ice|snow|(snow)?(wide)?path|(snow)?widetaper|(ground|sand|groundsand)edge)/")

Image.MAX_IMAGE_PIXELS = None


def neighbour(name):
    """The script `name` beside this one, as a module (their names carry hyphens)."""
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), name)
    spec = importlib.util.spec_from_file_location(name.replace("-", "_")[: -len(".py")], path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


bleed = neighbour("bleed-atlas.py").bleed
page_path = neighbour("pack-normals.py").page_path


def half(size):
    """Half of `size`, rounded up."""
    return -(-size // SCALE)


def shrink(image, size):
    """`image` (RGBA) at `size`; Pillow weighs the colours by their alpha, so no dark fringe."""
    return image.resize(size, Image.LANCZOS)


def inner_mask(colour):
    """Where the block `colour` (RGBA array) is solid and at least one texel away from its outline."""
    solid = np.pad(colour[..., 3] == 255, 1)
    inner = solid.copy()
    for down in (-1, 0, 1):
        for along in (-1, 0, 1):
            inner &= np.roll(np.roll(solid, down, 0), along, 1)
    return inner[1:-1, 1:-1]


def spread(pixels, inner, corner):
    """`pixels` (RGBA array) with the colour of its `inner` texels spread over the ones outside. The
    `corner` columns of each side corner take the top of the block, not the rim and the wall that start there."""
    marked = np.dstack([pixels[..., :3], np.where(inner, 255, 0).astype(np.uint8)])
    out = pixels.copy()
    out[..., :3] = bleed(np.pad(marked, ((1, 1), (1, 1), (0, 0))), 4)[1:-1, 1:-1, :3]
    for side in (slice(None), slice(None, None, -1)):
        mirrored, solid = out[:, side], inner[:, side]
        outline, face = np.flatnonzero(pixels[:, side][:, 0, 3] > 0), np.flatnonzero(solid[:, 2 * corner])
        if outline.size and face.size:
            mirrored[: outline[0] + corner // 2 + 1, :corner, :3] = mirrored[face[0], 2 * corner, :3]
    return out


def settle_ground(colour, normals):
    """A ground block (its `colour` and `normals`, RGBA images at lite size) with a solid
    outline that has the colour and the normals of the face beside it. The outline is
    a bevel one texel wide, twice as wide on screen as in the full artwork, where it would draw a line
    on every join of two blocks."""
    pixels = np.asarray(colour)
    inner = inner_mask(pixels)
    closed = spread(pixels, inner, 4)
    closed[..., 3] = np.minimum(255, pixels[..., 3].astype(np.uint16) * 2)
    relief = np.asarray(normals)
    padded = np.pad(inner, ((0, inner.shape[0] % 2), (0, inner.shape[1] % 2)))
    whole = padded.reshape(relief.shape[0], 2, relief.shape[1], 2).all(axis=(1, 3))
    return Image.fromarray(closed, "RGBA"), Image.fromarray(spread(relief, whole, 2), "RGBA")


def shrink_normals(image, size):
    """A normal map (RGBA, alpha is the "has a map" flag) at `size`, its flag still all or nothing."""
    small = shrink(image, size)
    small.putalpha(small.getchannel("A").point(lambda alpha: 255 if alpha > 0 else 0))
    return small


class Skyline:
    """One page being filled: the outline of what is placed, as `[x, y, width]` runs."""

    def __init__(self):
        self.runs = [[0, 0, PAGE_WIDTH]]

    def place(self, width, height):
        """The lowest, then leftmost, place a `width` by `height` box fits at, or None."""
        best = None
        for first, (x, _, _) in enumerate(self.runs):
            if x + width > PAGE_WIDTH:
                break
            top, room, at = 0, width, first
            while room > 0:
                top = max(top, self.runs[at][1])
                room -= self.runs[at][2]
                at += 1
            if top + height <= PAGE_ROWS and (best is None or top < best[1]):
                best = (x, top)
        if best is None:
            return None
        self.raise_to(best[0], width, best[1] + height)
        return best

    def raise_to(self, x, width, top):
        """Lifts the outline between `x` and `x + width` to `top`."""
        kept = []
        for left, y, run in self.runs:
            right = left + run
            if left < x:
                kept.append([left, y, min(right, x) - left])
            if right > x + width:
                start = max(left, x + width)
                kept.append([start, y, right - start])
        kept.append([x, top, width])
        kept.sort()
        self.runs = []
        for run in kept:
            if self.runs and self.runs[-1][1] == run[1]:
                self.runs[-1][2] += run[2]
            else:
                self.runs.append(run)

    def height(self):
        """The rows in use."""
        return max(run[1] for run in self.runs)


def pack(boxes):
    """Where each `(width, height)` of `boxes` goes, as `(page, x, y)`, and the pages. Boxes take an
    even number of pixels, so the normal of every sprite starts on a whole texel."""
    pages, places = [Skyline()], []
    for width, height in boxes:
        width, height = (side + PADDING + (side + PADDING) % 2 for side in (width, height))
        if width > PAGE_WIDTH or height > PAGE_ROWS:
            raise SystemExit("a %dx%d sprite does not fit an atlas page" % (width, height))
        number = 0
        while (place := pages[number].place(width, height)) is None:
            number += 1
            if number == len(pages):
                pages.append(Skyline())
        places.append((number, *place))
    return places, pages


def box_of(entry):
    """The size of `entry`'s sprite in the lite atlas."""
    return half(entry["frame"]["width"]), half(entry["frame"]["height"])


def pack_entries(entries):
    """`entries` in the order they were packed, their places and the pages: by height alone while that
    fits one page, and with `SELDOM` last when it does not."""
    def tallest(entry):
        return (-box_of(entry)[1], entry["id"])

    ordered = sorted(entries, key=tallest)
    places, pages = pack([box_of(entry) for entry in ordered])
    if len(pages) > 1:
        ordered.sort(key=lambda entry: (entry["source"].split("/")[2] in SELDOM, tallest(entry)))
        places, pages = pack([box_of(entry) for entry in ordered])
    return ordered, places, pages


def lite_atlas(manifest, atlas, folder):
    """Writes the lite pages; returns `(frames by id, height of the pages stacked end to end)`."""
    count = max(1, -(-manifest["atlasSize"]["height"] // PAGE_ROWS))
    full = [Image.open(page_path(atlas, page)).convert("RGBA") for page in range(count)]
    entries = [entry for entry in manifest["entries"] if "texture" not in entry]
    ordered, places, outlines = pack_entries(entries)
    size = (PAGE_WIDTH, PAGE_ROWS + PAGE_ROWS // 2)
    pages = [Image.new("RGBA", size, (0, 0, 0, 0)) for _ in outlines]
    frames = {}
    for entry, (number, x, y) in zip(ordered, places):
        frame, (width, height) = entry["frame"], box_of(entry)
        source, top = full[frame["y"] // PAGE_ROWS], frame["y"] % PAGE_ROWS
        colour = source.crop((frame["x"], top, frame["x"] + frame["width"], top + frame["height"]))
        left, under = frame["x"] // 2, PAGE_ROWS + top // 2
        normals = source.crop((left, under, left + half(frame["width"]), under + half(frame["height"])))
        colour, normals = shrink(colour, (width, height)), shrink_normals(normals, (half(width), half(height)))
        if GROUND.match(entry["source"]):
            colour, normals = settle_ground(colour, normals)
        pages[number].paste(colour, (x, y))
        pages[number].paste(normals, (x // 2, PAGE_ROWS + y // 2))
        frames[entry["id"]] = [x, number * PAGE_ROWS + y, width, height]
    target = os.path.join(folder, "atlas.png")
    for number, page in enumerate(pages):
        pixels = np.asarray(page).copy()
        pixels[:PAGE_ROWS] = bleed(pixels[:PAGE_ROWS], RINGS)
        Image.fromarray(pixels, "RGBA").save(page_path(target, number), optimize=True)
    used = outlines[-1].height()
    print("Lite atlas: %d sprites in %d page(s), the last one %.0f%% full"
          % (len(frames), len(pages), 100 * used / PAGE_ROWS))
    if len(pages) == 1 and used > NEARLY_FULL * PAGE_ROWS:
        print("warning: the lite atlas is about to need a second page (docs/ASSET-PIPELINE.md)",
              file=sys.stderr)
    return frames, (len(pages) - 1) * PAGE_ROWS + used


def lite_sheet(job):
    """Writes one sheet at half size, cell by cell; returns `(id, its lite texture and cell)`."""
    entry, images, folder = job
    name = os.path.basename(entry["texture"])
    sheet = Image.open(os.path.join(images, name)).convert("RGBA")
    columns, rows = entry["sheet"]["columns"], entry["sheet"]["rows"]
    full = (entry["textureSize"]["width"], entry["textureSize"]["height"])
    cell = (full[0] // columns, full[1] // rows)
    small = (half(cell[0]), half(cell[1]))
    halves = sheet.width // full[0]
    lite = Image.new("RGBA", (small[0] * columns * halves, small[1] * rows), (0, 0, 0, 0))
    for row in range(rows):
        for column in range(columns * halves):
            left, top = column * cell[0], row * cell[1]
            pose = sheet.crop((left, top, left + cell[0], top + cell[1]))
            pose = shrink(pose, small) if column < columns else shrink_normals(pose, small)
            lite.paste(pose, (column * small[0], row * small[1]))
    pixels = np.asarray(lite).copy()
    colour = small[0] * columns
    pixels[:, :colour] = bleed(pixels[:, :colour], RINGS)
    path = os.path.join(folder, name)
    Image.fromarray(pixels, "RGBA").save(path, optimize=True)
    return entry["id"], {"texture": path.replace(os.sep, "/"), "cell": list(small)}


def main():
    manifest_path, atlas, folder, target = sys.argv[1:5]
    with open(manifest_path, encoding="utf-8") as file:
        manifest = json.load(file)
    os.makedirs(folder, exist_ok=True)
    for stale in os.listdir(folder):
        if stale.endswith(".png"):
            os.remove(os.path.join(folder, stale))
    frames, height = lite_atlas(manifest, atlas, folder)
    jobs = [(entry, os.path.dirname(atlas), folder) for entry in manifest["entries"] if "texture" in entry]
    with ProcessPoolExecutor() as pool:
        sheets = dict(pool.map(lite_sheet, jobs))
    lite = {
        "atlas": os.path.join(folder, "atlas.png").replace(os.sep, "/"),
        "height": height,
        "frames": dict(sorted(frames.items())),
        "sheets": sheets,
    }
    with open(target, "w", encoding="utf-8") as file:
        json.dump(lite, file, separators=(",", ":"))
    print("Lite sheets: %d" % len(sheets))


if __name__ == "__main__":
    main()
