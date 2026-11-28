#!/usr/bin/env python3
# tanuki_render.py — the merchant's sheets: the player's own monkey, dressed as a tanuki.
#
# The tanuki is monkey.py's figure with the very same body, head, arms and legs (so it has the player's
# round, soft toy shape and moves with the player's poses), recoloured and given a few extra boxes:
# dark mask round the eyes, a dark nose, dark round ears, dark paws and a straw hat with a red band.
# There is no tail. The sheets are drawn by player_render.py's clay renderer from the same sheet
# generators (player_walk.py, player_idle.py) and use the player's sheet grid, so the merchant is
# drawn exactly as big as the player.
#
#   python3 tanuki_render.py --cell idle 12 0 out.png    one cell, for looking at
#   python3 tanuki_render.py [idle|walk ...]             the sheets → lib/painted/merchant_*.png
#                                                        and lib/assets/merchant/*.json (the player's)
import json
import math
import os
import shutil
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
SIDECARS = os.path.join(ROOT, "lib", "assets", "merchant")

STRAW = "#e3c06a"
RIBBON = "#b8402f"
monkey.STRAW, monkey.RIBBON = STRAW, RIBBON

# The merchant is golden yellow with cream and amber details and a brown straw hat; TANUKI_COLOURS=brown
# draws the earlier brown one, grey a grey-and-white one and orange a deeper orange.
COLOURS = os.environ.get("TANUKI_COLOURS", "yellow")
GREY = COLOURS == "grey"
NAME = "merchant"
if COLOURS == "yellow":
    pr.MATERIAL[monkey.FUR] = ((0.980, 0.800, 0.250), 0.10, 18.0)
    pr.MATERIAL[monkey.DARK] = ((0.870, 0.590, 0.150), 0.12, 20.0)
    pr.MATERIAL[monkey.FACE] = ((1.000, 0.960, 0.800), 0.12, 22.0)
elif COLOURS == "orange":
    pr.MATERIAL[monkey.FUR] = ((0.960, 0.660, 0.260), 0.10, 18.0)
    pr.MATERIAL[monkey.DARK] = ((0.780, 0.400, 0.150), 0.12, 20.0)
    pr.MATERIAL[monkey.FACE] = ((1.000, 0.930, 0.720), 0.12, 22.0)
elif GREY:
    pr.MATERIAL[monkey.FUR] = ((0.720, 0.735, 0.760), 0.10, 18.0)
    pr.MATERIAL[monkey.DARK] = ((0.340, 0.345, 0.360), 0.12, 20.0)
    pr.MATERIAL[monkey.FACE] = ((0.900, 0.905, 0.920), 0.12, 22.0)
else:
    pr.MATERIAL[monkey.FUR] = ((0.820, 0.660, 0.490), 0.10, 18.0)
    pr.MATERIAL[monkey.DARK] = ((0.560, 0.430, 0.340), 0.12, 20.0)
    pr.MATERIAL[monkey.FACE] = ((1.000, 0.950, 0.840), 0.12, 22.0)
pr.MATERIAL[STRAW] = ((0.480, 0.300, 0.170), 0.10, 18.0)     # a brown straw hat
pr.MATERIAL[RIBBON] = ((0.780, 0.250, 0.185), 0.10, 18.0)
pr.LOCKS[:] = []                 # no tuft of hair: the hat covers the head

_leg, _arm, _head = monkey.leg, monkey.arm, monkey.head


def _paws(parts):
    """The light feet, hands and toes turn dark: a tanuki's paws."""
    return [(*p[:6], monkey.DARK, p[7]) if p[6] in (monkey.FACE, monkey.SHADE) else p for p in parts]


def leg(side):
    return _paws(_leg(side))


def arm(side):
    return [p for p in _paws(_arm(side)) if tuple(p[3:6]) != pr.KNUCKLES]


def head(rise=0.0):
    z = monkey.HEAD + rise
    parts = []
    for p in _head(rise):
        if p[6] == monkey.FUR and abs(p[1]) > 60:           # the ears: dark, and without the pale lobe
            parts.append((*p[:6], monkey.DARK, p[7]))
        elif p[6] == monkey.FACE and abs(p[1]) > 60:
            continue
        else:
            parts.append(p)
    for side in (-1, 1):                                   # the mask round each eye
        parts.append((80, side * 27, z + 46, 12, 25, 34, monkey.DARK, 12))
    parts.append((92, 0, z + 20, 8, 15, 7, monkey.EYE, 7))   # the nose
    parts += [
        (2, 0, z + 114, 88, 96, 8, STRAW, 8),             # the straw hat: brim,
        (2, 0, z + 124, 48, 52, 7, RIBBON, 6),               # red band
        (2, 0, z + 126, 46, 50, 20, STRAW, 18),              # and crown
    ]
    return parts


monkey.leg, monkey.arm, monkey.head = leg, arm, head
monkey.tail = lambda sway=0.0: []


LEAN = 7.0              # degrees the body leans to each side in the idle sway


def idle_pose(row, column, frames):
    """Standing still: the legs stay planted and the whole upper body (body, head, hat and both arms,
    which do not move on it) rolls from one side to the other and back once per cycle."""
    yaw = pw.facing_yaw(row)
    roll = math.radians(LEAN) * math.sin(math.tau * column / frames)
    joint = (0.0, monkey.HIP[1])                    # the lean pivots about the hips (y, z)
    parts = []
    for side in (-1, 1):
        parts += [(pi.IdlePart(*p), 0.0) for p in monkey.leg(side)]
    upper = monkey.body() + monkey.head()
    for side in (-1, 1):
        upper += monkey.arm(side)
    parts += [(pi.IdlePart(*p, shoulder=joint, raise_by=roll), 0.0) for p in upper]
    return parts, yaw


_poses_of = pr.poses_of


def poses_of(name, frames):
    if name == "idle":
        return lambda row, column: idle_pose(row, column, frames)
    return _poses_of(name, frames)


pr.poses_of = poses_of


def sheet(name):
    cell, frames, rows = pr.grid_of(name)
    w, h = round(cell[2] * pr.OUT_SCALE), round(cell[3] * pr.OUT_SCALE)
    image = Image.new("RGBA", (w * frames, h * rows), (0, 0, 0, 0))
    jobs = [(name, r, c) for r in range(rows) for c in range(frames)]
    with ProcessPoolExecutor() as pool:
        for row, column, pixels in pool.map(pr.render_cell, jobs, chunksize=2):
            image.paste(Image.fromarray(pixels, "RGBA"), (column * w, row * h))
    os.makedirs(PAINTED, exist_ok=True)
    image.save(os.path.join(PAINTED, "%s_%s.png" % (NAME, name)), optimize=True)
    os.makedirs(SIDECARS, exist_ok=True)
    shutil.copy(os.path.join(pr.SHEETS, name + ".json"), os.path.join(SIDECARS, name + ".json"))
    print("ok", name, image.size, flush=True)


def main():
    if len(sys.argv) > 1 and sys.argv[1] == "--cell":
        name, row, column, path = sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[5]
        Image.fromarray(pr.render_cell((name, row, column))[2], "RGBA").save(path)
        return
    for name in sys.argv[1:] or ["idle", "walk"]:
        sheet(name)


if __name__ == "__main__":
    main()
