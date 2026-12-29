#!/usr/bin/env python3
# vox_tools.py — the player's tools (items.json "tools"), assembled from round sticks, curved bars and blobs.
#
# A library, not a script: vox_icons.py renders each tool's icon from its leaned model and
# ../player/player_model.py builds it as a clay mesh in the hand. There is no file of its own.
#
# One model per tool, in the TOOL frame the in-hand renderer (../player/player_model.py) holds it
# in: the handle runs up the z axis from its butt at z = 0, the head sits on top and its working
# edge (an axe's blade, a pick's point) faces +x, y is across the head. The grip is GRIP voxels up the handle (where the fist
# closes). Sizes are in voxels, as in vox_prefabs.py (1 voxel = 4 canvas units; the monkey is 62
# voxels tall, so a tool is about half of it). Boxes are vox_prefabs.box dicts, so the same list
# is drawn as rounded clay meshes by both renderers.
import math

from vox_lib import _extent
from vox_prefabs import (BONE, BONE_EDGE, COPPER, COPPER_BRIGHT, FIRE, FLINT, HANDLE, IRON, LEAF_DARK, MOSS, NET, ROCK,
                         ROPE, STEEL, TIMBER, YELLOW, arc, ball, blob, rod, posed, rot_x, rot_y, stick)

HORN = "#d8c39a"
EDGE = "#eef3f8"
GOLD = "#f4b934"
GRIP = 11 * 1.4          # voxels from the butt of the handle to the middle of the fist


def shaft(length, thick=4, color=HANDLE):
    """The handle: a round stick, a little thicker at the knobbed butt."""
    return [ball(0, 0, 0, thick + 1.6, thick + 1.6, 4, color), stick((0, 0, 1.5), (0, 0, length), thick, color, 1.2)]


def lashing(z, thick=4, color=ROPE):
    """Two round turns of cord round the shaft at height z."""
    return [rod(0, 0, z, thick + 2, 1.6, color, 0.7), rod(0, 0, z + 2.4, thick + 2, 1.6, color, 0.7)]




def flint_axe():
    """flint_axe: a short axe, a knapped flint blade (overlapping chipped facets) lashed to the top."""
    blade = [blob(7, 0, 26, 13, 4, 17, FLINT, rot_y(math.radians(-12))),
             blob(11, 0.4, 28, 10, 3.6, 15, FLINT, rot_y(math.radians(10))),
             blob(15.5, 0, 27, 3.4, 2.6, 16, STEEL, rot_y(math.radians(-4)))]
    return shaft(30) + blade + lashing(24, 4)


def bone_axe():
    """bone_axe: a longer axe, a wide crescent blade of bone (a shoulder blade) tied on with cord."""
    blade = [blob(5, 0, 29, 8, 3.4, 10, BONE)]
    blade += arc((6, 0, 29), 7.5, -70, 70, 6, 5, 4, BONE)
    blade += arc((6, 0, 29), 9.5, -62, 62, 6, 2.4, 2.0, BONE_EDGE)
    return shaft(34) + blade + lashing(25, 4) + lashing(31, 4)


def stone_pickaxe():
    """stone_pickaxe: a curved head of grey stone across the top of the shaft, its point forward
    (+x) and a blunt back end, both bending down: the point leads the swing and bites."""
    head = [blob(0, 0, 31, 8, 7, 7, ROCK)]
    head += arc((0, 0, 18), 13, 90, 18, 5, 6, 3, ROCK, tip=FLINT)
    head += arc((0, 0, 18), 13, 90, 150, 4, 6, 4, ROCK, tip=FLINT)
    return shaft(32) + head + lashing(25, 4)


def copper_pickaxe():
    """copper_pickaxe: a longer shaft and a forged copper head curving down to bright tips, with a
    collar round the shaft: the point leads the swing."""
    head = [blob(0, 0, 34, 8, 7.5, 7, COPPER), rod(0, 0, 28.5, 6.5, 3, COPPER_BRIGHT, 1.2)]
    head += arc((0, 0, 20), 14, 90, 15, 6, 5.5, 2.6, COPPER, tip=COPPER_BRIGHT)
    head += arc((0, 0, 20), 14, 90, 148, 4, 5.5, 3.6, COPPER, tip=COPPER_BRIGHT)
    return shaft(36) + head + lashing(23, 4, TIMBER)


def smith_hammer():
    """smith_hammer: a short stout handle and a heavy round steel head set across the top (long
    along x, so the face leads the swing), its faces rimmed: the smithy's sign."""
    head = [rod(0, 0, 28, 10, 20, STEEL, 2.4, axis="x"),
            rod(9.5, 0, 27.4, 11.2, 3, STEEL, 1.4, axis="x"), rod(-9.8, 0, 28.4, 9.2, 2.6, STEEL, 1.2, axis="x")]
    return shaft(30, 4.5) + head + lashing(24, 4.5, TIMBER)


