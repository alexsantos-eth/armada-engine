#!/usr/bin/env python3
# vox_models.py — the game's nature entities assembled from the clay pieces of vox_prefabs.py.
# (vox_buildings.py assembles the built ones: standing stones, houses and buildings.)
#
#   python3 vox_models.py                → parts.json and data.json in the folder of each
#                                          model's asset, lib/assets/<category>/<name>/ (asset_tree.py)
#   python3 vox_models.py --render       → …and each one rendered onto its asset as clay meshes (mesh_render.py)
#   python3 vox_models.py --render tree_3 bush     only those
#   python3 vox_models.py --parts        → only the parts.json files (see write_parts)
#
# Rendering needs Blender: the `blender` on the PATH, or the `bpy` pip module in this Python.
# A model fills the whole volume of its footprint (128 voxels per tile, 85 per block of
# height), the anchor tile's foot at (0, 0, 0): x runs down-right on screen, y down-left.
# Positions below are in voxels. Leaf blocks sit on the 28-voxel module.
import json
import math
import os
import shutil
import subprocess
import tempfile
import sys

import asset_tree
import vox_lib
from vox_prefabs import BIRCH, CHAR, DEADWOOD, SCALE, WOOD, MODULE, bent, blob, box, moved, parts_of, piece, spun, tile_volume, turned

M = MODULE
RING = [(-1, -1), (0, -1), (1, -1), (-1, 0), (0, 0), (1, 0), (-1, 1), (0, 1)]   # 3x3 without the front cell
FULL = RING + [(1, 1)]
PLUS = [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)]
QUAD = [(-.5, -.5), (.5, -.5), (-.5, .5), (.5, .5)]                            # 2x2


def put(name, x, y, z, variant="", turn=False, collect=None):
    boxes = piece(name, variant, collect)
    return moved(turned(boxes) if turn else boxes, x, y, z)


def layer(cells, x, y, z, variant="green", name="leaf_block", cell=M):
    """Leaf pieces on the cells of one layer, around (x, y)."""
    return [b for i, j in cells for b in put(name, x + i * cell, y + j * cell, z, variant)]


def trunk(x, y, pieces, variant="brown", name="trunk"):
    return [b for k in range(pieces) for b in put(name, x, y, k * M, variant)]


def fruits(spots):
    return [b for x, y, z in spots for b in put("fruit", x, y, z)]


def fruit_tree():
    """tree: a tall trunk and a dome (3x3 without the front block, a plus, one block), with fruit."""
    c = -6                                              # the crown sits toward the back
    return (trunk(0, 0, 3) + layer(RING, c, c, 84) + layer(PLUS, c, c, 112) + layer([(0, 0)], c, c, 140)
            + fruits([(35, 1, 94), (-11, 35, 101), (2, 35, 89), (7, 23, 126)]))


def leafy():
    """tree_2: a short trunk under a big round crown, three layers and a cap."""
    c = -5
    return (trunk(0, 0, 2) + layer(RING, c, c, 56) + layer(FULL, c, c, 84) + layer(PLUS, c, c, 112)
            + put("leaf_cap", c, c, 140, "green"))


def pine():
    """tree_3: a dark cone stepping in tier by tier down to a single block at the top."""
    c = -5
    return (trunk(0, 0, 2) + layer(RING, c, c, 40, "dark") + layer(PLUS, c, c, 68, "dark")
            + layer(QUAD, c, c, 96, "dark") + layer(QUAD, c, c, 124, "dark", "leaf_block_small", 22)
            + put("leaf_block", c, c, 144, "dark"))


def acacia():
    """tree_4: a bare trunk up to a wide flat canopy, and a side branch with a low pad."""
    c, cell = -6, 38
    return (trunk(c, c, 5) + layer(RING, c, c, 142, name="leaf_slab", cell=cell)
            + layer(PLUS, c, c, 155, name="leaf_slab", cell=cell)
            + put("branch", c + 20, c, 59, "brown") + put("trunk_thin", c + 30, c, 59, "brown")
            + layer(QUAD, c + 30, c, 82, name="leaf_tuft", cell=21))


def poplar():
    """tree_5: a slim column on a long trunk: three layers, a slimmer one and a cap."""
    c = -3
    return (trunk(c, c, 2) + layer(QUAD[:3], c, c, 42) + layer(QUAD, c, c, 70) + layer(QUAD, c, c, 98)
            + layer(QUAD, c, c, 126, name="leaf_block_small", cell=22) + put("leaf_cap", c, c, 146, "green"))


def fork():
    """tree_6: a short trunk in front that forks toward the back into a big high crown and a
    small low one, fruit in both."""
    tx, ty = 15, 15
    bx, by = tx - 30, ty                                # the big crown, over the branch toward −x
    sx, sy = tx, ty - 30                                # the small one, over the branch toward −y
    return (trunk(tx, ty, 2)
            + put("branch", tx - 17, ty, 50, "brown") + put("trunk_thin", bx, by, 50, "brown")
            + put("trunk_thin", bx, by, 78, "brown")
            + put("branch", tx, ty - 17, 45, "brown", turn=True) + put("trunk_thin", sx, sy, 45, "brown")
            + layer(QUAD, bx, by, 90) + layer(QUAD, bx, by, 118) + put("leaf_cap", bx, by, 146, "green")
            + layer(QUAD, sx, sy, 73, name="leaf_block_small", cell=22) + put("leaf_block_small", sx, sy, 95, "green")
            + fruits([(bx + 27, by + 6, 98), (bx - 8, by + 27, 126), (sx + 21, sy + 4, 80)]))


def birch():
    """tree_8: a white trunk, an autumn crown, a side branch with its own clump and red leaves."""
    c = -6
    return (trunk(-2, -2, 3, "birch") + layer(RING, c, c, 84, "autumn") + layer(PLUS, c, c, 112, "autumn")
            + put("leaf_cap", c, c, 140, "autumn")
            + put("branch", 15, -2, 50, "birch") + put("leaf_block", 38, -4, 42, "autumn")
            + fruits([(35, -3, 100), (-10, 35, 95), (15, 7, 121), (51, -3, 52)]))


def cypress():
    """tree_7: a narrow column: a short trunk, four layers of 2x2 (the lowest without its
    front block, so the trunk shows) and a cap at the ceiling."""
    c, foot = -2, 34
    out = trunk(c, c, 2) + layer(QUAD[:3], c, c, foot)
    for k in (1, 2, 3):
        out += layer(QUAD, c, c, foot + k * M)
    return out + put("leaf_cap", c, c, foot + 4 * M, "green")


def willow():
    """tree_9: a long bare trunk under a wide flat pad; a 2x2 blob sits on the pad and leaf tufts
    hang from its far corners, like weeping branches."""
    c = -6
    out = trunk(0, 0, 5) + layer(RING, c, c, 138, "green", name="leaf_slab", cell=38)
    out += layer(QUAD, c, c, 151, "green", name="leaf_slab", cell=38)
    out += put("leaf_tuft", c - 38, c + 38, 126, "green") + put("leaf_tuft", c + 38, c - 38, 126, "green")
    out += put("leaf_tuft", c - 38, c - 38, 126, "green")
    return out + fruits([(c + 55, c + 6, 141), (c + 6, c + 55, 141)])


def cedar():
    """tree_10: a dark conifer whose flat slab tiers step in toward the top, trunk showing
    between the boughs; a 2x2 of small blocks and one block crown it."""
    c = -5
    out = trunk(0, 0, 2, "brown") + layer(RING, c, c, 56, "dark", name="leaf_slab", cell=38)
    out += layer(PLUS, c, c, 78, "dark", name="leaf_slab", cell=38)
    out += layer([(0, 0)], c, c, 100, "dark", name="leaf_slab", cell=38)
    out += layer(QUAD, c, c, 122, "dark", name="leaf_block_small", cell=22)
    return out + put("leaf_block", c, c, 144, "dark")


def encina():
    """tree_11: a dense dark broadleaf: a low wide slab skirt, then full dark layers closing in
    to a small block at the top."""
    c = -6
    out = trunk(0, 0, 3) + layer(RING, c, c, 80, "dark", name="leaf_slab", cell=38)
    out += layer(FULL, c, c, 93, "dark") + layer(PLUS, c, c, 121, "dark")
    return out + put("leaf_block_small", c, c, 148, "dark")


def cherry():
    """tree_12: a tall bare trunk carrying a blossom crown: ring, full, and a pink cap."""
    c = -6
    out = trunk(0, 0, 3) + layer(RING, c, c, 84, "blossom") + layer(FULL, c, c, 112, "blossom")
    return out + put("leaf_cap", c, c, 140, "blossom")


def golden_poplar():
    """tree_13: the poplar column in autumn gold: three 2x2 layers, a slimmer one and a cap."""
    c = -3
    return (trunk(c, c, 2) + layer(QUAD[:3], c, c, 42, "autumn") + layer(QUAD, c, c, 70, "autumn")
            + layer(QUAD, c, c, 98, "autumn") + layer(QUAD, c, c, 126, "autumn", name="leaf_block_small", cell=22)
            + put("leaf_cap", c, c, 146, "autumn"))


def bush():
    """bush: no trunk, a low mound of leaf blocks with berries."""
    c = -4
    return (layer(RING, c, c, 0) + layer(PLUS, c, c, 28)
            + fruits([(c + 41, c + 4, 10), (c - 24, c + 41, 8), (c + 13, c + 30, 40)]))


def grove(axis):
    """grove: an oak, a dark fir and a sapling over a fallen log, a stump, two bushes, two rocks
    and toadstools, two tiles long along `axis`. Written once along (u, v) from the middle of
    the footprint and laid out for either orientation, never mirrored."""
    def at(u, v):
        return (64 + u, v) if axis == "x" else (v, 64 + u)

    def lay(name, u, v, z, variant="", long=False):
        return put(name, *at(u, v), z, variant, turn=long and axis == "y")

    oak, fir, sap, log = at(-49, -10), at(36, 18), at(94, -22), (-6, 45)
    out = trunk(*oak, 3) + layer(RING, *oak, 86) + layer(QUAD, *oak, 114) + put("leaf_cap", *oak, 142, "green")
    out += trunk(*fir, 2) + layer(RING, *fir, 62, "dark") + layer(PLUS, *fir, 90, "dark")
    out += put("leaf_cap", *fir, 118, "dark")
    out += trunk(*sap, 2, name="trunk_thin") + layer(QUAD, *sap, 55, name="leaf_block_small", cell=22)
    out += put("leaf_block", *sap, 77, "green")
    out += lay("log", *log, 0, long=True) + lay("stump", -75, 48, 0)
    out += lay("leaf_block_small", 76, 40, 0, "green") + lay("leaf_tuft", -99, 35, 0, "dark")
    out += lay("rock_l", -2, -49, 0, long=True) + lay("rock_s", 45, -42, 0, long=True)
    out += lay("mushroom", log[0] - 14, log[1] + 9, 0) + lay("mushroom", log[0] - 24, log[1] - 9, 0)
    return out + fruits([(oak[0] + 41, oak[1] + 5, 94), (oak[0] - 6, oak[1] + 41, 100),
                         (fir[0] + 41, fir[1] + 3, 72), (sap[0] + 21, sap[1] + 8, 62)])


