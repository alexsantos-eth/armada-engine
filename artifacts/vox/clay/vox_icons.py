#!/usr/bin/env python3
# vox_icons.py — renders the bare icons of the items and the tools with Blender, in the clay
# finish of the entities themselves.
#
#   python3 vox_icons.py                 → lib/assets/item/<id>/data.json for every item and tool
#   python3 vox_icons.py --render        → …and each one rendered as clay meshes onto lib/assets/item/<id>/bare.png
#   python3 vox_icons.py --render wood   only those
#
# An item's icon is its own clay model in ITEMS (round logs, pebbles, leaves…), enlarged to fill the tile; an item
# without one falls back to the piece the game drops for it (the first `collect` piece of its `pieces` in items.json,
# unless FACE names another, in the colour nearest to the item's own). A tool's icon is its leaned model (vox_tools.py). Both leave Blender WITHOUT an outline: the ink
# line is drawn over the crops by lib/scripts/build-ui-icons.py, the same way for every icon, so
# changing the line never means rendering anything again.
import json
import math
import os
import sys

import asset_tree
from vox_models import render
from vox_parts_pack import CONTENT, DATA, loot, pieces, piece_sprite
from vox_lib import _extent
from vox_prefabs import (IDENTITY, box, disc, ring, AMBER, BARK, BONE, CAP, CHAR, COCONUT, COPPER, COPPER_BRIGHT, CUT, DOT, GLOW, LEAF,
                         LEAF_DARK, OCHRE, ROCK, ROCK_DARK, ROPE, ROSETTE, SCALE, STEM, WOOD, ball, blob, rod,
                         rot_x, rot_y, rot_z, matmul, stick, bent)
from vox_loot import MATERIALS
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
    nearest to the item's own colour, or its own model when it comes off no entity."""
    if item["id"] in loot():
        part = loot()[item["id"]]
        return piece_sprite(part), part["boxes"]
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


def _log(x, y, z0, d, length, turn):
    """A lying log along `turn`'s x: bark, pale cut ends with a darker heart."""
    out = [rod(0, 0, 0, d, length, WOOD, 1.6, axis="x")]
    for side in (-1, 1):
        out.append(rod(side * (length / 2 - 0.4), 0, 0.9, d - 1.8, 1.4, CUT, 0.6, axis="x"))
        out.append(rod(side * (length / 2 - 0.1), 0, d / 2 - 1.4, 2.8, 1.2, BARK, 0.4, axis="x"))
    return [_moved(b, turn, x, y, z0) for b in out]


def _moved(b, turn, x, y, z):
    c = b["c"]
    rc = tuple(sum(turn[a][j] * c[j] for j in range(3)) for a in range(3))
    rot = matmul(turn, b["rot"]) if b.get("rot") else turn
    return dict(b, c=(rc[0] + x * SCALE, rc[1] + y * SCALE, rc[2] + z * SCALE), rot=rot)


def _r(deg):
    return math.radians(deg)


def wood():
    """Three round logs, two lying side by side and one across on top."""
    t = rot_z(_r(18))
    return (_log(0, -6, 0, 11, 30, t) + _log(0, 6, 0, 11, 30, t)
            + _log(0, 0, 9, 10, 26, matmul(rot_z(_r(18)), rot_z(_r(-34)))))


def stone():
    """A smooth grey pebble with a smaller darker one leaning on it."""
    return [blob(0, 0, 9, 30, 24, 18, ROCK, rot_z(_r(20))), blob(10, 9, 7, 15, 13, 12, ROCK_DARK, rot_y(_r(-15))),
            blob(-9, 10, 4, 9, 8, 7, ROCK, rot_z(_r(-30)))]


def fiber():
    """A sheaf of grass blades fanning up out of a tie of cord."""
    out = []
    for k in range(9):
        a = _r(-60 + 15 * k)
        lean = 9 + 4 * ((k * 7) % 3)
        top = (lean * math.sin(a) * 0.9, lean * math.cos(a) * 0.5, 34 - abs(k - 4) * 2.5)
        color = (ROSETTE, LEAF, LEAF_DARK)[k % 3]
        out.append(stick((0, 0, 0), (top[0] * 0.3, top[1] * 0.3, 14), 2.4, color, 1.0))
        out.append(stick((top[0] * 0.3, top[1] * 0.3, 14), top, 1.8, color, 0.8))
    out.append(rod(0, 0, 10, 8, 3, ROPE, 1.2))
    return out


