#!/usr/bin/env python3
# vox_debris.py — renders the pieces the gatherable entities blow apart into, with Blender, as
# sprites with the same clay finish as the entities themselves.
#
#   python3 vox_parts_pack.py                       → entity-parts.json (names each piece's sprite)
#   python3 vox_debris.py [--jobs N] [--samples N]  → lib/assets/debris/p_<hash>.png (+ .json)
#   python3 vox_debris.py p_0123abcd…               only those (even if they exist)
#
# One sprite per distinct piece (kit piece, colour and turn), on the 1x1x1 template canvas (2x2x1,
# with the piece moved 64 voxels along x and y, for one that reaches past a tile) with
# the piece's own origin (the middle of its footprint, on its lowest point) at the foot of the
# anchor tile: the game puts the sprite on the ground where the piece stands, like any entity.
# Needs Blender (the `blender` on the PATH, or the `bpy` pip module in this Python).
import os
import sys
from concurrent.futures import ThreadPoolExecutor

import asset_tree
from vox_models import render
from vox_parts_pack import collected_pieces, piece_shift, pieces
from vox_prefabs import SCALE

HERE = os.path.dirname(os.path.abspath(__file__))
# Every piece renders bare into its own folder (lib/assets/debris/p_<hash>/); for the ones the
# player picks up, lib/scripts/ink-debris.py draws the ink line from that very sprite and writes
# lib/assets/debris/i_<hash>/.


def boxes_of(shape, shift):
    """The boxes of a packed piece as vox_lib wants them: skill units, centred on the origin
    moved by `shift` voxels along x and y."""
    out = []
    for b in shape:
        box = dict(c=tuple((v + (shift[a] if a < 2 else 0)) * SCALE for a, v in enumerate(b["c"])),
                   h=tuple(v * SCALE for v in b["h"]), r=b["r"] * SCALE, color="#" + b["color"], zs=0, pocket=None)
        if b.get("crisp"):
            box["crisp"] = True
        if b.get("body"):
            body = b["body"]
            box["body"] = dict(body, c=[v * SCALE for v in body["c"]], h=[v * SCALE for v in body["h"]])
        out.append(dict(box, **{k: b[k] for k in ("kind", "rot", "shear") if k in b}))
    return out


def build(name, shape, samples):
    stem = name.split("/")[-1]
    shift = piece_shift(shape)
    tiles = (2, 2, 1) if any(shift) else (1, 1, 1)
    asset = "debris/" + stem                       # its folder: sprite.png, normal.png, data.json
    os.makedirs(asset_tree.folder(asset), exist_ok=True)
    render(asset_tree.sprite(asset), boxes_of(shape, shift), tiles, samples)
    asset_tree.write_data(asset, tiles)
    print("  rendered", stem, flush=True)


def main():
    args = sys.argv[1:]
    jobs, samples = 4, 32
    for flag in ("--jobs", "--samples"):
        if flag in args:
            at = args.index(flag)
            value = int(args[at + 1])
            del args[at:at + 2]
            jobs, samples = (value, samples) if flag == "--jobs" else (jobs, value)
    every = pieces()
    collect = collected_pieces()

    def done(n):
        return os.path.exists(asset_tree.sprite("debris/" + n.split("/")[-1]))

    # Without names, only the sprites that are not there yet (delete one to render it again).
    chosen = {n: s for n, s in every.items()
              if (n.split("/")[-1] in args if args else not done(n))}
    with ThreadPoolExecutor(jobs) as pool:
        list(pool.map(lambda item: build(item[0], item[1], samples), chosen.items()))
    print(f"{len(chosen)} of {len(every)} pieces" + ("; now run lib/scripts/ink-debris.py for the collectable ones" if collect & set(chosen) else ""))


if __name__ == "__main__":
    main()