def grove_autumn(axis):
    """grove_autumn: a white birch and a big rounded autumn oak over fallen leaves, a stump and
    toadstools, two tiles long along `axis`. Written once along (u, v) from the middle of the
    footprint and laid out for either orientation, never mirrored."""
    def at(u, v):
        return (64 + u, v) if axis == "x" else (v, 64 + u)

    def lay(name, u, v, z, variant="", long=False):
        return put(name, *at(u, v), z, variant, turn=long and axis == "y")

    birch, oak, sap, stump = at(-52, -14), at(30, 14), at(88, -22), at(-82, 46)
    out = trunk(*birch, 3, "birch") + layer(RING, *birch, 84, "autumn") + layer(PLUS, *birch, 112, "autumn")
    out += put("leaf_cap", *birch, 140, "autumn")
    out += trunk(*oak, 2) + layer(RING, *oak, 56, "autumn") + layer(FULL, *oak, 84, "autumn")
    out += layer(PLUS, *oak, 112, "autumn") + put("leaf_cap", *oak, 140, "autumn")
    out += trunk(*sap, 2, name="trunk_thin")
    out += layer(QUAD, *sap, 56, "autumn", name="leaf_block_small", cell=22) + put("leaf_block", *sap, 78, "autumn")
    out += lay("stump", *stump, 0) + lay("fallen_leaf", -6, 42, 0, "ochre") + lay("fallen_leaf", 26, -44, 0, "rust")
    out += lay("fallen_leaf", -88, 26, 0, "ochre") + lay("fallen_leaf", 62, 44, 0, "rust")
    out += lay("mushroom", stump[0] - 12, stump[1] + 7, 0) + lay("mushroom", stump[0] + 10, stump[1] + 12, 0)
    return out + fruits([(oak[0] + 41, oak[1] + 6, 94), (oak[0] - 6, oak[1] - 41, 100),
                         (birch[0] + 41, birch[1] + 4, 92)])


def grove_pine(axis):
    """grove_pine: a tiered fir and a slab-boughed cedar over a fallen log, mushrooms and a
    stone, two tiles long along `axis`. Written once along (u, v) from the middle of the
    footprint and laid out for either orientation, never mirrored."""
    def at(u, v):
        return (64 + u, v) if axis == "x" else (v, 64 + u)

    def lay(name, u, v, z, variant="", long=False):
        return put(name, *at(u, v), z, variant, turn=long and axis == "y")

    fir, cedar, log = at(-56, -20), at(52, 0), (-8, 44)
    out = trunk(*fir, 2) + layer(RING, *fir, 48, "dark") + layer(PLUS, *fir, 76, "dark")
    out += layer(QUAD, *fir, 104, "dark") + layer(QUAD, *fir, 132, "dark", name="leaf_block_small", cell=22)
    out += put("leaf_block", *fir, 144, "dark")
    out += trunk(*cedar, 2, "brown") + layer(RING, *cedar, 56, "dark", name="leaf_slab", cell=38)
    out += layer(PLUS, *cedar, 78, "dark", name="leaf_slab", cell=38)
    out += layer([(0, 0)], *cedar, 100, "dark", name="leaf_slab", cell=38)
    out += layer(QUAD, *cedar, 122, "dark", name="leaf_block_small", cell=22)
    out += put("leaf_block", *cedar, 144, "dark")
    out += lay("log", *log, 0, long=True) + lay("rock_s", 78, -36, 0)
    out += lay("mushroom", log[0] - 16, log[1] + 12, 0) + lay("mushroom", log[0] + 12, log[1] - 10, 0)
    return out


def rock_medium():
    """rock_medium: one big slab boulder, moss on its back."""
    return put("rock_l", 0, -2, 0)


def rock_medium_2():
    """rock_medium_2: a boulder settled among a pebble, a small one and moss."""
    return (put("rock_l", -10, 4, 0) + put("pebble_l", 16, -12, 0)
            + put("pebble_m", 2, -16, 0) + put("moss_patch", 12, 14, 0))


def rock_small():
    """rock_small: one loose dark stone, resting off-centre."""
    return put("rock_s", 3, -4, 0)


def rock_small_2():
    """rock_small_2: a stone with a pale pebble, a small one and a dab of moss for company."""
    return (put("rock_s", -12, -2, 0) + put("pebble_l", 10, -10, 0) + put("moss_patch", 12, 10, 0)
            + put("pebble_s", -4, 16, 0))


def rock_small_3():
    """rock_small_3: a low pile of pebbles scattered over the tile."""
    return (put("pebble_l", -9, 5, 0) + put("pebble_m", 11, -7, 0) + put("pebble_s", 4, 15, 0)
            + put("pebble_s", -15, -13, 0))


# ------------------------------------------------------------------- more forest variants

def oak_wide():
    """tree_14: a broad oak: a short trunk under a wide slab skirt, two fuller layers and a cap."""
    c = -5
    return (trunk(0, 0, 3) + layer(FULL, c, c, 58, name="leaf_slab", cell=38)
            + layer(FULL, c, c, 71, name="leaf_slab", cell=38) + layer(PLUS, c, c, 84)
            + layer(PLUS, c, c, 112) + put("leaf_cap", c, c, 140, "green"))


def sapling():
    """tree_15: a young tree: a thin pole of a trunk and a small crown of small blocks."""
    c = -3
    return (trunk(c, c, 4, name="trunk_thin") + layer(QUAD, c, c, 106, name="leaf_block_small", cell=22)
            + put("leaf_block_small", c, c, 126, "green") + put("leaf_block_small", c, c, 146, "green"))


def spruce_slim():
    """tree_16: a tall slim dark conifer: a long bare pole, then five narrow tiers closing to a point."""
    c = -3
    out = trunk(c, c, 2, name="trunk_thin") + layer(QUAD[:3], c, c, 50, "dark", "leaf_block_small", 22)
    for z in (70, 90, 110):
        out += layer(QUAD, c, c, z, "dark", "leaf_block_small", 22)
    return out + put("leaf_block_small", c, c, 130, "dark") + put("leaf_block_small", c, c, 150, "dark")


def windswept():
    """tree_17: a crown blown toward the back: each layer shifted a half block further."""
    return (trunk(0, 0, 3) + layer(RING, -4, -4, 84) + layer(PLUS, -12, -12, 112)
            + put("leaf_cap", -18, -18, 140, "green") + put("leaf_block", -8, 24, 100, "green")
            + put("leaf_tuft", 20, -22, 92, "green"))


def birch_green():
    """tree_18: a white trunk under a green crown, a side branch with a clump."""
    c = -6
    return (trunk(-2, -2, 3, "birch") + layer(RING, c, c, 84) + layer(PLUS, c, c, 112)
            + put("leaf_cap", c, c, 140, "green")
            + put("branch", 15, -2, 50, "birch") + put("leaf_block", 38, -4, 42, "green"))


def sparse_oak():
    """tree_19: an old thin-crowned tree: the layers have gaps, so the sky and the boughs show."""
    c = -6
    return (trunk(0, 0, 3) + layer([(-1, -1), (0, -1), (0, 0), (-1, 1), (0, 1)], c, c, 84)
            + layer([(0, 0), (0, 1), (-1, 1)], c, c, 112) + put("leaf_cap", c, c, 140, "green")
            + put("branch", 15, 2, 56, "brown") + put("leaf_tuft", 36, 2, 58, "green"))


def maple():
    """tree_20: a round autumn maple: three full layers and a cap, red leaves on the face."""
    c = -5
    return (trunk(0, 0, 2) + layer(RING, c, c, 56, "autumn") + layer(FULL, c, c, 84, "autumn")
            + layer(PLUS, c, c, 112, "autumn") + put("leaf_cap", c, c, 140, "autumn")
            + fruits([(c + 41, c + 4, 94), (c - 4, c + 41, 66)]))


def fir_broad():
    """tree_21: a broad dark fir: a full skirt closing in tier by tier to a single block."""
    c = -5
    return (trunk(0, 0, 2) + layer(RING, c, c, 38, "dark") + layer(FULL, c, c, 66, "dark")
            + layer(PLUS, c, c, 94, "dark") + layer(QUAD, c, c, 122, "dark", "leaf_block_small", 22)
            + put("leaf_block", c, c, 144, "dark"))


def acacia_low():
    """tree_22: a wide umbrella on a long trunk, a leaning branch with a pad on the other side."""
    c, cell = -6, 38
    return (trunk(c, c, 5) + layer(PLUS, c, c, 142, name="leaf_slab", cell=cell)
            + layer([(0, 0)], c, c, 155, name="leaf_slab", cell=cell)
            + put("branch", c - 10, c + 20, 66, "brown", turn=True) + put("trunk_thin", c - 6, c + 30, 66, "brown")
            + layer(QUAD, c - 6, c + 30, 94, name="leaf_tuft", cell=21))


def column_tree():
    """tree_24: a bunch of tall leaf columns standing up from a short trunk, a dome between them."""
    c = -4
    return (trunk(0, 0, 2) + layer(QUAD, c, c, 50, name="leaf_column", cell=20)
            + layer(PLUS, c, c, 86, name="leaf_column", cell=20) + put("leaf_column", c, c, 114, "green")
            + put("leaf_dome", c, c, 150, "green"))


def beam_oak():
    """tree_25: a stout trunk carrying crossed boughs, a block layer and a cap."""
    c = -5
    return (trunk(0, 0, 3, name="trunk_thick")
            + put("leaf_beam", c, c - 14, 84, "green") + put("leaf_beam", c, c + 14, 84, "green")
            + put("leaf_beam", c - 14, c, 100, "green", turn=True) + put("leaf_beam", c + 14, c, 100, "green", turn=True)
            + layer(PLUS, c, c, 116) + put("leaf_cap", c, c, 142, "green"))