def leaf():
    """Two broad leaves crossed, each with its midrib and stalk."""
    out = []
    for yaw, z, color in ((25, 2, LEAF_DARK), (-35, 5, LEAF)):
        turn = matmul(rot_z(_r(yaw)), rot_y(_r(-8)))
        parts = [blob(0, 0, 0, 30, 15, 2.6, color), blob(10, 0, 0.4, 12, 8, 2.4, color),
                 stick((-12, 0, 1.0), (11, 0, 1.0), 1.2, ROSETTE, 0.5), stick((-19, 0, 0.6), (-12, 0, 0.9), 1.4, ROSETTE, 0.6)]
        out += [_moved(b, turn, 0, 0, z) for b in parts]
    return out


def mushroom():
    """A white stem under a round red cap with pale spots and a pale gill rim."""
    out = [rod(0, 0, 0, 9, 16, STEM, 2.0), ball(0, 0, 11, 22, 22, 5, STEM),
           blob(0, 0, 18, 28, 28, 15, CAP)]
    for x, y, z, d in ((-5, -4, 25, 4.5), (6, -2, 24.4, 3.6), (0, 7, 24, 3.8), (-8, 6, 21.5, 3), (8, -9, 21, 3)):
        out.append(ball(x, y, z - 1, d, d, 2.4, DOT))
    return out


def coconut():
    """A brown coconut, three dark eyes at one end and a few fibres."""
    out = [blob(0, 0, 12, 26, 22, 22, COCONUT, rot_y(_r(-15)))]
    for y, z in ((-3, 17), (3, 17), (0, 12.5)):
        out.append(ball(12.2, y, z - 1.4, 2, 3, 3, CHAR))
    return out


def bone():
    """A round shank with two knobs at each end."""
    turn = rot_z(_r(20))
    parts = [stick((-14, 0, 5), (14, 0, 5), 6, BONE, 2.6)]
    for x in (-15, 15):
        parts += [ball(x, -3.2, 0.4, 8, 8, 8, BONE), ball(x, 3.2, 0.4, 8, 8, 8, BONE)]
    return [_moved(b, turn, 0, 0, 0) for b in parts]


def copper_ore():
    """A grey rock studded with round copper nuggets."""
    out = [blob(0, 0, 10, 30, 26, 20, ROCK, rot_z(_r(15)))]
    for x, y, z, d, color in ((-4, -6, 19, 9, COPPER), (7, 2, 18, 7, COPPER_BRIGHT), (-2, 8, 15, 8, COPPER),
                              (12, -6, 12, 6, COPPER), (-12, 2, 13, 6, COPPER_BRIGHT)):
        out.append(blob(x, y, z, d, d, d * 0.8, color))
    return out


def amber():
    """Two drops of amber, one leaning on the other, with a bright glint inside."""
    out = [blob(-3, 0, 10, 17, 15, 20, AMBER, rot_y(_r(-18))), blob(-5.5, 0, 20, 9, 8, 11, AMBER, rot_y(_r(-30))),
           blob(-7, 0, 25, 4.5, 4, 6, AMBER, rot_y(_r(-40))),
           blob(8, 5, 5.5, 12, 11, 11, OCHRE, rot_y(_r(30))), blob(-4, -7.2, 12, 3.4, 1.6, 7, GLOW, rot_y(_r(-18)))]
    return out


LEATHER, LEATHER_FLAP, LEATHER_POCKET = "#a86231", "#dc9353", "#c37b40"      # the backpack of the HUD
GOLD, GOLD_DARK, MOUTH = "#f4b934", "#d9962a", "#4b3324"


