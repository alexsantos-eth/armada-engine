#!/usr/bin/env python3
# vox_shadow.py — the shadow volume of every entity model: which columns of its footprint are
# solid and between which heights, sampled from its shapes, for the engine to cast ground shadows
# from the real shape instead of from the sprite's cut-out.
#
#   python3 vox_shadow.py                 → lib/content/volumes/shadow-volumes.bin
#   python3 vox_shadow.py out.bin         → that file instead
#
# Samples the shapes of every model of vox_models.py and vox_buildings.py straight (the same shapes
# mesh_lib.py renders): there is no .vox in between. Run it again whenever a model changes.
# Standard library only.
#
# A model is cut into square columns of COLUMN voxels a side. Each column keeps at most
# MAX_SPANS runs of solid height: the joints between pieces and the small gaps of a canopy
# are closed by merging the runs that sit closest together, so only real air (the space under
# a canopy beside its trunk, under an eave) stays open.
#
# Format (little-endian), version 1:
#   b"ASVL", u16 version, u16 voxels per column, u16 voxels per tile, u16 voxels per block,
#   u32 entries; then per entry:
#   u16 length + the sprite's source path (UTF-8, as the entity catalogue names it),
#   u8 tiles along the model's x, u8 tiles along its y, u32 columns; then per column:
#   u8 column x, u8 column y (in columns, from the model's corner, y in the generator's axes:
#   as the old .vox files stored it), u8 runs, and per run
#   u8 lowest voxel, u8 highest voxel (both solid, inclusive).
# The engine places it (iso::assets::shadow_volumes): model x runs down-right on screen (world
# −y), model y down-left (world −x), and the anchor tile is the model's last along each axis.

import os
import struct
import sys

import vox_lib
from vox_prefabs import SCALE
from vox_buildings import MODELS as BUILT
from vox_models import MODELS as NATURE

VERSION = 1
COLUMN = 4
TILE = 128
BLOCK = 85
MAX_SPANS = 2


def runs(heights):
    """The solid runs of a sorted set of heights, as [low, high] inclusive."""
    out = []
    for z in heights:
        if out and z == out[-1][1] + 1:
            out[-1][1] = z
        else:
            out.append([z, z])
    return out


def merged(spans):
    """Closes the narrowest gaps until at most MAX_SPANS runs are left."""
    spans = [list(s) for s in spans]
    while len(spans) > MAX_SPANS:
        gap = min(range(len(spans) - 1), key=lambda n: spans[n + 1][0] - spans[n][1])
        spans[gap][1] = spans[gap + 1][1]
        del spans[gap + 1]
    return spans


def volume(boxes, tiles):
    """(tiles along x, tiles along y, columns) of one model, from its shapes: a column is solid at a
    height where any of four points across it lies inside a shape, below the model's top and above
    the ground. Columns are counted from the model's corner, in the generator's axes."""
    nx, ny, nz = tiles
    x0, y0 = -TILE // 2, -TILE // 2
    top = BLOCK * nz - 1
    columns = {}
    for b in boxes:
        ext = vox_lib._extent(b)
        lo = [(b["c"][a] - ext[a]) / SCALE for a in range(3)]
        hi = [(b["c"][a] + ext[a]) / SCALE for a in range(3)]
        for cx in range(max(0, int((lo[0] - x0) // COLUMN)), min(nx * TILE // COLUMN, int((hi[0] - x0) // COLUMN) + 1)):
            for cy in range(max(0, int((lo[1] - y0) // COLUMN)), min(ny * TILE // COLUMN, int((hi[1] - y0) // COLUMN) + 1)):
                points = [(x0 + cx * COLUMN + dx, y0 + cy * COLUMN + dy) for dx in (1, 3) for dy in (1, 3)]
                for z in range(max(0, int(lo[2])), min(top, int(hi[2])) + 1):
                    if any(vox_lib._sdf(b, ((px) * SCALE, (py) * SCALE, (z + .5) * SCALE))[0] <= 0 for px, py in points):
                        columns.setdefault((cx, cy), set()).add(z)
    out = [(cx, cy, merged(runs(sorted(heights)))) for (cx, cy), heights in sorted(columns.items())]
    return nx, ny, out


def main(args):
    here = os.path.dirname(os.path.abspath(__file__))
    target = args[0] if args else os.path.join(
        here, "..", "..", "..", "lib", "content", "volumes", "shadow-volumes.bin")
    models = {**NATURE, **BUILT}
    entries = []
    for name, (build, tiles, asset) in sorted(models.items()):
        entries.append(("/assets/" + asset, volume(build(), tiles)))
    blob = bytearray(b"ASVL")
    blob += struct.pack("<4HI", VERSION, COLUMN, TILE, BLOCK, len(entries))
    for source, (tiles_x, tiles_y, columns) in entries:
        name = source.encode()
        blob += struct.pack("<H", len(name)) + name
        blob += struct.pack("<BBI", tiles_x, tiles_y, len(columns))
        for cx, cy, spans in columns:
            blob += struct.pack("<3B", cx, cy, len(spans))
            for low, high in spans:
                blob += struct.pack("<2B", low, high)
    os.makedirs(os.path.dirname(os.path.abspath(target)), exist_ok=True)
    with open(target, "wb") as f:
        f.write(blob)
    print(f"{len(entries)} shadow volumes, {len(blob) // 1024} KB → {os.path.relpath(target)}")


if __name__ == "__main__":
    main(sys.argv[1:])
