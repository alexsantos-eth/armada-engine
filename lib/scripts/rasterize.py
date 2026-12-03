#!/usr/bin/env python3
"""Rasterize the game's assets for the atlas packer.

Every asset is a folder `<category>/<name>/` holding a PNG already (`sprite.png`, with its
`normal.png` and `data.json`: the voxel renders and the fixed hand-made ones), so this script
only: scales each asset's `sprite.png` it finds to the shared resolution (the packer then trims each to
its ink), and cuts every sheet (`<type>/<sheet>.png` beside its `<sheet>.json` grid and its
`<sheet>.normal.png`: the player's 3D-model renders, and the crab's, the rabbit's and the hens' clay
renders) cell by cell into `sheets/<type>_<sheet>/<row>-<column>.png`. A PNG with no grid beside it
is not a sheet and is skipped.

`PIXELS_PER_TILE` is the width of one tile of world in the rasters, so every sprite comes out at
the same resolution per tile of world. The packer only trims and places; nothing is scaled
twice, and a three-cell pier no longer comes out at a third of the detail of a bush because both
were squeezed into the same cell.

A sheet may also be a pre-rendered picture of a sheet: its cells are cut from that picture, and
its geometry is read from its sheet JSON — a plain grid, one cell per facing and pose, with no
alpha to cut by hand.

Usage: rasterize.py <assets_dir> <out_dir> [pixels_per_tile]
"""
import glob
import json
import os
import sys
from PIL import Image


def pixels(units, scale):
    """`units` of the template canvas's space, in pixels, never zero."""
    return max(1, round(units * scale))


# How many pixels wide one tile of world is rasterized at. The client draws a tile 280 px wide,
# so this leaves a little room to zoom in without the artwork going soft; raising it costs atlas
# area in proportion to its square.
PIXELS_PER_TILE = 320


def template_canvas(tiles):
    """The canvas `tiles` implies, in pixels at the rasterized resolution."""
    counts = [max(1, int(n)) for n in (tiles or "1x1x1").split("x")]
    counts += [1] * (3 - len(counts))
    along, across, high = counts[:3]
    return (512 * (along + across), 256 * (along + across) + 341 * high)


def render_normals(path, out_dir, name, scale, tiles, sidecar_name="normal.png"):
    """The normal map beside a raster asset (`sprite.png` → `normal.png` in its folder), at the
    same size as the asset, into `out_dir/normals/`: pack-normals.py reads it from there, not the
    packer."""
    sidecar = os.path.join(os.path.dirname(path), sidecar_name)
    if not os.path.exists(sidecar):
        return 0
    image = Image.open(sidecar).convert("RGBA")       # Pillow resizes RGBA premultiplied: no dark fringe
    width, height = template_canvas(tiles)
    folder = os.path.join(out_dir, "normals")
    os.makedirs(folder, exist_ok=True)
    image.resize((pixels(width, scale), pixels(height, scale)), Image.LANCZOS).save(
        os.path.join(folder, "%s.png" % name))
    return 1


def render_raster(path, out_dir, name, scale, tiles):
    """Copies a raster asset in at the shared resolution, leaving its canvas untouched."""
    image = Image.open(path).convert("RGBA")
    out = os.path.join(out_dir, "%s.png" % name)
    width, height = template_canvas(tiles)
    image.resize((pixels(width, scale), pixels(height, scale)), Image.LANCZOS).save(out)
    return 1


def asset_tiles(path):
    """The `data-tiles` of a raster asset, from the `data.json` in its folder."""
    sidecar = os.path.join(os.path.dirname(path), "data.json")
    if not os.path.exists(sidecar):
        return None
    with open(sidecar, encoding="utf-8") as file:
        return json.load(file).get("tiles")


def sheet_grid(path):
    """The grid of a sheet from its JSON sidecar: cell, columns, rows from the facings list."""
    with open(path, encoding="utf-8") as file:
        data = json.load(file)
    cell = data.get("cell")
    frames = data.get("frames")
    facings = data.get("facings")
    if not (cell and frames and facings):
        return None
    x, y, width, height = cell
    return {
        "cell": (x, y, width, height),
        "columns": int(frames),
        "facings": facings,
        "poses": data.get("poses") or [],
    }