def _backpack(open_):
    """The HUD's backpack, seen straight on: a tall leather body under a rounded top, side pockets, a front
    pocket, a lid with a gold buckle (shut, or lifted over a dark mouth) and a carrying loop."""
    out = [box(0, 0, 0, 22, 30, 34, LEATHER, 11), blob(0, 0, 33, 22, 30, 20, LEATHER),
           box(11, 0, 2, 7, 22, 13, LEATHER_POCKET, 4)]
    for side in (-1, 1):
        out.append(box(1, side * 16.5, 3, 9, 5, 15, LEATHER_POCKET, 2.4))
        out.append(stick((0, side * 6, 41), (0, side * 4.5, 47), 3, LEATHER_FLAP, 1.2))
    out.append(stick((0, -4.5, 47), (0, 4.5, 47), 3, LEATHER_FLAP, 1.2))
    if open_:
        out.append(box(11, 0, 24, 3, 24, 8, MOUTH, 2))
        lid = [box(0, 0, 0, 8, 29, 17, LEATHER_FLAP, 5), ball(5, 0, 2, 4, 7, 5, GOLD)]
        out += [_moved(b, rot_y(_r(18)), 5, 0, 31) for b in lid]
    else:
        out += [box(11, 0, 17, 8, 29, 17, LEATHER_FLAP, 5), ball(16, 0, 18, 4, 7, 5, GOLD)]
    return out


def backpack_closed():
    return _backpack(False)


def backpack_open():
    return _backpack(True)


def coin():
    """A thick gold coin facing us, a raised ring on its face."""
    return disc(24, 5, GOLD, "yz") + [_moved(b, IDENTITY, 3.2, 0, 0) for b in disc(17, 2, GOLD_DARK, "yz")]


SKIN, SKIN_DARK = "#e9b98a", "#d49a68"


def hand():
    """An open hand seen from its palm, fingers up and the thumb out to the side."""
    out = [box(0, 0, 0, 10, 24, 20, SKIN, 8)]
    for k, (y, top) in enumerate(((-9, 20), (-3, 25), (3, 26), (9, 21))):
        out.append(box(0, y, 14, 7, 6, top - 8, SKIN, 3))
    out.append(stick((0, 11, 8), (0, 21, 18), 7, SKIN_DARK, 3))
    return out


SHIP_RED, PIP_EMPTY, CREAM_DISC, INK_BROWN = "#e0543a", "#d9c497", "#fff6e0", "#4b3324"


def hull_pip():
    """One point of the ship's hull: a thick red plate, its face square so the HUD can widen it."""
    return [box(0, 0, 0, 8, 28, 28, SHIP_RED, 9)]


def hull_pip_empty():
    return [box(0, 0, 0, 5, 28, 28, PIP_EMPTY, 9)]


def badge():
    """The round cream button the close cross is written on."""
    return disc(30, 5, CREAM_DISC, "yz")


COMPASS_RED, COMPASS_BLUE = "#e0543a", "#4f6f8f"


def _compass(open_):
    """A brass pocket compass seen straight on: a cream dial in a gold bezel, a dark tick at each cardinal
    point, a red and a blue needle on a gold pivot, and a crown with a carrying ring on top."""
    face = (4.4, 0, 23)
    out = disc(46, 9, GOLD, "yz") + [_moved(b, IDENTITY, 4, 0, 4.5) for b in disc(37, 3, CREAM_DISC, "yz")]
    out += ring(face, 21, 3.4, GOLD_DARK, plane="yz", n=24)
    for y, z in ((0, 14), (0, -14), (14, 0), (-14, 0)):
        out.append(ball(6.2, y, face[2] + z - 1.7, 3.4, 3.4, 3.4, INK_BROWN))
    if open_:
        # Open: the lid swings up behind the dial and the needle turns to the map's north-east.
        out = [_moved(b, IDENTITY, -6, 0, 7) for b in disc(46, 5, GOLD_DARK, "yz")] + out
        out.append(stick((6.6, 0, 23), (6.6, 12, 31), 6, COMPASS_RED, 2.4))
        out.append(stick((6.6, 0, 23), (6.6, -12, 15), 6, COMPASS_BLUE, 2.4))
    else:
        out.append(stick((6.6, 0, 23), (6.6, 8, 35), 6, COMPASS_RED, 2.4))
        out.append(stick((6.6, 0, 23), (6.6, -8, 11), 6, COMPASS_BLUE, 2.4))
    out.append(ball(7.4, 0, 20, 6.4, 6.4, 6.4, GOLD))
    out.append(box(0, 0, 44, 8, 9, 5, GOLD_DARK, 2))
    out += ring((0, 0, 53), 5.2, 2.6, GOLD_DARK, plane="yz", n=12)
    return out