def weeping():
    """tree_26: a weeping tree: slab tiers on a trunk, strands hanging round the skirt."""
    c = -6
    out = trunk(0, 0, 4) + layer(RING, c, c, 112, name="leaf_slab", cell=38)
    out += layer(FULL, c, c, 125, name="leaf_slab", cell=38) + layer(PLUS, c, c, 138)
    for i, j in ((-1, -1), (0, -1), (1, -1), (-1, 0), (-1, 1), (0, 1)):
        out += put("leaf_drop", c + i * 38 + (-6 if i < 0 else 6 if i > 0 else 0), c + j * 38, 92, "green")
    return out


def elder_oak():
    """tree_27: a squat old oak: a flared root, a stout trunk and three wide layers under a dome."""
    c = -5
    out = put("trunk_root", 0, 0, 0, "brown") + [b for k in range(2) for b in put("trunk_thick", 0, 0, 10 + k * 28, "brown")]
    return (out + layer(RING, c, c, 66) + layer(FULL, c, c, 94) + layer(PLUS, c, c, 122)
            + put("leaf_dome", c, c, 148, "green") + put("branch_long", 20, 0, 52, "brown"))


def grove_birch(axis):
    """grove_birch: a green birch, a sparse oak and a sapling over a stump, a bush, fallen leaves
    and toadstools, two tiles long along `axis`. Laid out for either orientation, never mirrored."""
    def at(u, v):
        return (64 + u, v) if axis == "x" else (v, 64 + u)

    def lay(name, u, v, z, variant="", long=False):
        return put(name, *at(u, v), z, variant, turn=long and axis == "y")

    birch, oak, sap = at(-74, 10), at(40, -10), at(104, 34)
    out = trunk(*birch, 3, "birch") + layer(RING, *birch, 84) + layer(PLUS, *birch, 112)
    out += put("leaf_cap", *birch, 140, "green")
    out += trunk(*oak, 3) + layer([(-1, -1), (0, -1), (0, 0), (-1, 1), (0, 1)], *oak, 86)
    out += layer([(0, 0), (0, 1), (-1, 1)], *oak, 114) + put("leaf_cap", *oak, 142, "green")
    out += trunk(*sap, 3, name="trunk_thin") + layer(QUAD, *sap, 70, name="leaf_block_small", cell=22)
    out += put("leaf_block_small", *sap, 92, "green")
    out += lay("stump", -20, 46, 0) + lay("fallen_leaf", 50, 40, 0, "ochre") + lay("fallen_leaf", -90, -34, 0, "rust")
    out += lay("mushroom", -30, 40, 0) + lay("mushroom", -12, 52, 0)
    return out + lay("rock_s", 8, 40, 0, long=True)


# ---------------------------------------------------------------------------------- the beach

def crown(x, y, z, variant="green"):
    """A palm crown at the top of its trunk (x, y, z): seven fronds hanging out around a tuft,
    one small block on top. The frond toward the front (+x +y) is left out, like the front
    block of a tree's lowest layer, so the coconuts and the top of the trunk show."""
    out = put("leaf_tuft", x, y, z - 6, variant)
    for q in range(4):
        out += moved(spun(piece("frond", variant), q), x, y, z)
        if q:
            out += moved(spun(piece("frond_diag", variant), q), x, y, z)
    return out + put("leaf_block_small", x, y, z + 4, variant)


def palm_trunk(base, top, segments, bend=2.0):
    """`segments` ringed segments from `base` (x, y) to `top`, the lean growing toward the top
    (bend 1 is straight lines, 2 a palm's curve). Returns the boxes and the top of the trunk."""
    out = []
    for k in range(segments):
        t = (k / max(segments - 1, 1)) ** bend
        x = base[0] + (top[0] - base[0]) * t
        y = base[1] + (top[1] - base[1]) * t
        out += put("palm_trunk", x, y, k * 14)
    return out, segments * 14


def coconuts(x, y, z):
    """Three coconuts hanging under a crown, on its lit and its shaded side."""
    return (put("coconut", x + 11, y + 3, z) + put("coconut", x + 3, y + 11, z - 1)
            + put("coconut", x + 10, y + 10, z - 8))


def palm_tall():
    """palm_tall: three blocks: a long ringed trunk leaning gently back, the crown and coconuts."""
    top = (-8, -8)
    trunk_boxes, h = palm_trunk((2, 2), top, 16)
    return trunk_boxes + crown(*top, h + 4) + coconuts(*top, h - 8)


def palm():
    """palm: the medium palm, two blocks, a straighter trunk under a darker crown."""
    top = (-4, -4)
    trunk_boxes, h = palm_trunk((2, 2), top, 10)
    return trunk_boxes + crown(*top, h + 4, "dark") + coconuts(*top, h - 8)


def palm_bent():
    """palm_bent: two blocks; the trunk bows out toward the sea (up-right on screen), coconuts
    fallen at its foot."""
    top = (-6, -8)
    trunk_boxes, h = palm_trunk((12, 28), top, 10, bend=1.6)
    return (trunk_boxes + crown(*top, h + 4) + coconuts(*top, h - 8)
            + put("coconut", 30, 30, 0) + put("coconut_half", 40, 18, 0))


def coconut_pile():
    """coconuts: a heap of coconuts fallen on the sand, one split open, and two shells."""
    return (put("coconut", -10, -6, 0) + put("coconut", 3, -12, 0) + put("coconut", -4, 7, 0)
            + put("coconut", 9, 2, 0) + put("coconut", -3, -4, 10) + put("coconut_half", 22, 14, 0)
            + put("coconut_half", -22, 22, 0) + put("shell", -26, -22, 0, "pink") + put("shell", 30, -16, 0, "white"))


def driftwood():
    """driftwood: two bleached logs washed up across each other, a rock and a shell."""
    return (put("driftwood", -6, -8, 0) + put("driftwood", 4, 2, 12, turn=True)
            + put("rock_s", -30, 26, 0) + put("shell", 30, 22, 0, "pink"))


def beach_rocks():
    """beach_rocks: a big sand boulder, a grey one behind it, a small stone, pebbles and a crab."""
    return (put("beach_rock", -18, -6, 0, "sand") + put("beach_rock", 28, -30, 0, "grey")
            + put("stone_block", -28, 34, 0, "sand") + put("pebble_l", 36, 14, 0)
            + put("pebble_m", 4, 34, 0) + put("crab", 22, 20, 0))


def palm_grove(axis):
    """palm_grove: a tall palm, a medium one, a young one and a palm bowing out toward the
    front, over coconuts, a bleached log and a rock, two tiles long along `axis`. Written once
    along (u, v) from the middle of the footprint and laid out for either orientation; the
    crowns step down from the back to the front so each one shows."""
    def at(u, v):
        return (64 + u, v) if axis == "x" else (v, 64 + u)

    def lay(name, u, v, z, variant="", long=False):
        return put(name, *at(u, v), z, variant, turn=long and axis == "y")

    def palm_at(base, top, segments, variant, bend=2.0):
        boxes, h = palm_trunk(at(*base), at(*top), segments, bend)
        return boxes + crown(*at(*top), h + 4, variant) + coconuts(*at(*top), h - 8)

    out = palm_at((-66, -4), (-72, -8), 16, "green")                 # the tall one, at the back
    out += palm_at((-4, 6), (-8, 2), 10, "dark")                      # the medium one
    out += palm_at((44, -14), (68, -6), 9, "green", bend=1.6)         # bowing out toward +u
    out += palm_at((14, 10), (14, 8), 6, "dark")                     # a young one in front
    out += lay("driftwood", 20, 36, 0, long=True) + lay("rock_s", 96, 34, 0)
    out += lay("coconut", -20, 18, 0) + lay("coconut", -12, 24, 0) + lay("coconut_half", 84, 14, 0)
    return out + lay("coconut", 4, 40, 12) + lay("shell", -96, 30, 0, "pink")


def palm_young():
    """palm_young: a short young palm, two blocks, a pale crown on a slender straight trunk."""
    top = (-2, -2)
    trunk_boxes, h = palm_trunk((2, 2), top, 8, bend=1.2)
    return trunk_boxes + crown(*top, h + 4, "green")


def palm_lean():
    """palm_lean: a palm leaning hard toward the back, its coconuts bunched under the crown."""
    top = (-8, -6)
    trunk_boxes, h = palm_trunk((16, 14), top, 10, bend=1.5)
    return trunk_boxes + crown(*top, h + 4, "green") + coconuts(*top, h - 8)


def palm_slim():
    """palm_slim: three blocks, a very tall straight slim palm under a dark crown."""
    top = (-2, -2)
    trunk_boxes, h = palm_trunk((2, 2), top, 16, bend=1.3)
    return trunk_boxes + crown(*top, h + 4, "dark") + coconuts(*top, h - 8)


def crown_short(x, y, z, variant="green", rising=False):
    """A dense crown of short fronds (or young, rising ones) around a tuft; the front one left out."""
    name = "frond_up" if rising else "frond_short"
    out = put("leaf_tuft", x, y, z - 6, variant)
    for q in range(4):
        out += moved(spun(piece(name, variant), q), x, y, z)
        if q:
            out += moved(spun(piece(name + "_diag", variant), q), x, y, z)
    return out + put("leaf_block_small", x, y, z + 4, variant)


def palm_fan():
    """palm_fan: a mid palm with a dense crown of short fronds on a straight trunk."""
    top = (-4, -4)
    trunk_boxes, h = palm_trunk((2, 2), top, 10, bend=1.3)
    return trunk_boxes + crown_short(*top, h + 4, "green") + coconuts(*top, h - 8)


def palm_sprout():
    """palm_sprout: a young palm with its fronds still standing up."""
    top = (-2, -2)
    trunk_boxes, h = palm_trunk((2, 2), top, 7, bend=1.2)
    return trunk_boxes + crown_short(*top, h + 4, "green", rising=True)


def palm_cluster():
    """palm_cluster: three young palms in one tile, of different heights."""
    parts = [((-18, 14), (-22, 10), 6, "green"), ((16, -10), (12, -14), 9, "dark"), ((20, 24), (22, 20), 4, "green")]
    out = []
    for base, top, n, v in parts:
        boxes, h = palm_trunk(base, top, n, 1.3)
        out += boxes + crown_short(*top, h + 4, v, rising=True)
    return out