def cut_painted(path, grid, out_dir, name, scale, folder="sheets"):
    """Cuts a painted sheet into its cells, each scaled to what the drawing would give. A normal
    map (`<sheet>.normal.png`) is cut the same way into `normal_sheets/`, for pack-normals.py."""
    sheet = Image.open(path).convert("RGBA")
    _, _, width, height = grid["cell"]
    rows, columns = len(grid["facings"]), grid["columns"]
    cell_w, cell_h = sheet.width / columns, sheet.height / rows
    size = (pixels(width, scale), pixels(height, scale))
    directory = os.path.join(out_dir, folder, name)
    os.makedirs(directory, exist_ok=True)
    for row in range(rows):
        for column in range(columns):
            box = (round(column * cell_w), round(row * cell_h),
                   round((column + 1) * cell_w), round((row + 1) * cell_h))
            cell = sheet.crop(box).resize(size, Image.LANCZOS)
            cell.save(os.path.join(directory, "%d-%d.png" % (row, column)))
    return rows * columns


def main():
    svg_dir, out_dir = sys.argv[1], sys.argv[2]
    per_tile = float(sys.argv[3]) if len(sys.argv) > 3 else PIXELS_PER_TILE
    scale = per_tile / 1024
    os.makedirs(out_dir, exist_ok=True)

    rasters = cells = sheets = maps = 0
    # A sheet is `<type>/<sheet>.png` (with `<sheet>.normal.png` and its grid `<sheet>.json` beside
    # it); an asset is `<category>/<name>/sprite.png`.
    sheet_paths = {path for path in glob.glob(os.path.join(svg_dir, "*", "*.png"))
                   if not path.endswith(".normal.png")
                   and os.path.exists(path[: -len(".png")] + ".json")}
    for path in sorted(glob.glob(os.path.join(svg_dir, "**", "*.png"), recursive=True)):
        if os.path.basename(path) in ("normal.png", "bare.png", "reflection.normal.png") \
                or path.endswith(".normal.png") or path in sheet_paths:
            continue                                   # a map, an icon's bare render, or a sheet (below)
        if os.path.basename(path) == "reflection.png":
            # What the water shows of the asset: its own entry, `<category>_<name>-reflection`, on
            # the asset's canvas (the packer hangs it below the water line).
            name = os.path.relpath(os.path.dirname(path), svg_dir).replace(os.sep, "_") + "-reflection"
            try:
                rasters += render_raster(path, out_dir, name, scale, asset_tiles(path))
                maps += render_normals(path, out_dir, name, scale, asset_tiles(path),
                                       "reflection.normal.png")
            except Exception as error:
                print("warning: failed to rasterize %s: %s" % (path, error), file=sys.stderr)
            continue
        if os.path.basename(path) != "sprite.png":
            print("warning: %s is not a sprite.png, skipped" % path, file=sys.stderr)
            continue
        # An asset is a folder, `<category>/<name>/sprite.png`, named `<category>_<name>` here.
        name = os.path.relpath(os.path.dirname(path), svg_dir).replace(os.sep, "_")
        try:
            rasters += render_raster(path, out_dir, name, scale, asset_tiles(path))
            maps += render_normals(path, out_dir, name, scale, asset_tiles(path))
        except Exception as error:  # a broken file must not stop the rest of the atlas
            print("warning: failed to rasterize %s: %s" % (path, error), file=sys.stderr)

    for path in sorted(sheet_paths):
        folder = os.path.basename(os.path.dirname(path))
        sheet = os.path.splitext(os.path.basename(path))[0]
        stem = "%s_%s" % (folder, sheet)                # e.g. player-16_walk
        sidecar = path[: -len(".png")] + ".json"
        try:
            grid = sheet_grid(sidecar)
            assert grid, "%s is not a sheet" % sidecar
            cells += cut_painted(path, grid, out_dir, stem, scale)
            relief = path[: -len(".png")] + ".normal.png"
            if os.path.exists(relief):
                cut_painted(relief, grid, out_dir, stem, scale, folder="normal_sheets")
                maps += 1
            sheets += 1
        except Exception as error:  # a broken file must not stop the rest of the atlas
            print("warning: failed to cut sheet %s: %s" % (path, error), file=sys.stderr)

    print(
        "Rasterized %d rasters (%d with a normal map) and %d sheets (%d cells) at %g px per tile."
        % (rasters, maps, sheets, cells, per_tile)
    )


if __name__ == "__main__":
    main()