def compass():
    return _compass(False)


def compass_open():
    return _compass(True)


CLOCK_BLUE, CLOCK_RIM = "#5aaed6", "#33739a"


def _clock(open_):
    """A pocket alarm clock seen straight on: a cream dial with twelve dark ticks in a sky-blue case with a dark blue
    rim, two hands on a gold pivot and two gold bells on top. Open, it rings: the bells lean out with marks
    beside them, a dark blue back plate shows behind and the hands stand at three o'clock."""
    face = (4.4, 0, 23)
    out = disc(46, 9, CLOCK_BLUE, "yz") + [_moved(b, IDENTITY, 4, 0, 4.5) for b in disc(37, 3, CREAM_DISC, "yz")]
    out += ring(face, 21, 3.4, CLOCK_RIM, plane="yz", n=24)
    for k in range(12):
        a, size = _r(30 * k), (4.2 if k % 3 == 0 else 2.8)
        out.append(ball(6.2, 16 * math.sin(a), face[2] + 16 * math.cos(a) - size / 2, size, size, size, INK_BROWN))

    def hand(deg, length, width, color):
        a = _r(deg)
        return stick((6.8, 0, 23), (6.8, length * math.sin(a), 23 + length * math.cos(a)), width, color, width / 2)
    hour, minute = (90, 0) if open_ else (305, 60)
    out += [hand(hour, 8, 3.6, INK_BROWN), hand(minute, 12.5, 2.8, COMPASS_RED)]
    out.append(ball(7.6, 0, 20.2, 5.6, 5.6, 5.6, GOLD))
    for side in (-1, 1):
        lean = 4.5 if open_ else 0
        out.append(ball(0, side * (14 + lean), 41 + (1.5 if open_ else 0), 14, 14, 10, GOLD))
        out.append(stick((0, side * (14 + lean), 49), (0, side * (14 + lean), 52), 3, GOLD_DARK, 1.4))
        out.append(box(0, side * 16, -2, 8, 8, 5, CLOCK_RIM, 2))
        if open_:
            out.append(stick((0, side * 24, 43), (0, side * 29, 48), 2.4, INK_BROWN, 1.1))
            out.append(stick((0, side * 24, 38), (0, side * 30, 38), 2.4, INK_BROWN, 1.1))
    if open_:
        out = [_moved(b, IDENTITY, -6, 0, 7) for b in disc(46, 5, CLOCK_RIM, "yz")] + out
    return out


def clock():
    return _clock(False)


def clock_open():
    return _clock(True)


def _gear(face):
    """A round gold button with a toothed gear on its face (`face` is the gold it is cast in)."""
    out = disc(40, 7, face, "yz")
    centre = (7.4, 0, 20)
    out += [_moved(b, IDENTITY, 0, 0, 0) for b in ring(centre, 9.5, 3.2, INK_BROWN, plane="yz", n=14)]
    for k in range(8):
        a = _r(45 * k)
        inner = (centre[0], centre[1] + 9.5 * math.cos(a), centre[2] + 9.5 * math.sin(a))
        outer = (centre[0], centre[1] + 14 * math.cos(a), centre[2] + 14 * math.sin(a))
        out.append(stick(inner, outer, 4.2, INK_BROWN, 1.4))
    out += [ball(centre[0] - 0.8, 0, 20 - 3.4, 6.8, 6.8, 6.8, INK_BROWN)]
    return out


def gear():
    return _gear(GOLD)


def gear_pressed():
    return _gear("#d9a42a")      # a shade darker: the button sinks, so less of its light reaches us