def palm_grove_2(axis):
    """palm_grove_2: a leaning pair at the back, a slim palm, a bowing one at the front and a
    young one, over coconuts, a shell and a rock, two tiles long along `axis`."""
    def at(u, v):
        return (64 + u, v) if axis == "x" else (v, 64 + u)

    def lay(name, u, v, z, variant="", long=False):
        return put(name, *at(u, v), z, variant, turn=long and axis == "y")

    def palm_at(base, top, segments, variant, bend=2.0):
        boxes, h = palm_trunk(at(*base), at(*top), segments, bend)
        return boxes + crown(*at(*top), h + 4, variant) + coconuts(*at(*top), h - 8)

    def palm_sprout_at(u, v, segments):
        boxes, h = palm_trunk(at(u + 2, v + 2), at(u, v), segments, 1.2)
        return boxes + crown_short(*at(u, v), h + 4, "dark", rising=True)

    out = palm_sprout_at(-34, 8, 5)                                    # young ones sit low, clear of the big crowns
    out += palm_sprout_at(36, -8, 4)
    out += palm_at((-68, -2), (-70, -6), 15, "green")                   # the tall slim one, at the back
    out += palm_at((2, 6), (2, 4), 10, "dark")                          # the medium one
    out += palm_at((64, -2), (70, -4), 12, "green", bend=1.5)           # bowing out toward +u
    out += lay("coconut", 22, 38, 0) + lay("coconut_half", 32, 30, 0) + lay("rock_s", -50, 38, 0)
    return out + lay("shell", 8, -40, 0, "white") + lay("driftwood", 92, 36, 0, long=True)


# ------------------------------------------------------------------------ the open field
def mushrooms():
    """mushrooms: three clumps of toadstools and small mushrooms on moss, low enough to walk over.
    Only the big toadstools are collectable: the small mushrooms are scenery."""
    small = dict(collect=False)
    out = put("toadstool", -22, -20, 0, "red") + put("mushroom", -4, -32, 0, **small) + put("mushroom", -36, -4, 0, **small)
    out += put("moss_patch", -20, -2, 0) + put("toadstool", -34, -36, 0, "red")
    out += put("toadstool", 26, -8, 0, "tan") + put("mushroom", 38, 10, 0, **small) + put("mushroom", 16, -26, 0, **small)
    out += put("toadstool", 4, 26, 0, "red") + put("mushroom", -12, 36, 0, **small) + put("mushroom", 18, 38, 0, **small)
    return out + put("fallen_leaf", 34, 34, 0, "ochre") + put("fallen_leaf", -38, 24, 0, "rust")


def flower_bed(colors, tall):
    """flower_bed: two strips of turned earth, three mounds each, with a garden flower on every mound,
    low enough to walk over; `colors` are the petals of the big flowers and `tall` swaps one flower
    of each strip for a sunflower."""
    out = []
    for row, y in enumerate((-30, 30)):
        for k, x in enumerate((-36, 0, 36)):
            out += put("earth_mound", x, y, 0, "dark")
            if tall and k == 1:
                out += put("sunflower", x, y, 20)
            elif (row + k) % 2 == 0:
                out += put("flower_big", x, y, 20, colors[(row * 3 + k) % len(colors)])
            else:
                out += put("wildflower", x, y, 20, "red" if (row + k) % 4 == 1 else "white")
    return out


def tall_grass():
    """tall_grass: three tufts of tall grass, green and fresh, with one red wildflower."""
    spots = [(-22, -18, "green"), (24, -6, "light"), (-4, 26, "green")]
    return [b for x, y, v in spots for b in put("grass_tuft", x, y, 0, v)] + put("wildflower", 8, 8, 0, "red")


def tall_grass_2():
    """tall_grass_2: three half-dry tufts, two straw-coloured and a green one, a flower and a sprout."""
    spots = [(-20, -22, "dry"), (22, -2, "green"), (-14, 24, "dry")]
    return ([b for x, y, v in spots for b in put("grass_tuft", x, y, 0, v)]
            + put("wildflower", 14, 22, 0, "white") + put("sprout", 2, 2, 0))


def fallen_log(axis):
    """fallen_log: an old trunk fallen along `axis`, two tiles long: its torn root plate at the
    back end, a broken bough standing up, moss and toadstools on it and grass round it."""
    def at(u, v):
        return (64 + u, v) if axis == "x" else (v, 64 + u)

    def lay(name, u, v, z, variant="", long=False):
        return put(name, *at(u, v), z, variant, turn=long and axis == "y")

    out = lay("log_long", 10, -4, 0, long=True) + lay("root_plate", -72, -4, 0, long=True)
    out += lay("trunk_thin", 44, -4, 19, "brown") + lay("leaf_tuft", 60, -2, 19, "green")
    out += lay("mushroom", -36, -2, 19) + lay("mushroom", -24, 2, 19)
    out += lay("toadstool", -10, 22, 0, "tan") + lay("mushroom", 4, 24, 0)
    out += lay("grass_tuft", 96, 26, 0, "green") + lay("grass_tuft", -104, -34, 0, "dry")
    return out + lay("grass_tuft", 40, 30, 0, "light") + lay("rock_s", -40, 34, 0)


def peat_puddle():
    """peat_puddle: two pools of murky water in wet peat, reeds with cattails at the back."""
    out = put("puddle", -6, -4, 0) + put("puddle", 22, 22, 0)
    for x, y in ((-34, -30), (-24, -36), (-40, -18), (-18, -28), (-30, -8), (8, -36)):
        out += put("reed", x, y, 0)
    return out + put("grass_tuft", -44, 30, 0, "dry") + put("rock_s", 40, -16, 0) + put("moss_patch", 30, -30, 0)


# ------------------------------------------------------------------------ the bare ground
def bone_pile():
    """bone_pile: what is left of an ox on the bare ground: a ribcage still standing over its
    spine, the horned skull in front and leg bones scattered round it. Low enough to walk over."""
    out = [b for k, x in enumerate((-30, -22, -14, -6, 2)) for b in put("rib", x, -6 + (k % 2), 0)]
    out += put("bone", -14, -6, 15) + put("bone", 6, -6, 13)
    out += put("skull_horned", 24, -10, 0)
    out += put("bone", -30, 30, 0, turn=True) + put("bone", 6, 30, 0) + put("bone", 34, 22, 0, turn=True)
    out += put("bone", -38, -36, 0) + put("rib", 22, 38, 0, turn=True)
    return out + put("pebble_m", 40, -34, 0) + put("pebble_s", -10, 42, 0) + put("grass_tuft", -40, 6, 0, "dry")


def dry_thistle():
    """dry_thistle: a clump of dry, spiny thistles, brown stalks and faded heads, among a dry
    grass tuft and a stone."""
    out = put("thistle", -16, -12, 0) + put("thistle", 10, -24, 0) + put("thistle_short", -4, 16, 0)
    out += put("thistle_short", 24, 8, 0) + put("thistle_short", -30, 20, 0)
    return out + put("grass_tuft", 30, 34, 0, "dry") + put("rock_s", -34, -34, 0) + put("pebble_m", 6, 40, 0)


def limb(x, y, z, dx, dy, steps, rise=6, thick=7, color=DEADWOOD):
    """A bare limb leaning out of a trunk: one bough reaching `steps` along (dx, dy) and `rise`
    higher each step, bowing up a little toward its tip and thinning from `thick` to a twig."""
    n = max(1, steps - 1)
    end = (x + dx * n, y + dy * n, z + rise * n + rise + 1.5)
    start = (x, y, z + 1.5)
    points = [tuple(start[i] + (end[i] - start[i]) * t for i in range(3)) for t in (0, 0.35, 0.7, 1)]
    sag = rise * n * 0.12
    points = [(p[0], p[1], p[2] - sag * math.sin(math.pi * t)) for p, t in zip(points, (0, 0.35, 0.7, 1))]
    return bent(points, (thick, thick * 0.8, max(3, thick * 0.6), 2.6), color)



def dead_tree():
    """dead_tree: a tree long dead on the bare ground: a weathered trunk flaring at its foot and
    kinking as it thins, bare limbs leaning out and up on every side, one fork at its crown, and
    a dead limb fallen at its foot."""
    out = put("trunk_root", 0, 0, 0, "dead") + put("trunk_thick", 0, 0, 0, "dead")
    out += put("trunk", -1, -1, M, "dead") + put("trunk_thin", -3, -2, 2 * M, "dead")
    out += put("trunk_thin", -6, -3, 3 * M, "dead") + put("trunk_thin", -8, -5, 4 * M, "dead")
    out += limb(4, 2, 44, 5, 1, 7)                       # low and long, toward the lit side
    out += limb(-4, -5, 66, -1, -5, 7)                   # toward −y
    out += limb(-2, 2, 86, 3, 4, 7, thick=6)             # toward the viewer
    out += limb(-10, -6, 100, -5, 1, 5, thick=6)         # toward −x
    out += limb(-8, -5, 132, 4, -2, 5, thick=5) + limb(-8, -5, 132, -3, 3, 5, thick=5)   # the fork
    out += limb(28, 9, 78, 2, -3, 4, thick=5)            # a twig off the low limb
    out += put("branch_long", 30, 40, 0, "dead") + put("branch", -30, 22, 0, "dead", turn=True)
    return out + put("grass_tuft", -40, 34, 0, "dry") + put("rock_s", -36, -40, 0) + put("pebble_m", 44, -30, 0)


def snag():
    """snag: the broken stump of a dead tree, snapped into a ragged crown of splinters, one bough
    still leaning off it and a length of the fallen trunk at its foot."""
    out = put("trunk_thick", 0, 0, 0, "dead") + [blob(-2, -2, M + 5, 19, 19, 16, DEADWOOD)]
    for x, y, h, w in ((-7, -7, 30, 6), (2, -8, 22, 5), (-8, 2, 18, 5), (4, 4, 12, 6), (6, -3, 16, 4)):
        lean = (x * 0.12, y * 0.12)                                        # the splinters, splayed
        out += bent(((x, y, M + 8), (x + lean[0] * h * 0.4, y + lean[1] * h * 0.4, M + 10 + h * 0.6),
                     (x + lean[0] * h * 0.6, y + lean[1] * h * 0.6, M + 10 + h)), (w, w * 0.7, 1.6), DEADWOOD)
    out += limb(8, 4, 30, 5, 2, 6, thick=7)
    out += put("branch_long", 24, 40, 0, "dead") + put("branch", -36, 24, 0, "dead", turn=True)
    return out + put("grass_tuft", 34, -34, 0, "dry") + put("pebble_l", -36, -32, 0) + put("pebble_s", 44, 10, 0)


