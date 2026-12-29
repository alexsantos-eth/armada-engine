#!/usr/bin/env python3
# vox_glove.py — the clay glove that shows where to touch the screen, animated with Blender: one hand
# modelled from the kit's shapes and posed on every frame of a tap, from hovering over the glass to
# pressing it with its fingertip bent.
#
#   python3 vox_glove.py                  renders every frame onto lib/assets/hand/glove/tap_<n>.png
#   python3 vox_glove.py 0 7              only those frames
#
# The fingertip that touches is always at TIP of the scene, so every frame lands on the same pixel of the
# canvas. lib/scripts/build-ui-icons.py glove inks the frames, packs them into content/ui/items/glove.png
# and leaves that point in the same place of every cell.
import math
import os
import sys

from vox_models import render
from vox_prefabs import SCALE, IDENTITY, blob, box, matmul, ring, rot_x, rot_y, stick

HERE = os.path.dirname(os.path.abspath(__file__))
TARGET = os.path.join(HERE, "..", "..", "..", "lib", "assets", "hand", "glove")

FRAMES = 8
TIP = (0, 14, 92)          # voxels: where the finger meets the glass
LEAN = math.radians(-28)   # how far the hand leans, wrist down to the right
CREAM, SHADE, RED, RED_DARK = "#fff3da", "#dcb98a", "#e0543a", "#b23c28"


def lerp(a, b, t):
    return a + (b - a) * t


def finger(points, widths):
    """A smooth finger through `points`, a round joint as wide as the finger at each."""
    out = [stick(a, b, (widths[k] + widths[k + 1]) / 2, CREAM, 0.6) for k, (a, b) in enumerate(zip(points, points[1:]))]
    return out + [blob(*p, d, d, d, CREAM) for p, d in zip(points, widths)]


def glove(press):
    """The hand in its own axes (finger up along z, its back towards +x) and where its fingertip is."""
    out = [box(-1, 0, -16, 18, 30, 27, CREAM, 8.5)]
    # the index finger: straight in the air, its last joint giving way on the glass
    give = 5.5 * max(0.0, (press - 0.55) / 0.45)
    root, knuckle, joint = (0.5, 9.5, 6), (1.2, 9.8, 17.5), (1.5 - give * 0.3, 9.6, 25.5)
    tip = (1.5 + give * 0.9, 9.4, 33 - give * 0.45)
    out += finger([root, knuckle, joint, tip], (11.4, 11, 10.7, 10.7))
    # the other three, folded away from us into the palm: they leave the back of the hand, bend at the
    # knuckle and go down behind it, so from here only the knuckles show, one with the back
    for y, z, d in ((0.6, 9.5, 11), (-6.4, 8, 10.6), (-12, 4.8, 9)):
        out += finger([(-1.5, y, 0), (0.5, y, z), (-9, y, z + 0.5), (-12, y, z - 11)], (d, d, d, d * 0.9))
    # the thumb, out to the side
    out += finger([(0, 11, -8), (1, 18, -2), (1, 21, 7.5)], (12, 11.2, 10.6))
    # the three seams on its back
    for y, top in ((5.4, 4), (-1.4, 3), (-7.6, 0.6)):
        out.append(stick((7.9, y * 0.75, -8), (7.9, y, top), 2.2, SHADE, 1))
    # the cuff: a flared sleeve with its rolled rim
    out += [stick((0, 0, -27), (0, 0, -17), 25, RED, 3), stick((0, 0, -20), (0, 0, -15), 22, RED_DARK, 2)]
    out += ring((0, 0, -27.5), (12.4, 13.6), 7, RED, "xy", 14)
    end = (tip[0], tip[1], tip[2] + 5.3)
    return out, end


def posed(press):
    """The shapes of the hand `press` (0 hovering … 1 on the glass) of the way down, its fingertip over TIP."""
    shapes, end = glove(press)
    tilt = math.radians(lerp(14, -30, press))        # leans back in the air, comes down on its fingertip
    turn = matmul(rot_x(LEAN), rot_y(tilt))
    size = lerp(1.1, 0.96, press)                    # nearer to the eye in the air
    away = lerp(9, 0, press)                         # and off the glass, back along the hand
    back = (0, math.sin(LEAN) * away, -math.cos(LEAN) * away)

    def spin(p):
        return tuple(sum(turn[i][k] * p[k] for k in range(3)) for i in range(3))
    at = spin(end)
    out = []
    for b in shapes:
        c = spin(tuple(v / SCALE for v in b["c"]))
        out.append(dict(b, c=tuple(((c[i] - at[i]) * size + TIP[i] + back[i]) * SCALE for i in range(3)),
                        h=tuple(v * size for v in b["h"]), r=b["r"] * size,
                        rot=matmul(turn, b.get("rot") or IDENTITY)))
    return out


def main(args):
    os.makedirs(TARGET, exist_ok=True)
    os.environ["VOX_VIEW"] = "front"
    for n in [int(a) for a in args] or range(FRAMES):
        render(os.path.join(TARGET, f"tap_{n}.png"), posed(n / (FRAMES - 1)), (1, 1, 1))


if __name__ == "__main__":
    main(sys.argv[1:])