LEAF_BUTTON, SKY_BUTTON, OFF_BUTTON = "#6f9d3a", "#5b8fb4", "#cdbb92"
RIMS = {LEAF_BUTTON: "#527a28", SHIP_RED: "#b23c28", SKY_BUTTON: "#41708f", GOLD: GOLD_DARK, OFF_BUTTON: "#a8966f"}
BOMB, BOMB_SHINE, VENOM, VENOM_LIGHT, DAZE = "#3a3942", "#8d8c99", "#6fb43a", "#d6f7a8", "#8a5fc0"


def _plate(fill):
    """A thick round clay button in a raised rim, for the object that says what it does."""
    return disc(46, 8, fill, "yz") + ring((3.2, 0, 23), 20.6, 4.6, RIMS[fill], plane="yz", n=28)


def _beads(at, n, color):
    """`n` balls close enough to read as one smooth body; `at(k)`, k from 0 to 1, tells (y, z, width) of each."""
    out = []
    for k in range(n):
        y, z, d = at(k / (n - 1))
        out.append(ball(0, y, z - d / 2, d, d, d, color))
    return out


def _tick(fill):
    points = [(7, 13, 23), (7, 4, 13), (7, -13, 32.5)]
    return _plate(fill) + [stick(points[1], end, 9, CREAM_DISC, 4) for end in (points[0], points[2])]


def place():
    """The button that builds: a thick cream tick on a green plate."""
    return _tick(LEAF_BUTTON)


def place_off():
    return _tick(OFF_BUTTON)


def _cross(x, z, reach, d, color):
    return [stick((x, -reach, z - side * reach), (x, reach, z + side * reach), d, color, d / 2.2) for side in (-1, 1)]


def cancel():
    """The button that gives up: two crossed cream bars on a red plate."""
    return _plate(SHIP_RED) + _cross(7, 23, 11.5, 9, CREAM_DISC)


def close():
    """The cream button that closes a menu, its dark cross raised on it."""
    return disc(30, 5, CREAM_DISC, "yz") + _cross(3.6, 15, 7.4, 5, INK_BROWN)


FLOPPY, FLOPPY_DARK, METAL, METAL_DARK = "#3f6fa8", "#2f5483", "#cfd4dc", "#6b7380"


def save():
    """The button that keeps the game: a blue floppy disk with its metal shutter on top and a cream label."""
    return [box(0, 0, 0, 8, 44, 44, FLOPPY, 4.5),
            box(4.2, 0, 3, 3, 36, 8, FLOPPY_DARK, 1.2),
            box(4.6, 4, 26, 5, 24, 16, METAL, 1.6),
            box(7.4, 8, 30, 2, 6, 9, METAL_DARK, 0.8),
            box(4.4, 0, 6, 5, 34, 20, CREAM_DISC, 1.8),
            box(7.2, 0, 17, 2, 22, 2, INK_BROWN, 0.8),
            box(7.2, 0, 12, 2, 22, 2, INK_BROWN, 0.8)]


def swap():
    """The button that changes the look of a building: a paintbrush over a gold plate."""
    return _plate(GOLD) + [
        stick((7, 14.5, 8.5), (7, 1, 23), 7, WOOD, 3), stick((7, 3, 20.8), (7, -2.5, 26.8), 10.5, CREAM_DISC, 1.6),
        stick((7, -1.5, 25.7), (7, -8, 32.8), 12.5, SHIP_RED, 5), ball(2, -10.5, 29.8, 10, 9.5, 9.5, SHIP_RED)]


def raise_():
    """The button that opens the levels: a thick cream arrow pointing up on a blue plate."""
    top = (7, 0, 35.5)
    return _plate(SKY_BUTTON) + [stick((7, 0, 9.5), top, 9, CREAM_DISC, 3.8)] + [
        stick((7, side * 12.5, 23), top, 9, CREAM_DISC, 4) for side in (-1, 1)] + [ball(2.5, 0, 31.2, 9, 9, 9, CREAM_DISC)]


