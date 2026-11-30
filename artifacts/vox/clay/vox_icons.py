#!/usr/bin/env python3
# vox_icons.py — renders the bare icons of the items and the tools with Blender, in the clay
# finish of the entities themselves.
#
#   python3 vox_icons.py                 → lib/assets/item/<id>/block.vox for every item and tool
#   python3 vox_icons.py --render        → …and each one rendered onto lib/assets/item/<id>/bare.png
#   python3 vox_icons.py --render wood   only those
#
# An item's icon is the voxel piece the game drops for it (the first `collect` piece of its
# `pieces` in items.json, unless FACE names another, in the colour nearest to the item's own), enlarged to fill the tile.
# A tool's icon is its leaned model (vox_tools.py). Both leave Blender WITHOUT an outline: the ink
# line is drawn over the crops by lib/scripts/build-ui-icons.py, the same way for every icon, so
# changing the line never means rendering anything again.
import json
import os
import sys

import asset_tree
from vox_models import render
from vox_parts_pack import CONTENT, pieces, piece_sprite
from vox_prefabs import SCALE, tile_volume, write
from vox_tools import icons as tool_icons

HERE = os.path.dirname(os.path.abspath(__file__))
REACH = 40      # voxels an enlarged piece may reach from its middle along x or y
HEIGHT = 56     # voxels it may rise
# The piece that stands for an item when the first of its `pieces` is not the best face for it
# (a horned skull is not "a bone").
FACE = {"stone": "stone_block", "bone": "bone"}


def mean_color(boxes):
    """The volume-weighted mean colour of a piece's boxes, as an (r, g, b) tuple."""
    total = [0.0, 0.0, 0.0]
    weight = 0.0
    for b in boxes:
        volume = b["h"][0] * b["h"][1] * b["h"][2]
        weight += volume
        for i in range(3):
            total[i] += int(b["color"][2 * i:2 * i + 2], 16) * volume
    return tuple(v / weight for v in total)


def item_piece(item, shapes):
    """(sprite, boxes) of the piece that stands for `item`: the colour variant of its face piece
    nearest to the item's own colour."""
    want = tuple(int(item["color"][2 * i:2 * i + 2], 16) for i in range(3))
    best = None
    for name in [FACE[item["id"]]] if item["id"] in FACE else item["pieces"]:
        for sprite, boxes in shapes.get(name, {}).items():
            mean = mean_color(boxes)
            distance = sum((a - b) ** 2 for a, b in zip(mean, want))
            if best is None or distance < best[0]:
                best = (distance, sprite, boxes)
        if best is not None:
            break       # the first piece that exists is the item's face
    if best is None:
        raise SystemExit(f"{item['id']}: none of its pieces is a collectable piece of an entity")
    return best[1], best[2]


def item_boxes(item, shapes):
    """The enlarged boxes of the piece that stands for `item`, centred on the origin."""
    boxes = item_piece(item, shapes)[1]
    reach = max(max(abs(b["c"][a]) + b["h"][a] for b in boxes) for a in (0, 1))
    height = max(b["c"][2] + b["h"][2] for b in boxes)
    f = min(REACH / reach, HEIGHT / height)
    return [dict(c=(b["c"][0] * f * SCALE, b["c"][1] * f * SCALE, b["c"][2] * f * SCALE),
                 h=tuple(v * f * SCALE for v in b["h"]), r=b["r"] * f * SCALE,
                 color="#" + b["color"], zs=0, pocket=None) for b in boxes]


def collectable_shapes():
    """{piece name: [boxes of each colour variant]} of the pieces entities drop."""
    with open(os.path.join(CONTENT, "entity-parts.json")) as source:
        parts = json.load(source)["entities"]
    collect = {p["sprite"] for e in parts.values() for p in e["parts"] if p.get("collect")}
    named = {}
    every = pieces()
    for e in parts.values():
        for p in e["parts"]:
            if p.get("collect") and p["sprite"] in every:
                named.setdefault(p["piece"], {})[p["sprite"]] = every[p["sprite"]]
    assert collect
    return named


def models():
    with open(os.path.join(CONTENT, "items.json")) as source:
        items = json.load(source)["items"]
    shapes = collectable_shapes()
    out = {item["id"]: (lambda item=item: item_boxes(item, shapes)) for item in items}
    for key, (build, _tiles, _asset) in tool_icons().items():
        out[key[len("tool_"):]] = build
    return out


def tool_icons_names():
    return {key[len("tool_"):] for key in tool_icons()}


def main(args):
    rendering = "--render" in args
    built = models()
    names = [a for a in args if not a.startswith("--")] or list(built)
    with open(os.path.join(CONTENT, "items.json")) as source:
        listed = {item["id"]: item for item in json.load(source)["items"]}
    shapes = collectable_shapes()
    for name in names:
        asset = "item/" + name
        os.makedirs(asset_tree.folder(asset), exist_ok=True)
        path = asset_tree.model(asset)
        write(path, built[name](), bounds=tile_volume((1, 1, 1)))
        # Where the icon comes from: the voxel piece an item stands for, or the tool's own model.
        item = listed.get(name)
        extra = ({"piece": item_piece(item, shapes)[0]} if item and name not in tool_icons_names()
                 else {"tool": True})
        asset_tree.write_data(asset, False, name=(item or {}).get("name"), **extra)
        if rendering:
            render(path, os.path.join(asset_tree.folder(asset), "bare.png"))


if __name__ == "__main__":
    main(sys.argv[1:])