def horn_axe():
    """horn_axe: a raider's war axe turned to wood: two horns curling forward round a steel edge."""
    blade = [blob(6, 0, 30, 11, 3.8, 15, STEEL), blob(11, 0, 30, 4.4, 2.8, 17, BONE_EDGE)]
    blade += arc((4, 0, 30), 10, 100, 40, 5, 5, 2.4, HORN, tip=BONE_EDGE)
    blade += arc((4, 0, 30), 10, -100, -40, 5, 5, 2.4, HORN, tip=BONE_EDGE)
    return shaft(38) + blade + lashing(25, 4.4, TIMBER) + lashing(33, 4.4, TIMBER)


def ember_pickaxe():
    """ember_pickaxe: a dark iron head whose points are still red from the fire."""
    head = [blob(0, 0, 34, 10, 9, 9, IRON), blob(0, 0, 36.5, 5, 9.6, 4, FIRE)]
    head += arc((0, 0, 20), 14, 90, 48, 4, 6.4, 5.2, IRON) + arc((0, 0, 20), 14, 50, 13, 4, 5.2, 2.6, FIRE, tip=YELLOW)
    head += arc((0, 0, 20), 14, 90, 128, 3, 6.4, 5.4, IRON) + arc((0, 0, 20), 14, 126, 150, 3, 5.4, 3.6, FIRE, tip=YELLOW)
    return shaft(36) + head + lashing(24, 4.4, ROPE)


def mason_hammer():
    """mason_hammer: a builder's mallet, a great barrel of timber bound with two copper hoops."""
    head = [rod(0, 0, 26, 16, 24, HANDLE, 2.6, axis="x")]
    head += [rod(x, 0, 25.4, 17.2, 3.4, COPPER, 1.2, axis="x") for x in (-7.5, 7.5)]
    head += [rod(x, 0, 28, 11.4, 1.6, BONE_EDGE, 0.8, axis="x") for x in (-12.2, 12.2)]
    return shaft(28, 4.8) + head + [ball(0, 0, 40.4, 6, 6, 4, COPPER_BRIGHT)]


def iron_axe():
    """iron_axe: a bearded axe forged whole: a broad blade that hangs below its neck, bright at the edge, and a
    square poll behind the shaft."""
    blade = [blob(0, 0, 32, 9, 8, 10, IRON), blob(-5, 0, 32, 8, 7, 8, IRON), blob(7, 0, 31, 13, 4.6, 14, STEEL)]
    blade += arc((3, 0, 28), 11.5, 62, -52, 7, 5.4, 4.6, STEEL)
    blade += arc((3, 0, 28), 14, 58, -50, 7, 2.6, 2.2, EDGE)
    return shaft(38, 4.4) + blade + [rod(0, 0, 25, 6.4, 2.4, IRON, 1), rod(0, 0, 37, 6, 3, COPPER_BRIGHT, 1.2)]


def iron_pickaxe():
    """iron_pickaxe: a heavy forged head of bright steel, long in the point, banded in gold where it meets
    the shaft."""
    head = [blob(0, 0, 34, 11, 9.5, 9.5, IRON), rod(0, 0, 28, 7.4, 3, GOLD, 1.2), rod(0, 0, 38.4, 6.4, 3, GOLD, 1.2)]
    head += arc((0, 0, 19), 15, 88, 10, 7, 7, 2.6, STEEL, tip=EDGE)
    head += arc((0, 0, 19), 15, 92, 154, 5, 7, 4.4, STEEL, tip=EDGE)
    return shaft(38, 4.4) + head + lashing(22, 4.4, TIMBER)


def fiber_net():
    """fiber_net: a long pole with a round hoop of cord on top and a pale net bag hanging from it."""
    hoop = arc((0, 0, 41), 8, -90, 270, 14, 2, 2, ROPE, plane="yz")
    bag = [blob(-4, 0, 38, 7, 12, 11, NET), blob(-7.5, 0, 34, 6, 8, 8, NET)]
    cords = [stick((-2, -5, 43), (-8, 0, 32), 1, ROPE), stick((-2, 5, 43), (-8, 0, 32), 1, ROPE),
             stick((-2, 0, 47), (-8, 0, 32), 1, ROPE)]
    return shaft(34, 3, HANDLE) + hoop + bag + cords + lashing(31, 3)