def raze():
    """The button that destroys: a round black bomb with its cap and its bent rope on a red plate."""
    return _plate(SHIP_RED) + [
        ball(-1, 3, 5.5, 28, 28, 28, BOMB), ball(18, 8.5, 21, 8, 6.4, 6.4, BOMB_SHINE),
        stick((8, -5.6, 28), (8, -9, 31.4), 11, BOMB, 2)] + bent(
        [(8, -8, 30.5), (8, -12, 36), (8, -17, 34.5)], (4.4, 4.4, 4.4), CREAM_DISC)


def _arrow(side):
    """A chunky wooden arrowhead pointing to one side: turns the pages of a list."""
    tip = (0, side * 9, 20)
    return [stick((0, side * -7, 20 + up * 15), tip, 11, WOOD, 4.8) for up in (-1, 1)] + [ball(0, side * 8.4, 14.5, 11, 11, 11, WOOD)]


def page_less():
    return _arrow(1)


def page_more():
    return _arrow(-1)


def alert():
    """The red bead a count is written on."""
    return [ball(0, 0, 0, 14, 30, 30, SHIP_RED)]


def ail_burn():
    """The bead of something on fire: an ember with its glowing heart."""
    return [ball(0, 0, 0, 24, 30, 30, SHIP_RED), ball(6, 0, 3, 18, 20, 20, "#f58a2c"), ball(14, 0, 6, 12, 11, 11, "#ffe08a")]


def ail_venom():
    """The bead of something poisoned: a green drop."""
    body = _beads(lambda k: (0, 15 + 25 * k, 30 - 26 * k ** 0.8), 22, VENOM)
    return body + [ball(11, 6, 11, 7, 7, 9, VENOM_LIGHT)]


def ail_daze():
    """The bead of something dazed: a violet ball with a pale swirl."""
    turn = [(0.8 * k, 3 + 0.6 * k) for k in range(13)]
    swirl = [(12.4 - 0.16 * k, r * math.cos(a), 15 + r * math.sin(a)) for k, (a, r) in enumerate(turn)]
    return [ball(0, 0, 0, 24, 30, 30, DAZE)] + bent(swirl, [4.4] * len(swirl), CREAM_DISC)


def sun():
    """The sun of the day dial: a gold ball in its ring of stubby rays."""
    rays = [(math.sin(_r(45 * k)), math.cos(_r(45 * k))) for k in range(8)]
    return [ball(0, 0, 9, 18, 28, 28, GOLD)] + [
        stick((0, 13 * y, 23 + 13 * z), (0, 20 * y, 23 + 20 * z), 7, "#f28c2e", 3) for y, z in rays]


def moon():
    """The moon of the day dial: a cream crescent."""
    def at(k):
        a = _r(20 + 250 * k)
        return 13 * math.sin(a), 18 + 13 * math.cos(a), 3 + 12 * math.sin(math.pi * k)
    return _beads(at, 44, CREAM_DISC)


def pin():
    """Where the player is on the map: a red thumbtack seen from its head."""
    return disc(30, 6, "#b23c28", "yz") + [ball(4, 0, 5, 14, 20, 20, SHIP_RED)]


def ship():
    """The player's ship seen from its nose: a red hull with a cream stripe, a glass dome, cream wings, a fin
    and two glowing engines behind."""
    out = [box(0, 0, 6, 12, 22, 16, SHIP_RED, 6), box(5.5, 0, 9, 3, 20, 5, CREAM_DISC, 2)]
    out.append(ball(3, 0, 15, 12, 16, 12, "#9fd6e8"))
    for side in (-1, 1):
        out.append(box(0, side * 17, 11, 8, 12, 3.5, CREAM_DISC, 1.5))
        out.append(ball(-3, side * 21, 3, 9, 9, 9, "#f7812b"))
    out.append(box(-3, 0, 21, 3, 5, 10, SHIP_RED, 1.5))
    return out