def dead_bush():
    """dead_bush: a tangle of bare grey twigs fanning out of one root, leaning every way and
    crossing, dry grass at its foot."""
    out = [box(-4, -4, 0, 12, 12, 8, DEADWOOD, 5)]
    for dx, dy, steps, z in ((4, 1, 6, 4), (-1, 4, 6, 6), (-4, -1, 5, 4), (1, -4, 5, 8),
                             (3, 3, 6, 10), (-3, 3, 5, 12), (3, -3, 5, 14), (0, 0, 7, 6)):
        out += limb(-4 + dx, -4 + dy, z, dx, dy, steps, rise=7, thick=6)
    return out + put("grass_tuft", 30, 30, 0, "dry") + put("pebble_m", -34, 34, 0) + put("thistle_short", 36, -30, 0)


def dry_grass():
    """dry_grass: tufts of dead, straw-coloured grass on the bare ground, a short thistle among
    them."""
    spots = [(-24, -16, "dry"), (20, -24, "dry"), (2, 22, "dry"), (-30, 30, "dry")]
    out = [b for x, y, v in spots for b in put("grass_tuft", x, y, 0, v)]
    return out + put("thistle_short", 28, 18, 0) + put("pebble_s", -6, -2, 0)


def dry_grass_2():
    """dry_grass_2: a wider patch of dry grass, one tuft still a little green, and two stones."""
    spots = [(-28, -24, "dry"), (6, -30, "dry"), (30, 4, "dry"), (-8, 12, "light"), (16, 34, "dry")]
    out = [b for x, y, v in spots for b in put("grass_tuft", x, y, 0, v)]
    return out + put("rock_s", -32, 30, 0) + put("pebble_m", 40, -36, 0)


# name → (builder, tiles, the asset its render replaces, under lib/assets)
def scatter(spots, z, variant="dark", name="leaf_tuft"):
    """One piece at each (x, y) spot, all with their base at z."""
    return [b for x, y in spots for b in put(name, x, y, z, variant)]


def gaunt_pine():
    """ground_pine: a pine bitten thin by the wind: a long bare trunk, and its dark needles in
    a few loose clumps that leave the sky between them, the front always open."""
    c = -4
    out = trunk(0, 0, 2) + [b for z in (56, 84, 112, 140) for b in put("trunk_thin", c, c, z, "brown")]
    out += scatter([(c + 17, c - 4), (c - 17, c + 2), (c - 2, c - 17)], 50)
    out += scatter([(c + 14, c + 3), (c - 12, c - 12), (c - 12, c + 14)], 78)
    out += scatter([(c + 12, c - 8), (c - 11, c + 4)], 104)
    out += scatter([(c, c)], 128, name="leaf_block_small") + scatter([(c + 2, c + 2)], 152)
    return out


def dry_fir():
    """ground_fir: a narrow fir on poor soil: a stout trunk, four short tiers of dark boughs
    that shrink to a spike, thin enough to read the trunk through them."""
    c = -3
    out = trunk(0, 0, 2) + put("trunk_thin", c, c, 56, "brown") + put("trunk_thin", c, c, 84, "brown")
    out += layer(QUAD[:3], c, c, 42, "dark", "leaf_tuft", 21) + layer(RING[:5], c, c, 54, "dark", "leaf_tuft", 21)
    out += layer(QUAD, c, c, 78, "dark", "leaf_tuft", 21) + layer(QUAD, c, c, 100, "dark", "leaf_tuft", 21)
    out += layer([(0, 0)], c, c, 120, "dark", "leaf_block_small", 22) + put("leaf_tuft", c, c, 138, "dark")
    out += put("leaf_tuft", c, c, 152, "dark")
    return out


def dead_pine():
    """ground_dead_pine: a dead conifer: a straight grey trunk with pairs of short bare boughs
    stepping up it, thinner and shorter toward its dry leader."""
    c = -2
    out = put("trunk_root", c, c, 0, "dead") + put("trunk_thick", c, c, 0, "dead") + put("trunk", c, c, M, "dead")
    out += [b for z in (56, 84, 112, 140) for b in put("trunk_thin", c, c, z, "dead")]
    for z, reach, thick in ((36, 7, 7), (58, 6, 6), (80, 5, 6), (104, 4, 5), (128, 3, 5)):
        out += limb(c + 3, c, z, reach, 1, 4, rise=3, thick=thick)           # toward the lit side
        out += limb(c, c + 3, z + 12, -1, reach, 4, rise=3, thick=thick)       # toward the viewer
        out += limb(c - 3, c - 2, z + 6, -reach, -2, 4, rise=3, thick=thick)  # toward the back
    return out + put("branch_long", 32, 38, 0, "dead", turn=True) + put("pebble_m", -34, 34, 0)


def gnarled_oak():
    """ground_gnarled: a stunted oak twisted by the wind: a thick trunk that kinks over, a
    long bough, and a lopsided, thin crown of dry leaf clumps raked toward −x."""
    out = put("trunk_root", 0, 0, 0, "brown") + put("trunk_thick", 0, 0, 0, "brown")
    out += put("trunk", -2, -2, M, "brown") + put("trunk", -6, -4, 2 * M, "brown")
    out += put("trunk_thin", -10, -6, 3 * M, "brown") + put("trunk_thin", -14, -8, 4 * M, "brown")
    out += limb(-6, -4, 70, -6, 1, 6, rise=4, thick=7, color=WOOD) + limb(-4, -4, 90, 2, -6, 5, rise=4, thick=6, color=WOOD)
    out += scatter([(-34, -3), (-20, 12), (-22, -16)], 94, "dry") + scatter([(-14, -30), (4, -28)], 100, "dry")
    out += scatter([(-12, -4), (-30, -8), (-18, 8)], 120, "dry")
    out += scatter([(-14, -8)], 142, "dry", "leaf_block_small") + scatter([(-16, -8)], 156, "dry")
    return out


def bare_birch():
    """ground_bare_birch: a birch that lost everything: a white trunk with black marks, and
    pale branches forking up and out, a few last yellow leaves clinging."""
    c = -2
    out = trunk(c, c, 3, "birch") + put("trunk_thin", c, c, 84, "birch") + put("trunk_thin", c - 1, c - 1, 112, "birch")
    out += limb(c, c, 100, 5, 2, 7, rise=7, thick=6, color=BIRCH) + limb(c, c, 108, -5, 3, 7, rise=7, thick=6, color=BIRCH)
    out += limb(c, c, 96, -2, -6, 7, rise=7, thick=6, color=BIRCH) + limb(c - 1, c - 1, 128, 3, -3, 6, rise=6, thick=5, color=BIRCH)
    out += limb(c - 1, c - 1, 128, -3, 3, 6, rise=6, thick=5, color=BIRCH) + limb(c, c, 70, 4, -4, 5, rise=5, thick=5, color=BIRCH)
    return out + put("fallen_leaf", 30, 30, 0, "ochre") + put("fallen_leaf", -30, 36, 0, "rust")


def split_tree():
    """ground_split: a tree a lightning bolt split down the middle and burned: a charred
    trunk parting into two black prongs of different height, one limb left, ash at its foot."""
    out = put("trunk_root", 0, 0, 0, "char") + put("trunk_thick", 0, 0, 0, "char") + put("trunk", -1, -1, M, "char")
    out += put("trunk", -2, -2, 2 * M, "char") + put("trunk_thin", -3, -2, 3 * M, "char")
    out += [b for z in (84, 112, 140) for b in put("trunk_thin", -10, -8, z, "char")]        # the tall prong
    out += [b for z in (84, 112) for b in put("trunk_thin", 6, 4, z, "char")]                # the short one
    out += bent(((6, 4, 138), (7, 5, 146), (6.5, 4, 152)), (7, 5, 2), CHAR) + limb(6, 4, 104, 6, 3, 5, rise=4, thick=6, color=CHAR)
    out += limb(-10, -8, 124, -6, 1, 5, rise=4, thick=5, color=CHAR)
    return out + put("ash", 26, 20, 0) + put("branch", -34, 30, 0, "char", turn=True) + put("pebble_s", 40, -26, 0)


def juniper():
    """ground_juniper: a wind-bent juniper: a short gnarled trunk, two arms and tufts of dry
    olive scrub carried low and to one side, taller than a bush but with a thin crown."""
    out = put("trunk_root", 0, 0, 0, "brown") + put("trunk_thick", 0, 0, 0, "brown") + put("trunk", -2, -2, M, "brown")
    out += put("trunk_thin", -4, -4, 2 * M, "brown") + put("trunk_thin", -6, -5, 3 * M, "brown")
    out += limb(-4, -4, 56, 6, -2, 5, rise=4, thick=6, color=WOOD) + limb(-4, -4, 70, -5, 3, 6, rise=5, thick=6, color=WOOD)
    out += scatter([(-6, -4), (-26, -6), (-6, -22), (16, -22)], 60, "dry", "leaf_block_small")
    out += scatter([(-8, -6), (-24, 2), (-20, -20)], 82, "dry") + scatter([(-10, -8)], 106, "dry", "leaf_block_small")
    out += scatter([(-12, -8)], 130, "dry") + scatter([(-12, -8)], 148, "dry")
    return out + put("grass_tuft", 34, 30, 0, "dry") + put("rock_s", 38, -34, 0)