def vine_trap():
    """vine_trap: a pole with a woven cone of green vine, mouth to the front (+x) in bands of two
    greens, a coil round the mouth."""
    cone = []
    for k, (d, color) in enumerate(((16, LEAF_DARK), (14, MOSS), (11.5, LEAF_DARK), (8.5, MOSS), (5.5, LEAF_DARK))):
        cone.append(rod(3 - 3 * k, 0, 33 - d / 2, d, 3.2, color, 1.4, axis="x"))
    coil = arc((6, 0, 33), 8, -90, 270, 12, 1.8, 1.8, MOSS, plane="yz")
    return shaft(30, 3, HANDLE) + cone + coil + lashing(26, 3, MOSS)


def copper_hook():
    """copper_hook: a slim rod with a line hanging from the tip and a big round copper hook on it."""
    hook = [stick((0, 0, 37), (2, 0, 30), 0.9, ROPE)]
    hook += arc((5, 0, 26), 4, 150, -150, 8, 2.4, 2.0, COPPER)
    hook += [stick((2, 0, 30), (1.2, 0, 26), 2.4, COPPER), blob(1.6, 0, 24.5, 2.6, 2.4, 3.4, COPPER_BRIGHT, rot_y(math.radians(25)))]
    collar = [rod(0, 0, 36, 3.8, 2.4, COPPER, 1.0), rod(0, 0, 12, 5.5, 2.6, COPPER, 1.2)]
    return shaft(38, 3, HANDLE) + collar + hook


def trawl_net():
    """trawl_net: a wide iron hoop on a stout pole, a deep bag of knotted cord behind it and lead weights
    round the mouth."""
    hoop = arc((0, 0, 41), 10.5, -90, 270, 18, 2.6, 2.6, IRON, plane="yz")
    bag = [blob(-4, 0, 39, 9, 17, 16, NET), blob(-9, 0, 34, 9, 12, 12, NET), blob(-13, 0, 29.5, 6, 7, 7, ROPE)]
    cords = [stick((-1, y, z), (-13, 0, 30), 1.2, ROPE) for y, z in ((-9, 44), (9, 44), (0, 51), (-7, 35), (7, 35))]
    weights = [ball(0, 10.5 * math.sin(a), 39.4 + 10.5 * math.cos(a), 4.2, 4.2, 4.2, COPPER)
               for a in (math.radians(d) for d in (50, 110, 250, 310))]
    head = [dict(b, c=(b["c"][0] * 0.86, b["c"][1] * 0.86, b["c"][2] * 0.86), h=tuple(v * 0.86 for v in b["h"]), r=b["r"] * 0.86)
            for b in hoop + bag + cords + weights]
    return shaft(27, 3.6, HANDLE) + head + lashing(23, 3.6)


SIZE = 1.4         # every tool is drawn this much bigger than its measures: the monkey's fist is as
                   # wide as a handle is long, so a true-to-size tool reads as a toothpick


def grown(build):
    """`build` with every box grown by SIZE about the origin (the butt of the handle)."""
    def make():
        return [dict(b, c=tuple(v * SIZE for v in b["c"]), h=tuple(v * SIZE for v in b["h"]), r=b["r"] * SIZE)
                for b in build()]
    return make


TOOLS = {name: grown(build) for name, build in {
    "flint_axe": flint_axe,
    "bone_axe": bone_axe,
    "stone_pickaxe": stone_pickaxe,
    "copper_pickaxe": copper_pickaxe,
    "fiber_net": fiber_net,
    "vine_trap": vine_trap,
    "copper_hook": copper_hook,
    "smith_hammer": smith_hammer,
    "horn_axe": horn_axe,
    "ember_pickaxe": ember_pickaxe,
    "mason_hammer": mason_hammer,
    "iron_axe": iron_axe,
    "iron_pickaxe": iron_pickaxe,
    "trawl_net": trawl_net,
}.items()}


ICON_TILT = 38     # degrees the icon leans, the top going to -y (up and to the right on screen)


def leaned(boxes, degrees=ICON_TILT):
    """The tool leaned `degrees` about the x axis through its butt, the top toward -y, and lifted
    so its lowest point rests on the ground: every shape turns whole, no staircase."""
    turned = posed(boxes, rot_x(math.radians(degrees)), 0, 0, 0)
    low = min(b["c"][2] - _extent(b)[2] for b in turned)
    return [dict(b, c=(b["c"][0], b["c"][1], b["c"][2] - low)) for b in turned]


def icons():
    """tool_<id> → (the leaned model of the tool, its tile, the PNG it is drawn onto): one icon
    per tool (the tool is drawn at the middle of the tile). vox_icons.py renders them, bare, next
    to the items' icons; lib/scripts/build-ui-icons.py inks them."""
    return {"tool_" + name: ((lambda build=build: leaned(build())), (1, 1, 1), "icons/%s.png" % name)
            for name, build in TOOLS.items()}

