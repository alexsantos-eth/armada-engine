#!/usr/bin/env python3
# vox_loot.py — the materials of items.json that come off no entity (what the raiders leave and what
# only the shops sell), and the boons that work the moment they are touched.
#
# A library, not a script. vox_icons.py enlarges each material into its icon; vox_parts_pack.py packs
# all of them as pieces of the world ("looks" of entity-parts.json), which vox_debris.py renders like
# any other piece. Sizes are in voxels, as in vox_prefabs.py; each stands on z = 0 and is about as big
# as the pieces an entity drops.
import math

from vox_prefabs import (AMBER, BONE, CHAR, FIRE, GLOW, IRON, LEAF, LEAF_DARK, MOSS, RED, ROPE, STEEL, WHITE, YELLOW,
                         arc, ball, blob, box, matmul, posed, rod, rot_x, rot_y, rot_z, stick)

HORN, HORN_DARK, HORN_TIP = "#d8c39a", "#a98a5c", "#f6ecd2"
GEM, GEM_LIGHT = "#35c3b2", "#8df0e2"
GOLD, GOLD_DARK = "#f4b934", "#d9962a"
BOMB = "#3d3f4c"
BOARD, BOARD_LIGHT, BOARD_END = "#c98f52", "#dba868", "#f0cf98"
BRICK, BRICK_LIGHT, BRICK_DARK = "#c0593d", "#d2704f", "#a5472f"
CORD, CORD_DARK = "#d9b878", "#b08c50"
INGOT, INGOT_LIGHT, INGOT_DARK = "#838b9f", "#b4bccd", "#666d80"


def _r(deg):
    return math.radians(deg)


def horn():
    """A raider's horn: a thick banded root that curls up into a pale tip."""
    out = arc((-1, 0, 19), 13, 262, 372, 9, 11.5, 3, HORN, tip=HORN_TIP)
    out += [blob(-5, 0, 6, 5, 13.5, 13.5, HORN_DARK), blob(-1.6, 0, 6, 3, 13, 13, HORN_DARK, rot_y(_r(-8)))]
    return out


def ember():
    """A live coal: a dark lump cracked by fire, with a flake beside it."""
    return [blob(0, 0, 8, 20, 17, 15, CHAR, rot_z(_r(20))), blob(3, -2, 11, 13, 11, 10, FIRE, rot_y(_r(20))),
            blob(4.5, -2.5, 13, 8, 7, 7, YELLOW), blob(-4, 4, 12.5, 9, 8, 7, CHAR, rot_x(_r(25))),
            blob(6, 6, 4.5, 8, 7, 6, FIRE), blob(9, -8, 3, 7, 6, 5, CHAR)]


def moss_core():
    """A brute's heart: a ball of moss split open over a green light, two leaves on top."""
    out = [blob(0, 0, 10, 21, 20, 19, MOSS), blob(-5, 5, 13, 12, 11, 11, LEAF_DARK), blob(-3, -6, 7, 13, 10, 11, LEAF_DARK),
           blob(7, 2, 11, 9, 10, 11, "#dfffa0"), blob(9.3, 1.2, 12, 6, 6, 7, WHITE)]
    return out + [blob(-2, 4, 21, 5, 11, 3, LEAF, rot_x(_r(28))), blob(-1, -4, 21, 5, 11, 3, LEAF, rot_x(_r(-28)))]


def royal_gem():
    """The king's jewel: a cut stone in a gold claw."""
    out = [rod(0, 0, 0, 13, 4, GOLD, 1.6), rod(0, 0, 3, 9, 3, GOLD_DARK, 1.2)]
    out += [stick((x * 5.5, y * 5.5, 3), (x * 7, y * 7, 11), 3, GOLD, 1.4) for x, y in ((1, 0), (-1, 0), (0, 1), (0, -1))]
    point = matmul(rot_y(math.atan(math.sqrt(2))), rot_z(_r(45)))
    out += posed([box(0, 0, -6, 12, 12, 12, GEM, 0.7)], matmul(rot_z(_r(15)), point), 0, 0, 14.5)
    return out + posed([box(0, 0, -4.6, 9.2, 9.2, 9.2, GEM_LIGHT, 0.6)], matmul(rot_z(_r(15)), point), 0, 0, 18.4)


