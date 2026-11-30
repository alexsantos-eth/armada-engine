#!/usr/bin/env python3
# chicken_render.py — the hen's sheets: the player's own clay renderer, drawn as a plump round hen.
#
# The hen is built like the monkey (monkey.py): a handful of rounded boxes blended into one soft clay
# toy by player_render.py, posed by the player's own sheet generators (player_walk.py, player_idle.py),
# so she moves with the player's timing and uses the player's sheet grid. She is drawn bigger than a
# chicken in figure space (about the monkey's height) and the game draws her smaller, like the other
# animals. Wings are fixed to the body; the legs are the walk's swinging limbs.
#
#   python3 chicken_render.py --cell idle 12 0 out.png    one cell, for looking at
#   python3 chicken_render.py --colour brown --cell walk 3 2 out.png
#   python3 chicken_render.py [idle|walk ...]             the white hen's sheets → lib/painted/chicken_*.png
#   python3 chicken_render.py --colour brown [idle|walk]  the brown one's → lib/painted/hen_*.png
#                                                         (their grids are the player's: lib/assets/{chicken,hen}/*.json)
import json
import math
import os
import sys
from concurrent.futures import ProcessPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
PLAYER = os.path.join(HERE, "..", "player")
sys.path.insert(0, PLAYER)

import monkey                    # noqa: E402
import player_idle as pi         # noqa: E402
import player_render as pr       # noqa: E402
import player_walk as pw         # noqa: E402
from PIL import Image            # noqa: E402

ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
PAINTED = os.path.join(ROOT, "lib", "painted")
NAME = "chicken"      # white; the brown one is "hen"
SIDECARS = os.path.join(ROOT, "lib", "assets", NAME)

FEATHER = "#f3eee2"
SHADOW = "#d9d0bd"      # wings and tail: a warmer, deeper cream
COMB = "#d6402f"
BEAK = "#f0a52b"
LEGS = "#e7a02e"
EYE = "#1b1512"

COLOURS = {
    # name: (feather, wing/tail)
    "white": (((0.945, 0.925, 0.870), 0.12, 20.0), ((0.880, 0.845, 0.760), 0.12, 20.0)),
    "brown": (((0.690, 0.400, 0.215), 0.12, 20.0), ((0.590, 0.320, 0.175), 0.12, 20.0)),
    "speckled": (((0.800, 0.640, 0.420), 0.12, 20.0), ((0.420, 0.300, 0.220), 0.12, 20.0)),
}


def use_colour(name):
    body, shade = COLOURS[name]
    pr.MATERIAL[FEATHER] = body
    pr.MATERIAL[SHADOW] = shade


pr.MATERIAL[COMB] = ((0.840, 0.215, 0.160), 0.14, 24.0)
pr.MATERIAL[BEAK] = ((0.960, 0.640, 0.150), 0.14, 24.0)
pr.MATERIAL[LEGS] = ((0.900, 0.600, 0.150), 0.12, 22.0)
pr.MATERIAL[EYE] = ((0.075, 0.060, 0.058), 0.16, 26.0)
pr.LOCKS[:] = []
use_colour("white")
monkey.HIP = (0, 62)
monkey.SHOULDER = (0, 120)


def leg(side):
    """A thin yellow leg that runs up into the body, and a flat three-toed foot."""
    return [
        (2, side * 30, 8, 10, 10, 54, LEGS, 9),
        (20, side * 30, 0, 26, 13, 6, LEGS, 6),
    ]


def arm(side):
    return []


def body(breath=0.0, squash=0.0):
    """The plump body, a rounder breast forward, the wings folded on its sides and the tail up behind."""
    b, s = breath, squash
    parts = [
        (-8, 0, 56, 82 + b + s, 64 + b + s, 58 + b / 2 - s, FEATHER, 56),
        (36, 0, 70, 46 + b, 52 + b, 52 - s, FEATHER, 46),
    ]
    for side in (-1, 1):
        parts.append((-14, side * 52, 72, 48, 20, 34 - s, SHADOW, 19))
    for x, z, h in ((-94, 104, 34), (-100, 84, 26)):
        parts.append((x, 0, z, 17, 18, h, SHADOW, 17))
    return parts


def head(rise=0.0, reach=0.0):
    """The head; `rise` lifts it and `reach` pushes it forward (a peck is both, down and out)."""
    z = 128 + rise
    parts = [
        (60, 0, z, 44, 38, 44, FEATHER, 38),
        (104, 0, z + 28, 22, 13, 9, BEAK, 8),           # the beak
        (98, 0, z + 6, 8, 9, 16, COMB, 8),               # the wattle
        (76, 0, z + 82, 11, 11, 15, COMB, 10),           # the comb: three beads
        (60, 0, z + 86, 13, 11, 22, COMB, 11),
        (44, 0, z + 80, 10, 10, 14, COMB, 9),
    ]
    for side in (-1, 1):
        parts.append((96, side * 30, z + 42, 7, 6, 11, EYE, 6))
    return [(p[0] + reach, *p[1:]) for p in parts]