def dart_tower():
    """The dart tower seen from the front: a timber tower on four legs with a crossbow on its deck."""
    wood, bark = "#a9743c", "#6b4a2b"
    out = [stick((0, side * 9, 0), (0, side * 6, 26), 3.4, wood, 1.6) for side in (-1, 1)]
    out += [stick((side * 4, 0, 0), (side * 3, 0, 26), 3.4, bark, 1.6) for side in (-1, 1)]
    out += [stick((-4, -8, 3), (4, 8, 22), 2.2, bark, 1), stick((-4, 8, 3), (4, -8, 22), 2.2, bark, 1)]
    out.append(box(0, 0, 25, 14, 26, 4, wood, 1.5))
    out.append(stick((5, -12, 33), (5, 12, 33), 3, bark, 1.4))
    out.append(stick((2, 0, 30), (15, 0, 36), 2.6, "#efe0d6", 1.2))
    out.append(ball(14, 0, 35, 5, 5, 5, "#b0b0b8"))
    return out


STONE_GREY, STONE_DARK, TIMBER = "#9a9aa4", "#74747e", "#a9743c"


def boulder_tower():
    """The boulder tower seen from the front: a stone keep with a timber arm that holds a round boulder."""
    out = [box(0, 0, 0, 16, 24, 20, STONE_GREY, 3), box(5, 0, 14, 4, 24, 6, STONE_DARK, 2)]
    out.append(stick((2, -9, 20), (2, 8, 36), 3.2, TIMBER, 1.5))
    out.append(ball(2, 9, 33, 11, 11, 11, STONE_DARK))
    out.append(ball(2, -11, 17, 8, 8, 8, "#6b4a2b"))
    return out


def flame_tower():
    """The flame tower seen from the front: a stone pedestal with a bowl of coals and a fire above it."""
    out = [box(0, 0, 0, 12, 14, 18, STONE_GREY, 3), box(0, 0, 17, 14, 26, 6, STONE_DARK, 3)]
    out.append(ball(0, 0, 22, 12, 20, 4, "#e0543a"))
    out.append(ball(0, 0, 24, 11, 14, 18, "#f7812b"))
    out.append(ball(1, 0, 25, 7, 8, 12, "#ffd76c"))
    return out


def resin_totem():
    """The resin totem seen from the front: a carved timber pole with a face and drops of amber running down."""
    out = [rod(0, 0, 0, 14, 40, TIMBER, 2), box(7, 0, 22, 3, 12, 9, "#6b4a2b", 1.5)]
    out += [ball(8, side * 3, 27, 3, 3, 3, GOLD) for side in (-1, 1)]
    out += [ball(7, side * 4, 8, 6, 6, 9, AMBER) for side in (-1, 1)]
    out.append(ball(1, 0, 38, 10, 10, 8, "#6b4a2b"))
    return out


def amber_spire():
    """The amber spire seen from the front: a tall amber crystal with two smaller ones on a stone footing."""
    out = [box(0, 0, 0, 16, 26, 6, STONE_GREY, 3)]
    out.append(ball(0, 0, 5, 12, 12, 36, AMBER))
    out.append(ball(1, -8, 5, 8, 8, 22, "#e8a52a"))
    out.append(ball(1, 8, 5, 8, 8, 18, "#e8a52a"))
    out.append(ball(5, 0, 14, 3, 4, 16, "#ffe9a0"))
    return out


# Every icon is an object rendered here and seen from the front, never a flat glyph.
# The pieces of the HUD that used to be drawn by hand in the kit's CSS, built from the same shapes and
# lit like every item; build-ui-icons.py inks them into content/ui/items/<id>.png.
def _mouse(right=CREAM_DISC, wheel=INK_BROWN):
    """A desk mouse standing on its tail, seen from above: a cream shell, its two buttons and the wheel between."""
    out = disc(36, 16, CREAM_DISC, "yz") + [box(0, 0, 14, 16, 36, 36, CREAM_DISC, 8)]
    out += [box(5, side * 9, 27, 13, 16, 22, color, 7) for side, color in ((1, CREAM_DISC), (-1, right))]
    out.append(box(9, 0, 30, 10, 6, 14, wheel, 3))
    return out


def mouse():
    return _mouse()


def mouse_right():
    """The mouse with its right button down."""
    return _mouse(right=SHIP_RED)