def ground_grove(kind, axis):
    """ground_grove_<kind>: two or three trees of the bare ground with their litter, two tiles
    long along `axis` (the groves of the grass, in dirt). Written once along (u, v) and laid out
    for either orientation, never mirrored."""
    def at(u, v):
        return (64 + u, v) if axis == "x" else (v, 64 + u)

    def lay(name, u, v, z, variant="", long=False):
        return put(name, *at(u, v), z, variant, turn=long and axis == "y")

    def tree(build, u, v):
        x, y = at(u, v)
        return moved(build(), x, y, 0)

    if kind == "scrub":      # a gaunt pine and a juniper over a dead log, thistles and dry grass
        out = tree(gaunt_pine, -52, -16) + tree(juniper, 52, 4)
        out += lay("log", -6, 46, 0, long=True) + lay("grass_tuft", 90, 40, 0, "dry")
        out += lay("thistle_short", -90, 40, 0) + lay("rock_s", 80, -42, 0, long=True)
        return out + lay("pebble_m", 14, -40, 0)
    if kind == "dead":       # dead conifer, bare birch and a gnarled oak over bones and a stump
        out = tree(dead_pine, -56, -14) + tree(bare_birch, 18, 6) + tree(gnarled_oak, 86, -8)
        out += lay("stump", -88, 46, 0) + lay("bone", 10, 46, 0) + lay("skull", 34, 40, 0)
        return out + lay("grass_tuft", 60, 44, 0, "dry") + lay("rock_s", -20, -44, 0)
    # "burnt": a split tree and a dead pine over ash, fallen charred limbs and rubble
    out = tree(split_tree, -48, -10) + tree(dead_pine, 56, 6) + tree(dry_fir, 4, -8)
    out += lay("ash", -10, 44, 0) + lay("branch_long", 26, 46, 0, "char", long=True)
    return out + lay("pebble_l", 88, -40, 0) + lay("pebble_s", -88, 40, 0) + lay("rock_s", 100, 40, 0)


# ------------------------------------------------------- more bushes, rocks and grass

TUFT = 21       # cell of a row of leaf_tuft


def bush_small():
    """bush_2: a small mound of three round green domes around a sprout."""
    return (put("leaf_dome", -14, -10, 0, "green") + put("leaf_dome", 16, -4, 0, "green")
            + put("leaf_dome", 0, 18, 0, "green") + put("leaf_tuft", 0, 2, 14, "green")
            + put("sprout", 34, 34, 0))


def bush_small_2():
    """bush_3: a low dark-green clump of four domes with a pebble and a stone beside it."""
    return (put("leaf_dome", -16, -12, 0, "dark") + put("leaf_dome", 14, -14, 0, "dark")
            + put("leaf_dome", 16, 14, 0, "dark") + put("leaf_dome", -14, 16, 0, "dark")
            + put("leaf_tuft", 0, 0, 14, "dark") + put("pebble_l", -42, 40, 0) + put("rock_s", 44, -36, 0))


def bush_small_3():
    """bush_4: a small flowering bush: green domes studded with white and yellow flowers."""
    return (put("leaf_dome", -12, -8, 0, "green") + put("leaf_dome", 16, 6, 0, "green")
            + put("leaf_tuft", -2, 4, 14, "green")
            + put("flower_big", -12, 38, 0, "white") + put("flower_big", 40, -22, 0, "yellow")
            + put("wildflower", -40, 12, 0, "white"))


def bush_medium_3():
    """bush_7: a wide medium dark bush, two layers of blocks with red berries on its front."""
    c = -4
    return (layer(FULL, c, c, 0, "dark") + layer(RING, c, c, 28, "dark")
            + fruits([(c + 41, c - 6, 12), (c - 12, c + 41, 10), (c + 41, c + 24, 36), (c + 12, c + 41, 38)]))


def rock_small_4():
    """rock_small_4: a little cairn: a flat grey stone, a dark one on top and two pebbles."""
    return (put("stone_half", 0, 0, 0, "grey") + put("stone_small", 2, 2, 12, "dark")
            + put("pebble_l", 30, -26, 0) + put("pebble_s", -30, 26, 0))


def rock_small_5():
    """rock_small_5: a flat slab lying in the grass with two pebbles and a bit of moss."""
    return (put("stone_lying", 0, -2, 0, "grey") + put("pebble_m", 34, 28, 0)
            + put("pebble_s", -30, 26, 0) + put("moss_patch", -10, 12, 10))


def rock_medium_3():
    """rock_medium_3: a rounded grey boulder with a small stone against its side."""
    return (put("beach_rock", -4, -4, 0, "grey") + put("stone_small", 32, 28, 0, "dark")
            + put("pebble_m", -34, 30, 0))


def rock_medium_4():
    """rock_medium_4: two boulders, a small one resting on the back of a big one."""
    return put("rock_l", -4, -4, 0) + put("rock_s", -6, -6, 20) + put("pebble_l", 28, 20, 0)


def rock_sand():
    """rock_sand: a small sand-coloured stone pile with pale pebbles, for beaches."""
    return (put("stone_half", 0, -2, 0, "sand") + put("stone_small", 4, 0, 12, "sand")
            + put("stone_small", 30, 24, 0, "sand") + put("pebble_s", -28, 22, 0))


def rock_sand_2():
    """rock_sand_2: a sandstone slab leaning on a small block, with a pebble."""
    return (put("stone_lying", 0, -4, 0, "sand") + put("stone_half", -10, 8, 10, "sand")
            + put("pebble_m", 36, 24, 0))


def rock_sand_3():
    """rock_sand_3: a big pale boulder with a smaller one behind it."""
    return put("beach_rock", 10, 8, 0, "sand") + put("stone_small", -26, -28, 0, "sand")


def tall_grass_3():
    """tall_grass_3: one big fresh tuft with a sprout and a small dry one."""
    return (put("grass_tuft", -4, -4, 0, "light") + put("grass_tuft", 26, 22, 0, "dry")
            + put("sprout", -24, 22, 0))


def tall_grass_4():
    """tall_grass_4: four reeds in a bunch with a green tuft in front."""
    return ([b for x, y in ((-18, -16), (-4, -26), (10, -12), (-8, 2)) for b in put("reed", x, y, 0)]
            + put("grass_tuft", 18, 24, 0, "green"))


def tall_grass_5():
    """tall_grass_5: a meadow patch: two light tufts, a white and a red wildflower."""
    return (put("grass_tuft", -22, -8, 0, "light") + put("grass_tuft", 18, -18, 0, "green")
            + put("wildflower", 4, 24, 0, "white") + put("wildflower", -26, 26, 0, "red"))


def snowcap(cells, x, y, z, cell=M, name="leaf_dome", rise=17):
    """A dusting of snow on top of the leaf layer that starts at z: a tuft on each cell."""
    return layer(cells, x, y, z + rise, "snow", name, cell)


def snowdisc(x, y, z):
    """A flat plate of snow lying on a slim tier."""
    return put("leaf_slab", x, y, z + 15, "snow")


def snow_pine():
    """tundra_pine: tree_3's cone in dark needles, each tier carrying a cap of snow."""
    c = -5
    return (trunk(0, 0, 2) + layer(RING, c, c, 40, "dark") + snowcap(RING, c, c, 40)
            + layer(PLUS, c, c, 68, "dark") + snowcap(PLUS, c, c, 68)
            + layer(QUAD, c, c, 96, "dark") + snowcap(QUAD, c, c, 96, 22)
            + layer(QUAD, c, c, 124, "dark", "leaf_block_small", 22)
            + put("leaf_block_small", c, c, 144, "dark") + put("leaf_tuft", c, c, 158, "snow"))


def snow_spruce():
    """tundra_spruce: tree_16's slim spruce, a snow tuft resting on every tier."""
    c = -3
    out = trunk(c, c, 2, name="trunk_thin") + layer(QUAD[:3], c, c, 50, "dark", "leaf_block_small", 22)
    out += snowdisc(c, c, 50)
    for z in (70, 90, 110):
        out += layer(QUAD, c, c, z, "dark", "leaf_block_small", 22) + snowdisc(c, c, z)
    return out + put("leaf_block_small", c, c, 130, "dark") + put("leaf_block_small", c, c, 150, "dark") \
        + put("leaf_tuft", c, c, 158, "snow")


def snow_fir():
    """tundra_fir: tree_21's broad fir, heavy with snow on its skirt."""
    c = -5
    return (trunk(0, 0, 2) + layer(RING, c, c, 38, "dark") + snowcap(RING, c, c, 38)
            + layer(FULL, c, c, 66, "dark") + snowcap(FULL, c, c, 66)
            + layer(PLUS, c, c, 94, "dark") + snowcap(PLUS, c, c, 94)
            + layer(QUAD, c, c, 122, "dark", "leaf_block_small", 22)
            + put("leaf_block_small", c, c, 142, "dark") + put("leaf_tuft", c, c, 158, "snow"))


def snow_bush():
    """tundra_bush: a low mound of dark leaf under a blanket of snow, two red berries showing."""
    c = -4
    return (layer(RING, c, c, 0, "dark") + layer(PLUS, c, c, 28, "dark") + snowcap(PLUS, c, c, 28)
            + fruits([(c + 41, c + 4, 10), (c - 24, c + 41, 8)]))


def snow_bush_2():
    """tundra_bush_2: three dark domes of leaf, snow on each."""
    return (put("leaf_dome", -14, -10, 0, "dark") + put("leaf_dome", 16, -4, 0, "dark")
            + put("leaf_dome", 0, 18, 0, "dark") + put("leaf_tuft", -14, -10, 14, "snow")
            + put("leaf_tuft", 16, -4, 14, "snow") + put("leaf_tuft", 0, 18, 14, "snow")
            + put("pebble_m", 36, 34, 0))


def snow_rock():
    """tundra_rock: a big boulder under a thick cap of snow."""
    return put("rock_l_snow", 0, -2, 0)


def snow_rock_2():
    """tundra_rock_2: a snowy boulder with a small stone and a pebble beside it."""
    return (put("rock_l_snow", -10, 4, 0) + put("rock_s_snow", 20, -14, 0) + put("pebble_m", 4, -20, 0))


def snow_rock_small():
    """tundra_rock_small: one loose stone with a cap of snow."""
    return put("rock_s_snow", 3, -4, 0)


def snow_drift():
    """tundra_drift: a low drift of snow with a tuft of dry grass and a stone sticking out."""
    return put("snow_drift", 0, 0, 0) + put("grass_tuft", 24, -14, 0, "dry") + put("rock_s", -30, 26, 0)



# ------------------------------------------------- small decor of 2 x 2 tiles, nothing to collide with
def scatter(spots):
    """Pieces dropped at `spots`, each (piece, x, y, variant), over the 2 x 2 footprint (-64..192 on each axis)."""
    return [b for name, x, y, v in spots for b in put(name, x, y, 0, v)]


def pebble_field():
    """pebble_field: a loose spread of pebbles and two small stones over a 2 x 2 patch, a dab of moss between."""
    return scatter([("rock_s", 20, 10, ""), ("rock_s", 120, 118, ""), ("pebble_l", 70, 30, ""), ("pebble_m", 150, 40, ""),
                    ("pebble_s", 40, 90, ""), ("pebble_l", 96, 74, ""), ("pebble_m", -20, 60, ""), ("pebble_s", 130, 160, ""),
                    ("pebble_s", 10, 150, ""), ("pebble_m", 60, 140, ""), ("pebble_s", 168, 100, ""), ("moss_patch", 40, 44, ""),
                    ("moss_patch", 140, 90, "")])


