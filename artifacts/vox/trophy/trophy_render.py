#!/usr/bin/env python3
# trophy_render.py — the spinning trophy's sheet: a gold cup on a wooden plinth, drawn with the
# player's own clay renderer (player_render.py) and turned a full circle over the sheet's frames.
#
#   python3 trophy_render.py --cell 0 out.png   one frame, for looking at
#   python3 trophy_render.py                    the sheet and its normal map → lib/assets/trophy/spin*
import json
import math
import os
import sys
from concurrent.futures import ProcessPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "player"))

import player_idle as pi         # noqa: E402
import player_render as pr       # noqa: E402
from PIL import Image            # noqa: E402

ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
OUT = os.path.join(ROOT, "lib", "assets", "trophy")
NAME = "spin"
FRAMES = 24

GOLD = "#e8b630"
BRIGHT = "#fbd75a"
WOOD = "#5b3a22"
RUBY = "#d71f2e"

pr.MATERIAL[GOLD] = ((0.930, 0.690, 0.170), 0.34, 36.0)
pr.MATERIAL[BRIGHT] = ((0.990, 0.830, 0.330), 0.34, 36.0)
pr.MATERIAL[WOOD] = ((0.370, 0.220, 0.125), 0.10, 18.0)
pr.MATERIAL[RUBY] = ((0.840, 0.120, 0.180), 0.30, 34.0)
pr.LOCKS[:] = []

# Where the sheet's cell sits on the player's canvas (x, y, width, height); the feet stand at (512, 256).
WINDOW = (368, 24, 288, 284)
pr.OUT_SCALE = 0.5


def trophy():
    """Parts as (cx, cy, z0, hx, hy, hz, colour, rounding), the cup facing +x."""
    parts = [
        (0, 0, 0, 58, 58, 9, WOOD, 8),
        (0, 0, 16, 42, 42, 7, WOOD, 6),
        (0, 0, 28, 13, 13, 24, GOLD, 12),
        (0, 0, 54, 22, 22, 6, BRIGHT, 6),
        (0, 0, 70, 36, 36, 14, GOLD, 14),
        (0, 0, 92, 50, 50, 24, GOLD, 14),
        (0, 0, 134, 54, 54, 6, BRIGHT, 5),
        (46, 0, 100, 9, 11, 12, RUBY, 8),
        (0, 0, 144, 11, 11, 11, RUBY, 10),
    ]
    for side in (-1, 1):
        parts += [
            (0, side * 66, 98, 6, 8, 26, GOLD, 5),
            (0, side * 56, 118, 6, 14, 6, GOLD, 5),
            (0, side * 56, 92, 6, 14, 6, GOLD, 5),
        ]
    return parts


class Turned(pi.IdlePart):
    """A part turned a fixed angle about the cup's axis, so a centred box and its twin make an octagon."""

    def __init__(self, *args, turn):
        super().__init__(*args)
        self.turn = turn

    def world(self, p, yaw, lift):
        return super().world(p, yaw + self.turn, lift)

    def normal(self, n, yaw):
        return super().normal(n, yaw + self.turn)


def pose(row, column):
    yaw = 2 * math.pi * column / FRAMES
    parts = []
    for p in trophy():
        if p[0] == 0 and p[1] == 0 and p[3] >= 30:
            # a wide round part: eight turned boxes, a little smaller, blend into a disc
            q = (*p[:3], p[3] * 0.88, p[4] * 0.88, *p[5:])
            parts += [(Turned(*q, turn=k * math.pi / 16), 0.0) for k in range(8)]
        else:
            parts.append((pi.IdlePart(*p), 0.0))
    return parts, yaw


def cell():
    return (WINDOW[0], WINDOW[1], WINDOW[2], WINDOW[3])


def render_cell(job):
    row, column = job
    parts, yaw = pose(row, column)
    return row, column, pr.render(parts, yaw, cell())


def sheet():
    w, h = round(WINDOW[2] * pr.OUT_SCALE), round(WINDOW[3] * pr.OUT_SCALE)
    os.makedirs(OUT, exist_ok=True)
    jobs = [(0, c) for c in range(FRAMES)]
    for mode, suffix in (("unlit", ""), ("normals", ".normal")):
        os.environ["ARMADA_RENDER"] = mode
        image = Image.new("RGBA", (w * FRAMES, h), (0, 0, 0, 0))
        with ProcessPoolExecutor() as pool:
            for row, column, pixels in pool.map(render_cell, jobs, chunksize=2):
                image.paste(Image.fromarray(pixels, "RGBA"), (column * w, 0))
        image.save(os.path.join(OUT, "%s%s.png" % (NAME, suffix)))
    os.environ.pop("ARMADA_RENDER", None)
    grid = {
        "frames": FRAMES,
        "gap": 0.0,
        "cell": [WINDOW[0], WINDOW[1] - pr.CANVAS_TOP, WINDOW[2], WINDOW[3]],
        "facings": ["south"],
    }
    with open(os.path.join(OUT, NAME + ".json"), "w", encoding="utf-8") as file:
        json.dump(grid, file, indent=2)
        file.write("\n")
    print("ok", image.size, flush=True)


def main():
    args = sys.argv[1:]
    if args and args[0] == "--cell":
        Image.fromarray(render_cell((0, int(args[1])))[2], "RGBA").save(args[2])
        return
    sheet()


if __name__ == "__main__":
    main()