# The figure above is drawn about the monkey's size; the sheet shows it K times as big, on a small
# cell of the player's own canvas, so a hen has the player's resolution per unit and the game draws
# her at her sheet's size (her cell is not the player's). Her walk's bob, lift and squash scale too.
K = 0.30
WINDOW = (448, 160, 128, 136)       # her cell on the canvas: x, y, width, height; its feet at (512, 256)
pr.OUT_SCALE = 1.0
pw.BOB, pw.FOOT_LIFT, pw.SQUASH = pw.BOB * K, pw.FOOT_LIFT * K, pw.SQUASH * K
monkey.HIP, monkey.SHOULDER = (0, 62 * K), (0, 120 * K)


def small(parts):
    return [(*(v * K for v in p[:6]), p[6], p[7] * K) for p in parts]


monkey.leg = lambda side: small(leg(side))
monkey.arm = lambda side: []
monkey.body = lambda breath=0.0, squash=0.0: small(body(breath / K, squash / K))
monkey.head = lambda rise=0.0: small(head(rise / K))
monkey.tail = lambda sway=0.0: []

_grid_of = pr.grid_of


def grid_of(name):
    """Her own cell, with the player's frame count and facings."""
    _, frames, rows = _grid_of(name)
    return (WINDOW[0], WINDOW[1], WINDOW[2], WINDOW[3]), frames, rows


pr.grid_of = grid_of


# Standing about, the hen pecks the ground: 0 is the head up, 1 is the beak on the grass.
PECK = (0.0, 0.0, 0.5, 1.0, 0.25, 0.9, 0.3, 0.0)


def idle_pose(row, column, frames):
    """Standing still: the legs and the body stay put and the head dips to the ground and back."""
    yaw = pw.facing_yaw(row)
    dip = PECK[column % len(PECK)]
    parts = [(pi.IdlePart(*p), 0.0) for side in (-1, 1) for p in monkey.leg(side)]
    parts += [(pi.IdlePart(*p), 0.0) for p in monkey.body()]
    parts += [(pi.IdlePart(*p), 0.0) for p in small(head(-88.0 * dip, 40.0 * dip))]
    return parts, yaw


_poses_of = pr.poses_of


def poses_of(name, frames):
    if name == "idle":
        return lambda row, column: idle_pose(row, column, frames)
    return _poses_of(name, frames)


pr.poses_of = poses_of


def sheet(name):
    """Her sheet: unlit (the colour with its crowding), and beside it the normal map the game lights
    it from; with --lit the old sheet, lit by the baked sun, and no map."""
    cell, frames, rows = pr.grid_of(name)
    w, h = round(cell[2] * pr.OUT_SCALE), round(cell[3] * pr.OUT_SCALE)
    jobs = [(name, r, c) for r in range(rows) for c in range(frames)]
    os.makedirs(PAINTED, exist_ok=True)
    for mode, suffix in (("lit", ""),) if LIT else (("unlit", ""), ("normals", ".normal")):
        os.environ["ARMADA_RENDER"] = mode
        image = Image.new("RGBA", (w * frames, h * rows), (0, 0, 0, 0))
        with ProcessPoolExecutor() as pool:
            for row, column, pixels in pool.map(pr.render_cell, jobs, chunksize=2):
                image.paste(Image.fromarray(pixels, "RGBA"), (column * w, row * h))
        image.save(os.path.join(PAINTED, "%s_%s%s.png" % (NAME, name, suffix)), optimize=True)
    os.environ.pop("ARMADA_RENDER", None)
    os.makedirs(SIDECARS, exist_ok=True)
    with open(os.path.join(pr.SHEETS, name + ".json"), encoding="utf-8") as file:
        grid = json.load(file)
    grid["cell"] = [WINDOW[0], WINDOW[1] - pr.CANVAS_TOP, WINDOW[2], WINDOW[3]]
    grid["gap"] = 0.0
    grid.pop("ink", None)
    with open(os.path.join(SIDECARS, name + ".json"), "w", encoding="utf-8") as file:
        json.dump(grid, file, indent=2)
        file.write("\n")
    print("ok", name, image.size, flush=True)


LIT = "--lit" in sys.argv


def main():
    global NAME, SIDECARS
    args = [a for a in sys.argv[1:] if a != "--lit"]
    if "--colour" in args:
        i = args.index("--colour")
        use_colour(args[i + 1])
        if args[i + 1] == "brown":
            NAME = "hen"
            SIDECARS = os.path.join(ROOT, "lib", "assets", NAME)
        del args[i:i + 2]
    if args and args[0] == "--cell":
        name, row, column, path = args[1], int(args[2]), int(args[3]), args[4]
        Image.fromarray(pr.render_cell((name, row, column))[2], "RGBA").save(path)
        return
    for name in args or ["idle", "walk"]:
        sheet(name)


if __name__ == "__main__":
    main()