def stone_garden():
    """stone_garden: three flat-topped stones among moss and pebbles, a small rockery over 2 x 2 tiles."""
    return scatter([("rock_s", 30, 30, ""), ("rock_s", 100, 70, ""), ("rock_l", 140, 150, ""), ("moss_patch", 60, 60, ""),
                    ("moss_patch", 120, 110, ""), ("pebble_l", 10, 110, ""), ("pebble_m", 70, 130, ""), ("pebble_s", 160, 40, ""),
                    ("pebble_s", 90, 20, ""), ("grass_tuft", 0, 150, "green"), ("grass_tuft", 160, 0, "light")])


def grass_meadow():
    """grass_meadow: a wide stand of tall grass, ten tufts of three greens with two wildflowers and a sprout."""
    tones = ("green", "light", "green", "green", "light", "green", "light", "green", "green", "light")
    spots = ((-20, -20), (50, 0), (120, -24), (170, 30), (0, 50), (90, 50), (150, 90), (-30, 110), (50, 120), (120, 160))
    return (scatter([("grass_tuft", x, y, t) for (x, y), t in zip(spots, tones)])
            + scatter([("wildflower", 30, 80, "red"), ("wildflower", 130, 130, "white"), ("sprout", 80, 10, "")]))


def grass_dry():
    """grass_dry: a dry patch: straw and pale tufts of grass, a thistle-coloured sprout and two pebbles."""
    tones = ("dry", "dry", "green", "dry", "dry", "dry", "green", "dry")
    spots = ((-10, -10), (60, 20), (130, -10), (20, 70), (100, 90), (160, 60), (-20, 130), (80, 150))
    return (scatter([("grass_tuft", x, y, t) for (x, y), t in zip(spots, tones)])
            + scatter([("sprout", 150, 150, "dry"), ("sprout", 50, 110, "straw"), ("pebble_m", 120, 40, ""), ("pebble_s", 30, 30, "")]))


def flower_meadow():
    """flower_meadow: wildflowers and rosette blooms of every colour scattered over 2 x 2 tiles, among a few tufts."""
    colours = ("red", "yellow", "white", "pink")
    spots = ((0, 0), (60, 20), (120, -10), (170, 40), (30, 70), (90, 60), (150, 100), (-20, 120), (60, 140), (120, 150),
             (170, 160), (10, 40))
    out = []
    for k, (x, y) in enumerate(spots):
        out += (put("flower_big", x, y, 0, colours[k % 4]) if k % 3 == 0
                else put("wildflower", x, y, 0, "red" if k % 4 == 1 else "white"))
    return out + scatter([("grass_tuft", 90, 120, "light"), ("grass_tuft", 140, 20, "green"), ("grass_tuft", 0, 90, "green")])


def flower_pots():
    """flower_pots: four terracotta pots in a loose square, each with its own plant: a sunflower, two
    wildflowers and a sprout."""
    out = []
    for (x, y), plant in zip(((10, 10), (110, 0), (0, 110), (120, 120)), (("sunflower", ""), ("wildflower", "white"),
                                                                           ("wildflower", "red"), ("sprout", ""))):
        out += put("flower_pot", x, y, 0, "clay") + put(plant[0], x, y, 10, plant[1])
    return out


def flower_pots_sand():
    """flower_pots_sand: five pale clay pots in a row over two tiles, with sunflowers and wildflowers."""
    out = []
    for k, (x, y) in enumerate(((-10, 20), (35, 50), (80, 80), (125, 110), (170, 140))):
        out += put("flower_pot", x, y, 0, "sand")
        out += (put("sunflower", x, y, 10) if k % 2 == 0 else put("wildflower", x, y, 10, "red" if k == 1 else "white"))
    return out


def mushroom_ring():
    """mushroom_ring: a fairy ring of toadstools and small mushrooms round a moss heart over 2 x 2 tiles."""
    out = put("moss_patch", 64, 64, 0)
    for k in range(8):
        a = k * math.pi / 4
        x, y = 64 + 62 * math.cos(a), 64 + 62 * math.sin(a)
        out += put("toadstool", x, y, 0, "red" if k % 3 else "tan") if k % 2 == 0 else put("mushroom", x, y, 0, collect=False)
    return out


def leaf_litter():
    """leaf_litter: fallen leaves in ochre and rust over 2 x 2 tiles, with two small mushrooms and a pebble."""
    spots = ((0, 0), (50, 30), (110, 10), (160, 50), (20, 90), (80, 80), (140, 110), (0, 150), (60, 150), (120, 160), (170, 150), (90, 30))
    out = scatter([("fallen_leaf", x, y, ("ochre", "rust")[k % 2]) for k, (x, y) in enumerate(spots)])
    return out + scatter([("mushroom", 110, 60, ""), ("mushroom", 30, 120, ""), ("pebble_m", 140, 140, "")])