def plank():
    """Three sawn boards, two side by side and one across them, pale at the cut ends."""
    def board(y, z, color, yaw):
        parts = [box(0, 0, 0, 34, 9, 5, color, 1.4), box(16.4, 0, 0.6, 2.4, 7.6, 3.8, BOARD_END, 0.8),
                 box(-16.4, 0, 0.6, 2.4, 7.6, 3.8, BOARD_END, 0.8)]
        return posed(parts, rot_z(_r(yaw)), 0, y, z)
    return board(-5.2, 0, BOARD, 0) + board(5.2, 0, BOARD_LIGHT, 0) + board(0, 5.2, BOARD, 38)


def brick():
    """Three fired bricks: two in a course, one laid across the joint."""
    out = [box(-1, y, 0, 24, 11, 9, color, 1.8) for y, color in ((-6.2, BRICK), (6.2, BRICK_DARK))]
    return out + posed([box(0, 0, 0, 24, 11, 9, BRICK_LIGHT, 1.8)], rot_z(_r(68)), 0, 0, 9)


def rope():
    """A coil of cord, four turns high, its end lying loose in front."""
    out = []
    for k in range(4):
        out += arc((0, 0, 2.6 + 4.4 * k), 11 - 0.5 * (k % 2), 0, 360, 18, 5.2, 5.2, (CORD, CORD_DARK)[k % 2], plane="xy")
    return out + arc((11, -3, 2.4), 9, 60, -60, 6, 4.8, 4.8, CORD, plane="xy", tip=CORD_DARK)


def iron_bar():
    """Three iron ingots, narrower on top, piled two and one."""
    def ingot(x, y, z, color):
        return [box(x, y, z, 26, 11.5, 5, INGOT_DARK, 1.6), box(x, y, z + 2.6, 23, 9, 6, color, 1.8)]
    return ingot(0, -6.6, 0, INGOT) + ingot(0, 6.6, 0, INGOT) + ingot(0, 0, 8.6, INGOT_LIGHT)


def fruit():
    """A ripe red fruit with a leaf: health."""
    out = [blob(0, -2.4, 9, 16, 15, 17, RED), blob(0, 2.4, 9, 16, 15, 17, RED), blob(6, 3, 12.5, 4, 4, 5, "#ff9a86")]
    return out + [stick((0, 0, 15), (-1.5, 0, 22), 2.6, "#7a5a3a", 1.1), blob(-1, 5.5, 20.5, 5, 11, 3, LEAF, rot_x(_r(20)))]


def magnet():
    """A red horseshoe with steel tips, seen from its face: it calls every spark."""
    out = arc((0, 0, 10), 8, 180, 360, 12, 7, 7, RED, plane="yz")
    for side in (-1, 1):
        out += [stick((0, side * 8, 10), (0, side * 8, 16), 7, RED, 1.6), stick((0, side * 8, 15.5), (0, side * 8, 21), 7.2, STEEL, 1.4)]
    return out


def bomb():
    """A round dark bomb with a gleam, its rope fuse lit."""
    out = [blob(0, 0, 10, 20, 20, 20, BOMB), rod(0, 0, 18.5, 8, 4, IRON, 1.2), blob(6.4, 3.2, 14, 4, 5, 5, "#8f93a8")]
    out += arc((-4, 0, 22), 4, 0, 100, 4, 2.4, 2.2, ROPE)
    return out + [ball(-5.4, 0, 24, 6, 6, 6, FIRE), ball(-5.2, 0.4, 25.4, 3.4, 3.4, 3.6, YELLOW)]


MATERIALS = {"horn": horn, "ember": ember, "moss_core": moss_core, "royal_gem": royal_gem,
             "plank": plank, "brick": brick, "rope": rope, "iron_bar": iron_bar}
BOONS = {"boon_fruit": fruit, "boon_magnet": magnet, "boon_bomb": bomb}