def mouse_wheel():
    """The mouse with its wheel turning."""
    return _mouse(wheel=SHIP_RED)


UI_ICONS = {"mouse": mouse, "mouse_right": mouse_right, "mouse_wheel": mouse_wheel, "backpack_closed": backpack_closed, "backpack_open": backpack_open, "coin": coin, "hand": hand,
            "compass": compass, "compass_open": compass_open, "clock": clock, "clock_open": clock_open, "hull_pip": hull_pip, "hull_pip_empty": hull_pip_empty, "badge": badge, "gear": gear,
            "gear_pressed": gear_pressed, "place": place, "place_off": place_off, "cancel": cancel, "close": close,
            "swap": swap, "save": save, "raise": raise_, "raze": raze, "page_less": page_less, "page_more": page_more, "alert": alert, "ail_burn": ail_burn, "ail_venom": ail_venom,
            "ail_daze": ail_daze, "sun": sun, "moon": moon, "pin": pin, "ship": ship, "dart_tower": dart_tower, "boulder_tower": boulder_tower, "flame_tower": flame_tower,
            "resin_totem": resin_totem, "amber_spire": amber_spire}

ITEMS = {"wood": wood, "stone": stone, "fiber": fiber, "leaf": leaf, "mushroom": mushroom, "coconut": coconut,
         "bone": bone, "copper_ore": copper_ore, "amber": amber, **MATERIALS}


def fitted(boxes):
    """The shapes of an item's icon, centred on the origin, resting on z = 0 and scaled to fill the
    tile as the enlarged pieces did."""
    lo = [min(b["c"][a] - _extent(b)[a] for b in boxes) for a in range(3)]
    hi = [max(b["c"][a] + _extent(b)[a] for b in boxes) for a in range(3)]
    mid = [(lo[a] + hi[a]) / 2 for a in range(2)] + [lo[2]]
    reach = max((hi[a] - lo[a]) / 2 for a in range(2))
    f = min(REACH * SCALE / reach, HEIGHT * SCALE / (hi[2] - lo[2]))
    return [dict(b, c=tuple((b["c"][a] - mid[a]) * f for a in range(3)), h=tuple(v * f for v in b["h"]),
                 r=b["r"] * f) for b in boxes]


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
    with open(os.path.join(DATA, "items.json")) as source:
        items = json.load(source)["items"]
    shapes = collectable_shapes()
    out = {item["id"]: ((lambda build=ITEMS[item["id"]]: fitted(build())) if item["id"] in ITEMS
                        else (lambda item=item: item_boxes(item, shapes))) for item in items}
    out.update({name: (lambda build=build: fitted(build())) for name, build in UI_ICONS.items()})
    for key, (build, _tiles, _asset) in tool_icons().items():
        out[key[len("tool_"):]] = build
    return out


def tool_icons_names():
    return {key[len("tool_"):] for key in tool_icons()}


def main(args):
    rendering = "--render" in args
    built = models()
    names = [a for a in args if not a.startswith("--")] or list(built)
    with open(os.path.join(DATA, "items.json")) as source:
        listed = {item["id"]: item for item in json.load(source)["items"]}
    shapes = collectable_shapes()
    for name in names:
        asset = "item/" + name
        os.makedirs(asset_tree.folder(asset), exist_ok=True)
        boxes = built[name]()
        # Where the icon comes from: the voxel piece an item stands for, or the tool's own model.
        item = listed.get(name)
        extra = ({"piece": item_piece(item, shapes)[0]} if item and name not in tool_icons_names()
                 else {"ui": True} if name in UI_ICONS else {"tool": True})
        asset_tree.write_data(asset, False, name=(item or {}).get("name"), **extra)
        if rendering:
            # the HUD's icons are seen straight on, the items' and the tools' from the tiles' camera
            os.environ["VOX_VIEW"] = "front" if name in UI_ICONS else "iso"
            render(os.path.join(asset_tree.folder(asset), "bare.png"), boxes, (1, 1, 1))


if __name__ == "__main__":
    main(sys.argv[1:])
