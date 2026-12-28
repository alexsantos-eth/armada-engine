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
                         rot_x, rot_y, rot_z, matmul, stick)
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


# The pieces of the HUD that used to be drawn by hand in the kit's CSS, built from the same shapes and
# lit like every item; build-ui-icons.py inks them into content/ui/items/<id>.png.
UI_ICONS = {"backpack_closed": backpack_closed, "backpack_open": backpack_open, "coin": coin, "hand": hand,
            "compass": compass, "compass_open": compass_open, "clock": clock, "clock_open": clock_open, "hull_pip": hull_pip, "hull_pip_empty": hull_pip_empty, "badge": badge, "gear": gear,
            "gear_pressed": gear_pressed}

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
