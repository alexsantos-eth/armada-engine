#!/usr/bin/env python3
# deer_render.py — the stag's sheets: the player's own clay renderer, drawn as a four-legged deer.
#
# Like the hen (chicken_render.py), the stag is a handful of rounded boxes blended into one soft clay
# toy by player_render.py, and it uses the player's sheet grid (frames and sixteen facings). Unlike
# her it walks on four legs, so the walk and idle poses are its own: a trot (each front leg moves
# with the opposite hind leg) and a grazing cycle (the neck lowers, the head reaches the grass).
#
#   python3 deer_render.py --cell idle 12 0 out.png    one cell, for looking at
#   python3 deer_render.py [idle|walk ...]             the sheets → lib/assets/deer/*.png
import json
import math
import os
import sys
from concurrent.futures import ProcessPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "player"))

import monkey                    # noqa: E402
import player_render as pr       # noqa: E402
import player_walk as pw         # noqa: E402
from PIL import Image            # noqa: E402

ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
SIDECARS = os.path.join(ROOT, "lib", "assets", "deer")

COAT = "#b07a4a"
BELLY = "#e6d2ad"       # belly, rump patch, tail, muzzle, ear lining
DARKER = "#8a5a35"      # lower legs and the back of the neck
HOOF = "#3a2a20"
ANTLER = "#e3d3b0"
EYE = "#1b1512"

pr.MATERIAL[COAT] = ((0.690, 0.465, 0.265), 0.10, 18.0)
pr.MATERIAL[BELLY] = ((0.900, 0.810, 0.655), 0.10, 18.0)
pr.MATERIAL[DARKER] = ((0.540, 0.350, 0.200), 0.10, 18.0)
pr.MATERIAL[HOOF] = ((0.150, 0.110, 0.085), 0.14, 24.0)
pr.MATERIAL[ANTLER] = ((0.890, 0.810, 0.660), 0.12, 20.0)
pr.MATERIAL[EYE] = ((0.075, 0.060, 0.058), 0.16, 26.0)
pr.LOCKS[:] = []

# Figure units (the monkey's) scaled by K onto a cell of the player's own canvas, so the deer has
# the player's resolution per unit. The figure is shifted back so its middle sits over the feet.
K = 0.38
WINDOW = (384, 72, 256, 232)        # its cell on the canvas: x, y, width, height; feet at (512, 256)
DENSITY = 2                         # pixels per unit the packer keeps, as the stag is drawn about twice its size
SHIFT = -64                         # figure units the whole deer moves along x

HIP_Z = 112                         # where the legs hang from the body
NECK_BASE = (84, 178)               # x, z of the neck's pivot on the shoulders
NECK_LEN = 120
UP = math.radians(-50)              # the neck's swing when the head is held up
HEAD_TILT = math.radians(38)        # how far the head is bent down from the neck's line

LEG_SWING = math.radians(26)
BOB = 6 * K
FOOT_LIFT = 12 * K
SQUASH = 3 * K
FRAMES = 8


class Joint(pw.Part):
    """A Part turned by a chain of pitches, each about its own pivot (x, z), the first one first."""

    def __init__(self, spec, chain=()):
        cx, cy, z0, hx, hy, hz, color, r = spec
        super().__init__(cx, cy, z0, hx, hy, hz, color, r)
        self.chain = [(pivot, angle) for pivot, angle in chain if angle]

    def world(self, p, yaw, lift):
        x, y, z = p[0] + self.c[0], p[1] + self.c[1], p[2] + self.c[2]
        for (px, pz), angle in self.chain:
            dx, dy, dz = pw.rot_pitch((x - px, y, z - pz), angle)
            x, y, z = dx + px, dy, dz + pz
        x, y, z = pw.rot_yaw((x, y, z), yaw)
        return (x, y, z + lift)

    def normal(self, n, yaw):
        for _, angle in self.chain:
            n = pw.rot_pitch(n, angle)
        return pw.rot_yaw(n, yaw)


def scaled(spec):
    return (*(v * K for v in spec[:6]), spec[6], spec[7] * K)


def joint(spec, chain=()):
    """A joint from a spec in figure units: moved by SHIFT, scaled by K, its pivots too."""
    x, y, z, hx, hy, hz, color, r = spec
    return Joint(scaled((x + SHIFT, y, z, hx, hy, hz, color, r)),
                 [(((px + SHIFT) * K, pz * K), a) for (px, pz), a in chain])


def leg(x, side):
    """One leg at `x` (forward) on `side`: a thigh that tapers into a darker shank, and the hoof."""
    return [
        (x, side * 32, 66, 22, 20, 52, COAT, 20),
        (x + 3, side * 32, 14, 12, 12, 40, DARKER, 11),
        (x + 7, side * 32, 0, 17, 13, 10, HOOF, 10),
    ]


def body(squash=0.0):
    s = squash / K
    return [
        (-10, 0, 96, 104 + s, 58 + s, 60 - s, COAT, 54),
        (4, 0, 92, 94 + s, 50 + s, 26 - s, BELLY, 24),      # the pale belly
        (-114, 0, 124, 18, 40, 38, BELLY, 17),              # the rump patch
        (-126, 0, 160, 11, 9, 17, BELLY, 9),                # the short tail
        (62, 0, 100, 44, 52, 56 - s, COAT, 44),             # the chest
    ]


