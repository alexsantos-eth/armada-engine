#!/usr/bin/env python3
# vox_turrets.py — the towers that aim, taken apart: the tower without its machine, and the machine alone
# turned to TURNS directions, loaded and just loosed. The game draws the tower and, over it, the machine
# that looks at the raider it shoots (lib/src/combat/turret.rs).
#
#   python3 vox_turrets.py                    → every sprite that is not there yet
#   python3 vox_turrets.py dart_tower_2       → those of that tower, again
#
# Writes lib/assets/turret/<tower>_body/ and lib/assets/turret/<tower>_<loaded|loosed>_<turn>/. Turn 0 looks
# along the model's +x (down-right on screen) and each one goes a sixteenth of a circle towards +y. All of
# them share the canvas of the whole tower, so they line up when drawn at the same foot.
import math
import os
import sys
from concurrent.futures import ThreadPoolExecutor

import asset_tree
from vox_buildings import METALS, amber_spire, boulder_tower, dart_tower, flame_tower, mended_ship
from vox_models import render
from vox_prefabs import PIECES, catapult, crossbow, fire_bowl, posed, rot_z, spire_head

TURNS = 16
SAMPLES = 32             # as the debris: at the size of the game nobody tells it from more
TILES = {"ship": (2, 2, 2)}  # the canvas of what is not one tile wide and two blocks tall
MACHINES = {
    "dart_tower": (dart_tower, "crossbow", crossbow),
    "boulder_tower": (boulder_tower, "catapult", catapult),
    "flame_tower": (flame_tower, "fire_bowl", fire_bowl),
    "amber_spire": (amber_spire, "spire_head", spire_head),
    "ship": (mended_ship, "crossbow", crossbow),
}
POSES = {"loaded": False, "loosed": True}


def sprites(kind, level):
    """{asset: its shapes} of a tower of that level."""
    tower, piece, machine = MACHINES[kind]
    body, place = tower(level, bare=True)
    color = PIECES[piece][1][METALS[level - 1]]
    out = {f"turret/{kind}_{level}_body": body}
    for pose, loosed in POSES.items():
        for turn in range(TURNS):
            spin = rot_z(turn * math.tau / TURNS)
            out[f"turret/{kind}_{level}_{pose}_{turn:02}"] = posed(machine(color, loosed), spin, *place)
    return out


def build(item):
    asset, boxes = item
    tiles = TILES.get(asset.split("/")[1].rsplit("_", 3 if "_lo" in asset else 2)[0], (1, 1, 2))
    os.makedirs(asset_tree.folder(asset), exist_ok=True)
    render(asset_tree.sprite(asset), boxes, tiles, SAMPLES)
    asset_tree.write_data(asset, tiles)


def main(names):
    chosen = {}
    for kind in MACHINES:
        for level in (2, 3) if kind == "ship" else (1, 2, 3):
            for asset, boxes in sprites(kind, level).items():
                if f"{kind}_{level}" in names or (not names and not os.path.exists(asset_tree.sprite(asset))):
                    chosen[asset] = boxes
    with ThreadPoolExecutor(4) as pool:
        list(pool.map(build, chosen.items()))
    print(f"{len(chosen)} turret sprites")


if __name__ == "__main__":
    main(sys.argv[1:])
