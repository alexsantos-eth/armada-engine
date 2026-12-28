#!/usr/bin/env python3
# helper_model.py — the helpers of the camp: the same clay monkey as the raiders of enemy_model.py, with
# its round eyes and ears, warm fur and the clothes of its trade.
#
#   slinger  a leaf hood with a feather and a red scarf; throws the player's own way
#   healer   a wreath of flowers and a cream apron; pushes its cure out with the palm
#   mason    a yellow helmet, a leather apron and a hammer in the hand; swings it
#
# The sheets of each: `walk` and `strike` (its trade), and `idle`, `jump`, `climb` and `swim`, posed by the
# player's own generators, so a helper does all that the player does. They are drawn at a smaller share of the
# player's resolution than the raiders, and those four in 8 facings instead of 16.
#
#   python3 helper_model.py --cell healer walk 14 3 out.png    one cell, for looking at
#   python3 helper_model.py [slinger healer mason] [idle …]    the sheets → lib/assets/helper-<kind>/*.png
import math

import enemy_model as em
from enemy_model import ARM_R, BODY, HEAD, vp
import player_climb  # noqa: E402
import player_idle  # noqa: E402
import player_jump  # noqa: E402
import player_swim  # noqa: E402

K = 0.6
EYE, SPARK = "#2b2230", "#fff8ea"
LEAF, LEAF_DARK, LEAF_LIGHT = "#6fae3a", "#4c8f3a", "#93c94e"
RED, CREAM, PINK, WHITE, GOLD = "#d9463a", "#f6ecd4", "#f59ab8", "#fbf6ea", "#f4bd43"
LEATHER, LEATHER_DARK, HELMET, STEEL, WOOD = "#a8652f", "#7d4822", "#f6b62e", "#b9bec6", "#9a6a3c"


def around(count, radius, z, build, start=0.0):
    """`build(x, y, z, angle)` once for each of `count` points of a circle round the head or the chest."""
    out = []
    for i in range(count):
        a = math.radians(start + i * 360 / count)
        out += build(radius[0] * math.cos(a), radius[1] * math.sin(a), z, a)
    return out


def scarf(colour, dark):
    """A soft roll round the neck with its two ends hanging at the back."""
    roll = around(20, (12.4, 13.6), 26.5, lambda x, y, z, a: [vp.blob(x, y, z, 7.4, 7.4, 6.6, colour)])
    return roll + [vp.blob(-13, 3.4, 20.5, 5, 6.4, 13, dark, vp.rot_x(0.2)), vp.blob(-13.6, -3, 21.5, 5, 6, 11, colour, vp.rot_x(-0.2))]


def apron(colour, trim):
    """An apron over the belly, a pocket on it and its strap round the back."""
    front = [vp.blob(9.6, 0, 16.5, 14, 25, 19, colour), vp.blob(16, 0, 14, 3.4, 12, 7, trim)]
    return front + around(20, (14.8, 15.4), 20.5, lambda x, y, z, a: [vp.blob(x, y, z, 4, 4, 3.2, trim)] if x < 9 else [])


def slinger():
    hood = [vp.blob(-3, 0, 53, 33, 33, 13, LEAF), vp.blob(-9, 0, 56, 23, 25, 10, LEAF_DARK)]
    hood += around(9, (14.6, 16), 50.4, lambda x, y, z, a: [vp.blob(x, y, z, 10, 6.4, 5, LEAF_LIGHT if int(a * 9) % 2 else LEAF, vp.rot_z(a))], 20)
    feather = [vp.blob(-6, -9, 60, 5, 3.6, 15, RED, vp.rot_x(0.35)), vp.blob(-6, -12, 65, 3.6, 3, 8, CREAM, vp.rot_x(0.35))]
    pouch = [vp.blob(2, 15.5, 11, 10, 7, 9.6, LEATHER), vp.blob(2, 17.4, 14, 8, 4.6, 4, LEATHER_DARK)]
    return dict(paint=("#d9993f", "#fbe8c4", EYE, SPARK), shape={}, ears=(1.0, 0.0), arms=0, clip="throw",
                dress={HEAD: hood + feather, BODY: scarf(RED, "#b23428") + pouch})


def healer():
    def flower(x, y, z, a):
        petal = PINK if int(math.degrees(a)) % 80 == 0 else WHITE
        out = vp.moved([vp.blob(3.2 * math.cos(t), 3.2 * math.sin(t), 0, 4.2, 4.2, 3, petal) for t in
                        (math.radians(k * 72) for k in range(5))], x, y, z)
        return out + [vp.blob(x, y, z + 1.4, 3.4, 3.4, 3, GOLD)]
    leaves = around(18, (12.6, 14), 51.8, lambda x, y, z, a: [vp.blob(x, y, z, 7, 5, 4, LEAF, vp.rot_z(a + 0.9))])
    wreath = leaves + around(9, (12.6, 14), 54, flower)
    satchel = [vp.blob(-2, -15.5, 12, 11, 7, 10, LEATHER), vp.blob(-2, -18.6, 12, 5.6, 2, 2.2, RED), vp.blob(-2, -18.6, 12, 2.2, 2, 5.6, RED)]
    return dict(paint=("#c98f78", "#f7d2bd", EYE, SPARK), shape={}, ears=(1.0, 0.0), arms=0, clip="cast",
                dress={HEAD: wreath, BODY: apron(CREAM, "#8fc9b0") + satchel})


def mason():
    helmet = [vp.blob(-1, 0, 52.5, 31, 31, 17, HELMET), vp.blob(-1, 0, 59, 27, 6.4, 6, "#ffd15e")]
    helmet += around(26, (15.4, 15.8), 50.6, lambda x, y, z, a: [vp.blob(x, y, z, 6, 6, 3.6, "#dd9a1c")])
    helmet += [vp.blob(15.6, 0, 50.4, 8, 17, 3.6, "#dd9a1c")]
    hammer = [vp.stick((-7, -17, 4), (15, -17, 4), 4, WOOD, 1.4), vp.stick((14, -17, -3.4), (14, -17, 11.4), 8, STEEL, 2)]
    return dict(paint=("#8d6a55", "#f3d5ae", EYE, SPARK), shape={}, ears=(1.0, 0.0), arms=0, clip="claw",
                dress={HEAD: helmet, BODY: apron(LEATHER, LEATHER_DARK), ARM_R: hammer})


em.KINDS = {"slinger": slinger, "healer": healer, "mason": mason}
em.FOLDER = "helper-%s"
em.K = K
del em.COLUMNS["fall"]
em.PLAYER_POSES = {
    "idle": lambda column, yaw: player_idle.pose(column / player_idle.FRAMES, yaw),
    "jump": lambda column, yaw: player_jump.pose(column),
    "climb": lambda column, yaw: player_climb.pose(column),
    "swim": lambda column, yaw: player_swim.pose(column),
}
em.TURNS = dict.fromkeys(em.PLAYER_POSES, 2)
em.COLUMNS.update(idle=player_idle.FRAMES, jump=player_jump.FRAMES, climb=player_climb.FRAMES,
                  swim=len(player_swim.POSES))
em.GROUPS = [["walk", "strike"], *([sheet] for sheet in em.PLAYER_POSES)]

if __name__ == "__main__":
    em.main()