def neck_and_head():
    """The neck lying forward from its base (so one swing about the base lifts or lowers it) and
    the head bent down from its end. Returns (neck parts, head parts); the head's own chain gets
    the extra tilt about the neck's tip."""
    bx, bz = NECK_BASE
    neck = [
        (bx + 36, 0, bz - 26, 84, 28, 28, COAT, 26),
        (bx + 20, 0, bz + 8, 64, 17, 14, DARKER, 13),               # the dark crest
        (bx + 56, 0, bz - 32, 48, 19, 9, BELLY, 9),                  # the pale throat
    ]
    tx = bx + NECK_LEN
    head = [
        (tx + 4, 0, bz - 30, 38, 33, 30, COAT, 28),                 # skull
        (tx + 46, 0, bz - 28, 28, 22, 21, BELLY, 19),                # muzzle
        (tx + 70, 0, bz - 16, 8, 11, 8, HOOF, 7),                    # nose
    ]
    for side in (-1, 1):
        head += [
            (tx + 16, side * 22, bz + 6, 6, 5, 8, EYE, 5),             # eye
            (tx - 30, side * 24, bz + 8, 10, 22, 12, COAT, 10),       # ear, flared out
            (tx - 28, side * 28, bz + 10, 6, 17, 8, BELLY, 6),        # its lining
            # the antler: a main beam up and back with two tines and a brow tine
            (tx - 26, side * 14, bz + 22, 6, 6, 48, ANTLER, 5),
            (tx - 20, side * 14, bz + 54, 18, 5, 5, ANTLER, 4),
            (tx - 32, side * 22, bz + 40, 5, 12, 5, ANTLER, 4),
            (tx - 20, side * 12, bz + 24, 20, 5, 5, ANTLER, 4),
        ]
    return neck, head, (tx, bz)


def deer_parts(phase=None, dip=0.0, ear=0.0):
    """The deer's parts. `phase` is the trot's (0–1) or None standing; `dip` (0–1) lowers the head
    to the grass."""
    walking = phase is not None
    s = math.sin(2 * math.pi * phase) if walking else 0.0
    lift = BOB * (1 + math.cos(4 * math.pi * phase)) / 2 if walking else 0.0
    squash = SQUASH * (1 - math.cos(4 * math.pi * phase)) / 2 if walking else 0.0
    parts = []
    for side in (-1, 1):
        for x, front in ((74, 1), (-76, -1)):
            k = side * front
            forward = k * math.cos(2 * math.pi * phase) if walking else 0.0
            raise_by = FOOT_LIFT * max(0.0, forward)
            for spec in leg(x, side):
                parts.append((joint(spec, [((x, HIP_Z), k * LEG_SWING * s)]), raise_by))
    for spec in body(squash):
        parts.append((joint(spec), lift))
    swing = UP + math.radians(95) * dip
    base = [(NECK_BASE, swing)]
    neck, head, tip = neck_and_head()
    for spec in neck:
        parts.append((joint(spec, base), lift))
    tilt = HEAD_TILT - math.radians(14) * dip
    for spec in head:
        parts.append((joint(spec, [(tip, tilt)] + base), lift))
    return parts


# The deer's pieces do not use monkey's modules; the render only needs poses_of.
_poses_of = pr.poses_of

# Standing about: lowering the head to graze, chewing, lifting it to look round.
GRAZE = (0.0, 0.35, 0.95, 1.0, 0.92, 0.95, 0.4, 0.0)


def poses_of(name, frames):
    if name == "idle":
        return lambda row, column: (deer_parts(None, GRAZE[column % len(GRAZE)]), pw.facing_yaw(row))
    if name == "walk":
        def walk(row, column):
            phase = None if column == 0 else (column - 1) / pw.FRAMES
            return deer_parts(phase), pw.facing_yaw(row)
        return walk
    return _poses_of(name, frames)


pr.poses_of = poses_of
pr.OUT_SCALE = 1.0
monkey.HIP = (0, HIP_Z * K)

_grid_of = pr.grid_of


def grid_of(name):
    """Its own cell, with the player's frame count and facings."""
    _, frames, rows = _grid_of(name)
    return WINDOW, frames, rows


pr.grid_of = grid_of


def sheet(name):
    """The sheet unlit (colour with its crowding) and the normal map the game lights it from."""
    cell, frames, rows = pr.grid_of(name)
    w, h = round(cell[2] * pr.OUT_SCALE), round(cell[3] * pr.OUT_SCALE)
    jobs = [(name, r, c) for r in range(rows) for c in range(frames)]
    os.makedirs(SIDECARS, exist_ok=True)
    for mode, suffix in (("unlit", ""), ("normals", ".normal")):
        os.environ["ARMADA_RENDER"] = mode
        image = Image.new("RGBA", (w * frames, h * rows), (0, 0, 0, 0))
        with ProcessPoolExecutor() as pool:
            for row, column, pixels in pool.map(pr.render_cell, jobs, chunksize=2):
                image.paste(Image.fromarray(pixels, "RGBA"), (column * w, row * h))
        image.save(os.path.join(SIDECARS, "%s%s.png" % (name, suffix)), optimize=True)
    os.environ.pop("ARMADA_RENDER", None)
    with open(os.path.join(pr.SHEETS, name + ".json"), encoding="utf-8") as file:
        grid = json.load(file)
    grid["cell"] = [WINDOW[0], WINDOW[1] - pr.CANVAS_TOP, WINDOW[2], WINDOW[3]]
    grid["gap"] = 0.0
    grid["density"] = DENSITY
    grid.pop("ink", None)
    with open(os.path.join(SIDECARS, name + ".json"), "w", encoding="utf-8") as file:
        json.dump(grid, file, indent=2)
        file.write("\n")
    print("ok", name, image.size, flush=True)


def main():
    args = sys.argv[1:]
    if args and args[0] == "--cell":
        name, row, column, path = args[1], int(args[2]), int(args[3]), args[4]
        mode = os.environ.get("ARMADA_RENDER")
        Image.fromarray(pr.render_cell((name, row, column))[2], "RGBA").save(path)
        return
    for name in args or ["idle", "walk"]:
        sheet(name)


if __name__ == "__main__":
    main()