MODELS = {
    "tree": (fruit_tree, (1, 1, 2), "tree/block.png"),
    "tree_2": (leafy, (1, 1, 2), "tree/block_2.png"),
    "tree_3": (pine, (1, 1, 2), "tree/block_3.png"),
    "tree_4": (acacia, (1, 1, 2), "tree/block_4.png"),
    "tree_5": (poplar, (1, 1, 2), "tree/block_5.png"),
    "tree_6": (fork, (1, 1, 2), "tree/block_6.png"),
    "tree_7": (cypress, (1, 1, 2), "tree/block_7.png"),
    "tree_8": (birch, (1, 1, 2), "tree/block_8.png"),
    "bush": (bush, (1, 1, 1), "bush/block.png"),
    "bush_2": (bush_small, (1, 1, 1), "bush/block_2.png"),
    "bush_3": (bush_small_2, (1, 1, 1), "bush/block_3.png"),
    "bush_4": (bush_small_3, (1, 1, 1), "bush/block_4.png"),
    "bush_7": (bush_medium_3, (1, 1, 1), "bush/block_7.png"),
    "rock_small": (rock_small, (1, 1, 1), "rock/block.png"),
    "rock_small_2": (rock_small_2, (1, 1, 1), "rock/block_2.png"),
    "rock_small_3": (rock_small_3, (1, 1, 1), "rock/block_3.png"),
    "rock_medium": (rock_medium, (1, 1, 1), "rock/block_4.png"),
    "rock_medium_2": (rock_medium_2, (1, 1, 1), "rock/block_5.png"),
    "rock_small_4": (rock_small_4, (1, 1, 1), "rock/block_6.png"),
    "rock_small_5": (rock_small_5, (1, 1, 1), "rock/block_7.png"),
    "rock_medium_3": (rock_medium_3, (1, 1, 1), "rock/block_8.png"),
    "rock_medium_4": (rock_medium_4, (1, 1, 1), "rock/block_9.png"),
    "rock_sand": (rock_sand, (1, 1, 1), "rock/block_sand.png"),
    "rock_sand_2": (rock_sand_2, (1, 1, 1), "rock/block_sand_2.png"),
    "rock_sand_3": (rock_sand_3, (1, 1, 1), "rock/block_sand_3.png"),
    "grove_2x1": (lambda: grove("x"), (2, 1, 2), "tree/block_grove_2x1.png"),
    "grove_1x2": (lambda: grove("y"), (1, 2, 2), "tree/block_grove_1x2.png"),
    "tree_9": (willow, (1, 1, 2), "tree/block_9.png"),
    "tree_10": (cedar, (1, 1, 2), "tree/block_10.png"),
    "tree_11": (encina, (1, 1, 2), "tree/block_11.png"),
    "tree_12": (cherry, (1, 1, 2), "tree/block_12.png"),
    "tree_13": (golden_poplar, (1, 1, 2), "tree/block_13.png"),
    "grove_autumn_2x1": (lambda: grove_autumn("x"), (2, 1, 2), "tree/block_grove_autumn_2x1.png"),
    "grove_autumn_1x2": (lambda: grove_autumn("y"), (1, 2, 2), "tree/block_grove_autumn_1x2.png"),
    "grove_pine_2x1": (lambda: grove_pine("x"), (2, 1, 2), "tree/block_grove_pine_2x1.png"),
    "grove_pine_1x2": (lambda: grove_pine("y"), (1, 2, 2), "tree/block_grove_pine_1x2.png"),
    "palm_tall": (palm_tall, (1, 1, 3), "beach/block_palm_tall.png"),
    "palm": (palm, (1, 1, 2), "beach/block_palm.png"),
    "palm_bent": (palm_bent, (1, 1, 2), "beach/block_palm_bent.png"),
    "coconuts": (coconut_pile, (1, 1, 1), "beach/block_coconuts.png"),
    "driftwood": (driftwood, (1, 1, 1), "beach/block_driftwood.png"),
    "beach_rocks": (beach_rocks, (1, 1, 1), "beach/block_beach_rocks.png"),
    "palm_grove_2x1": (lambda: palm_grove("x"), (2, 1, 3), "beach/block_palm_grove_2x1.png"),
    "palm_grove_1x2": (lambda: palm_grove("y"), (1, 2, 3), "beach/block_palm_grove_1x2.png"),
    "tree_14": (oak_wide, (1, 1, 2), "tree/block_14.png"),
    "tree_15": (sapling, (1, 1, 2), "tree/block_15.png"),
    "tree_16": (spruce_slim, (1, 1, 2), "tree/block_16.png"),
    "tree_17": (windswept, (1, 1, 2), "tree/block_17.png"),
    "tree_18": (birch_green, (1, 1, 2), "tree/block_18.png"),
    "tree_19": (sparse_oak, (1, 1, 2), "tree/block_19.png"),
    "tree_20": (maple, (1, 1, 2), "tree/block_20.png"),
    "tree_21": (fir_broad, (1, 1, 2), "tree/block_21.png"),
    "tree_22": (acacia_low, (1, 1, 2), "tree/block_22.png"),
    "tree_24": (column_tree, (1, 1, 2), "tree/block_24.png"),
    "tree_25": (beam_oak, (1, 1, 2), "tree/block_25.png"),
    "tree_26": (weeping, (1, 1, 2), "tree/block_26.png"),
    "tree_27": (elder_oak, (1, 1, 2), "tree/block_27.png"),
    "palm_fan": (palm_fan, (1, 1, 2), "beach/block_palm_fan.png"),
    "palm_sprout": (palm_sprout, (1, 1, 2), "beach/block_palm_sprout.png"),
    "palm_cluster": (palm_cluster, (1, 1, 2), "beach/block_palm_cluster.png"),
    "grove_birch_2x1": (lambda: grove_birch("x"), (2, 1, 2), "tree/block_grove_birch_2x1.png"),
    "grove_birch_1x2": (lambda: grove_birch("y"), (1, 2, 2), "tree/block_grove_birch_1x2.png"),
    "palm_young": (palm_young, (1, 1, 2), "beach/block_palm_young.png"),
    "palm_lean": (palm_lean, (1, 1, 2), "beach/block_palm_lean.png"),
    "palm_slim": (palm_slim, (1, 1, 3), "beach/block_palm_slim.png"),
    "palm_grove_2_2x1": (lambda: palm_grove_2("x"), (2, 1, 3), "beach/block_palm_grove_2_2x1.png"),
    "palm_grove_2_1x2": (lambda: palm_grove_2("y"), (1, 2, 3), "beach/block_palm_grove_2_1x2.png"),
    "mushrooms": (mushrooms, (1, 1, 1), "field/block_mushrooms.png"),
    "pebble_field": (pebble_field, (2, 2, 1), "rock/block_pebble_field.png"),
    "stone_garden": (stone_garden, (2, 2, 1), "rock/block_stone_garden.png"),
    "grass_meadow": (grass_meadow, (2, 2, 1), "field/block_grass_meadow.png"),
    "grass_dry": (grass_dry, (2, 2, 1), "barren/block_grass_dry.png"),
    "flower_meadow": (flower_meadow, (2, 2, 1), "field/block_flower_meadow.png"),
    "flower_pots": (flower_pots, (2, 2, 1), "field/block_flower_pots.png"),
    "flower_pots_sand": (flower_pots_sand, (2, 2, 1), "field/block_flower_pots_sand.png"),
    "mushroom_ring": (mushroom_ring, (2, 2, 1), "field/block_mushroom_ring.png"),
    "leaf_litter": (leaf_litter, (2, 2, 1), "field/block_leaf_litter.png"),
    "flower_bed": (lambda: flower_bed(("red", "yellow", "white"), False), (1, 1, 1), "field/block_flower_bed.png"),
    "flower_bed_2": (lambda: flower_bed(("pink", "white", "yellow"), True), (1, 1, 1), "field/block_flower_bed_2.png"),
    "tall_grass": (tall_grass, (1, 1, 1), "field/block_tall_grass.png"),
    "tall_grass_2": (tall_grass_2, (1, 1, 1), "field/block_tall_grass_2.png"),
    "tall_grass_3": (tall_grass_3, (1, 1, 1), "field/block_tall_grass_3.png"),
    "tall_grass_4": (tall_grass_4, (1, 1, 1), "field/block_tall_grass_4.png"),
    "tall_grass_5": (tall_grass_5, (1, 1, 1), "field/block_tall_grass_5.png"),
    "fallen_log_2x1": (lambda: fallen_log("x"), (2, 1, 1), "field/block_fallen_log_2x1.png"),
    "fallen_log_1x2": (lambda: fallen_log("y"), (1, 2, 1), "field/block_fallen_log_1x2.png"),
    "peat_puddle": (peat_puddle, (1, 1, 1), "field/block_peat_puddle.png"),
    "bone_pile": (bone_pile, (1, 1, 1), "barren/block_bone_pile.png"),
    "dry_thistle": (dry_thistle, (1, 1, 1), "barren/block_dry_thistle.png"),
    "dead_tree": (dead_tree, (1, 1, 2), "barren/block_dead_tree.png"),
    "snag": (snag, (1, 1, 1), "barren/block_snag.png"),
    "dead_bush": (dead_bush, (1, 1, 1), "barren/block_dead_bush.png"),
    "dry_grass": (dry_grass, (1, 1, 1), "barren/block_dry_grass.png"),
    "dry_grass_2": (dry_grass_2, (1, 1, 1), "barren/block_dry_grass_2.png"),
    "ground_pine": (gaunt_pine, (1, 1, 2), "barren/block_ground_pine.png"),
    "ground_fir": (dry_fir, (1, 1, 2), "barren/block_ground_fir.png"),
    "ground_dead_pine": (dead_pine, (1, 1, 2), "barren/block_ground_dead_pine.png"),
    "ground_gnarled": (gnarled_oak, (1, 1, 2), "barren/block_ground_gnarled.png"),
    "ground_bare_birch": (bare_birch, (1, 1, 2), "barren/block_ground_bare_birch.png"),
    "ground_split": (split_tree, (1, 1, 2), "barren/block_ground_split.png"),
    "ground_juniper": (juniper, (1, 1, 2), "barren/block_ground_juniper.png"),
    "ground_grove_scrub_2x1": (lambda: ground_grove("scrub", "x"), (2, 1, 2), "barren/block_ground_grove_scrub_2x1.png"),
    "ground_grove_scrub_1x2": (lambda: ground_grove("scrub", "y"), (1, 2, 2), "barren/block_ground_grove_scrub_1x2.png"),
    "ground_grove_dead_2x1": (lambda: ground_grove("dead", "x"), (2, 1, 2), "barren/block_ground_grove_dead_2x1.png"),
    "ground_grove_dead_1x2": (lambda: ground_grove("dead", "y"), (1, 2, 2), "barren/block_ground_grove_dead_1x2.png"),
    "ground_grove_burnt_2x1": (lambda: ground_grove("burnt", "x"), (2, 1, 2), "barren/block_ground_grove_burnt_2x1.png"),
    "tundra_pine": (snow_pine, (1, 1, 2), "tundra/block_pine.png"),
    "tundra_spruce": (snow_spruce, (1, 1, 2), "tundra/block_spruce.png"),
    "tundra_fir": (snow_fir, (1, 1, 2), "tundra/block_fir.png"),
    "tundra_bush": (snow_bush, (1, 1, 1), "tundra/block_bush.png"),
    "tundra_bush_2": (snow_bush_2, (1, 1, 1), "tundra/block_bush_2.png"),
    "tundra_rock": (snow_rock, (1, 1, 1), "tundra/block_rock.png"),
    "tundra_rock_2": (snow_rock_2, (1, 1, 1), "tundra/block_rock_2.png"),
    "tundra_rock_small": (snow_rock_small, (1, 1, 1), "tundra/block_rock_small.png"),
    "tundra_drift": (snow_drift, (1, 1, 1), "tundra/block_drift.png"),
    "ground_grove_burnt_1x2": (lambda: ground_grove("burnt", "y"), (1, 2, 2), "barren/block_ground_grove_burnt_1x2.png"),
}


def shapes_json(boxes, tiles):
    """The shapes of a model as mesh_render.py reads them, in a temporary file."""
    keep = ("c", "h", "r", "color", "kind", "rot", "shear", "body", "crisp")
    handle, path = tempfile.mkstemp(suffix=".json")
    with os.fdopen(handle, "w") as out:
        json.dump(dict(tiles=list(tiles), boxes=[{k: b[k] for k in keep if b.get(k) is not None} for b in boxes]), out)
    return path


def render(sprite, boxes, tiles, samples=None, below=False):
    """Renders a model's shapes as clay meshes onto `sprite` (and its normal map beside it); with
    `below`, what the water shows of it (mesh_render.py --below)."""
    here = os.path.dirname(os.path.abspath(__file__))
    source = shapes_json(boxes, tiles)
    script = os.path.join(here, "mesh_render.py")
    paths = [source, sprite]
    if samples:
        paths += ["--samples", str(samples)]
    if below:
        paths += ["--below"]
    blender = shutil.which("blender")
    command = [blender, "-b", "-P", script, "--", *paths] if blender else [sys.executable, script, *paths]
    try:
        subprocess.run(command, check=True, stdout=subprocess.DEVNULL)
    finally:
        if source:
            os.remove(source)
    print("  rendered", os.path.relpath(sprite))


def write_parts(path, name, tiles, asset, boxes):
    """`parts.json` beside the model: the pieces the entity is assembled from and where each
    one stands, which is what lets the game blow the entity apart into those pieces when it is
    gathered. `asset` is the sprite it is rendered onto, without its extension: the key the
    game finds it by."""
    document = dict(model=name, asset=os.path.splitext(asset)[0], tiles=list(tiles),
                    voxels=dict(per_tile=128, per_block=85), parts=parts_of(boxes))
    with open(path, "w") as out:
        json.dump(document, out, separators=(",", ":"))
        out.write("\n")


def check_fits(name, boxes, tiles):
    """Every shape of a model inside the volume of its footprint (what lies under the ground is cut)."""
    (x0, y0, _), size = tile_volume(tiles)
    for b in boxes:
        ext = vox_lib._extent(b)
        for a, lo in ((0, x0), (1, y0), (2, None)):
            low, high = (b["c"][a] - ext[a]) / SCALE, (b["c"][a] + ext[a]) / SCALE
            assert (lo is None or low >= lo - 0.5) and high <= (lo or 0) + size[a] + 0.5, \
                f"{name}: a shape reaches {low:.1f}..{high:.1f} along {'xyz'[a]}, outside its footprint's volume"


def run(models, args):
    """Write (and with --render, render) the named models of `models`, or all of them. Each goes
    into the folder of the asset it is rendered onto (asset_tree.py): `parts.json`, `data.json` (its
    name and footprint) and, with --render, `sprite.png` and `normal.png`, rendered from the shapes
    as clay meshes (mesh_render.py)."""
    rendering = "--render" in args
    parts_only = "--parts" in args          # only the parts.json files
    names = [a for a in args if not a.startswith("--")] or list(models)
    for name in names:
        build, tiles, asset = models[name]
        os.makedirs(asset_tree.folder(asset), exist_ok=True)
        boxes = build()
        check_fits(name, boxes, tiles)
        if not parts_only:
            asset_tree.write_data(asset, tiles)
        write_parts(asset_tree.parts(asset), name, tiles, asset, boxes)
        if rendering and not parts_only:
            render(asset_tree.sprite(asset), boxes, tiles)
        print(f"{name:28} {len(boxes):4} shapes")


if __name__ == "__main__":
    run(MODELS, sys.argv[1:])
