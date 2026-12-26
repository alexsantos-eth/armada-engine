#!/usr/bin/env python3
# terrain_clay.py — the ground blocks by the voxel route, with the clay finish, made to join their
# neighbours without a seam: grass, bare ground, sand and the sixteen path blocks.
#
#   python3 terrain_clay.py [only …]      e.g. grass, sand/block_2, path, path/block_5
#
#   → lib/assets/grass/block.png, block_2..4.png    (sprite.png, normal.png, data.json in each folder)
#     lib/assets/ground/block.png, block_2..3.png
#     lib/assets/ground/block_dark.png, _stones, _damp   (the ground's own looks)
#     lib/assets/sand/block.png, block_2..3.png
#     lib/assets/path/block_0..15.png               (one per connection mask)
#
# A ground block is terrain, so like the stairs it **fills its whole cell**: the mass is square
# prisms from edge to edge of the 128-voxel tile. What makes it clay is what lies on and over
# that mass: round tufts and turf dripping over the soil on the grass, clods and pebbles on bare
# ground, low ripples and a few shells on the sand, a trodden bed of earth down a path.
#
# The blocks tile like a repeating pattern: whatever crosses an edge of the cell comes back in
# through the opposite edge, so the right side of one block runs on into the left side of the
# next, and the front into the back. Those edge features come from one seed per material, shared
# by all its looks, so any two looks of a material join; what changes from one look to the next
# is only the inside of the cell, and the terrain alternates the looks to break the grid.
#
# A path is a grass block with a bed of earth sunk into its lawn, from the middle to the middle
# of every edge its mask joins, the same width at every edge: two path blocks that join meet in
# one continuous bed, and a grass tuft that crosses an edge where a bed runs is left out on both
# sides of it.
#
# For the clay finish not to round the surface off where the cell stops, every block is two clay
# renders, both shaped over a margin of the neighbouring cells (the same wrapped pattern) and cut
# back to the cell afterwards with a boolean crop box (mesh_lib.boolean):
#
#   - the top: the margin goes round all four sides, so the surface is one continuous field cut
#     clean at every edge. Its sides are bare cuts, so only the top of this render is used;
#   - the sides: the margin only goes behind (−x and −y), so the two faces the camera sees are
#     real faces with their drips, and their far ends are clean cuts.
#
# The top render is laid over the side render inside the top face (the diamond at the surface's
# lowest height, and everything above it); outside it the side render shows, and under both the
# hard-cube render of the bare cell, as with the stairs, so the silhouette is the full cell.
# Nothing rises over z = 85: the blocks keep the template of every terrain sprite (512 × 427).
import math
import os
import random
import sys
import tempfile

from PIL import Image, ImageDraw, ImageFilter

import asset_tree
import mesh_lib
from vox_prefabs import (BOG, EARTH, EARTH_DARK, GRASS_DEEP, GRASS_TOP, GRAVEL, REED, ROCK,
                         ROCK_DARK, SAND_BODY, SAND_TOP, SCALE, SOIL, SOIL_DARK, SOIL_DEEP, SOIL_WET,
                         ICE, SNOW, SNOW_SHADE, STONE_SAND, WATER, WHITE, box)

HERE = os.path.dirname(os.path.abspath(__file__))
ASSETS = os.path.join(HERE, "..", "..", "..", "lib", "assets")
SAMPLES = int(os.environ.get("VOX_SAMPLES", "32"))
SIZE = (512, 427)                 # a terrain sprite: the 1x1x1 template at half size

CELL = 128
HALF = 64                         # half a cell
MARGIN = 16                       # voxels of the neighbours carried around the cell
TOP = 85                          # one block: nothing goes over it
DRIP = 16                         # how far a drip reaches into the block: deep enough to round it
RELIEF = 0.8                      # how far a drip or a stone on a side face stands out of it

# The grass (and the path's lawn): soil, then turf from SOIL_TOP to TURF; tufts reach TOP.
SOIL_TOP, TURF = 64, 79
# Bare ground: soil all the way to GROUND, clods to TOP.
GROUND = 81
# Sand: body, then the paler crust from CRUST to SAND; ripples reach a little over it.
CRUST, SAND = 68, 81
# Path: the bed of earth sits BED high, a voxel under the lawn (the stairs' walked strip meets it).
BED = 78
STRIP = 66                        # width of a path's bed where it leaves the cell
BLOB = 36                         # radius of the bed in the middle of the cell
FRAY, FADE = 9, 22                # most the bed's edge wanders, and how far from the cell's edge
#                                   that wandering has faded out, so a bed leaves at its width
# Engine bit → direction on the model's top plane (engine +x is model −y, +y is −x).
DIRECTIONS = {1: (0, -1), 2: (-1, 0), 4: (0, 1), 8: (1, 0)}


# ------------------------------------------------------------------ pieces

def lump(x, y, top, size, color, depth=14, stretch=(1, 1)):
    """A round lump whose top reaches `top`; most of it is buried in what it sits on."""
    sx, sy = size * stretch[0], size * stretch[1]
    return dict(box(x, y, top - depth, sx, sy, depth, color, min(sx, sy) * 0.45), surface=True)


def on_face(face, along, depth, z0, width, height, color, r):
    """A box pressed into a side face, standing RELIEF proud of the cell's plane so the melted
    clay keeps it as a soft bump of its colour. The +x face runs along y, the +y face along x."""
    depth += RELIEF
    inside = HALF - depth / 2 + RELIEF
    x, y = (inside, along) if face == "+x" else (along, inside)
    sx, sy = (depth, width) if face == "+x" else (width, depth)
    return dict(box(x, y, z0, sx, sy, height, color, r), face=True)


def drip(face, along, width, length, root, color):
    """A rounded tongue of the top layer hanging down a side face from `root`."""
    return on_face(face, along, DRIP, root - length, width, length + 8, color, width * 0.45)


def clump(rnd, cx, cy):
    """Two or three round tufts; the first is darker and the tallest."""
    out = []
    for rank in range(rnd.choice((2, 3))):
        size = rnd.choice((11, 13, 16))
        out.append(lump(cx + rnd.uniform(-7, 7), cy + rnd.uniform(-7, 7), TOP - rank * 2, size,
                        GRASS_DEEP if rank == 0 else GRASS_TOP))
    return out


def scatter(rnd, count, keep, gap):
    """`count` spots inside the cell, at least `keep` from its edges and `gap` from each other."""
    spots, tries = [], 0
    while len(spots) < count and tries < 500:
        tries += 1
        spot = (rnd.uniform(-HALF + keep, HALF - keep), rnd.uniform(-HALF + keep, HALF - keep))
        if all((spot[0] - a) ** 2 + (spot[1] - b) ** 2 > gap ** 2 for a, b in spots):
            spots.append(spot)
    return spots


def face_drips(rnd, root, color, lengths):
    """Drips down the two faces the camera sees, clear of the corners (those are edge features)."""
    out = []
    for face in ("+x", "+y"):
        at = -HALF + 14
        while at < HALF - 26:
            width = rnd.uniform(12, 20)
            at += width / 2
            if at + width / 2 < HALF - 14:
                out.append(drip(face, at, width, rnd.choice(lengths), root, color))
            at += width / 2 + rnd.uniform(0, 8)
    return out


def face_stones(rnd, count, low, high, colors):
    return [on_face(face, rnd.uniform(-HALF + 14, HALF - 14), 10, rnd.uniform(low, high), 10, 12,
                    rnd.choice(colors), 4.5)
            for face in ("+x", "+y") for _ in range(count)]


# ------------------------------------------------------------------ materials
#
# Each material gives: its bare mass (with a margin), the features that cross its edges (one
# seed for all its looks) and the features inside one look. Sizes and heights in voxels.

def slab(margin, around, layers):
    side = CELL + margin * (2 if around else 1)
    at = 0 if around else -margin / 2
    return [box(at, at, z0, side, side, z1 - z0, color, 0) for z0, z1, color in layers]


class Grass:
    folder, looks, floor, surface = "grass", 4, TURF, TURF

    @staticmethod
    def mass(margin=0, around=False):
        return slab(margin, around, [(0, SOIL_TOP, SOIL), (SOIL_TOP, TURF, GRASS_TOP)])

    @staticmethod
    def edges():
        rnd = random.Random(7)
        out = []
        for along in (rnd.uniform(-50, -20), rnd.uniform(5, 45)):
            out += clump(rnd, HALF + rnd.uniform(-4, 4), along)        # across the x edge
        for along in (rnd.uniform(-45, -10), rnd.uniform(15, 50)):
            out += clump(rnd, along, HALF + rnd.uniform(-4, 4))        # across the y edge
        out += clump(rnd, HALF + rnd.uniform(-3, 3), HALF + rnd.uniform(-3, 3))  # on the corner
        for face in ("+x", "+y"):
            out.append(drip(face, HALF + rnd.uniform(-3, 3), rnd.uniform(14, 20),
                            rnd.choice((10, 16, 22)), SOIL_TOP, GRASS_TOP))
        return out

    @staticmethod
    def inside(seed):
        rnd = random.Random(seed)
        out = []
        for cx, cy in scatter(rnd, rnd.choice((5, 6, 7)), 22, 26):
            out += clump(rnd, cx, cy)
        out += face_drips(rnd, SOIL_TOP, GRASS_TOP, (6, 9, 12, 16, 20, 24))
        return out + face_stones(rnd, 3, 6, SOIL_TOP - 24, (ROCK,))


GRASS_SEEDS = (11, 23, 37, 52)    # the inside of each grass look (the paths borrow the first)


# The tundra's snow: the grass block's shape with a white blanket for the turf, soft drifts for
# its tufts and the snow sliding down the faces; frozen earth underneath.
SNOW_SOIL = SOIL_DARK


def drift(rnd, cx, cy):
    """Two or three round mounds of snow; the first is the tallest and bluest in its shade."""
    out = []
    for rank in range(rnd.choice((2, 3))):
        size = rnd.choice((13, 16, 20))
        out.append(lump(cx + rnd.uniform(-7, 7), cy + rnd.uniform(-7, 7), TOP - rank * 2, size,
                        SNOW_SHADE if rank == 0 else SNOW))
    return out


class Snow:
    folder, looks, floor, surface = "snow", 3, TURF, TURF

    @staticmethod
    def mass(margin=0, around=False):
        return slab(margin, around, [(0, SOIL_TOP, SNOW_SOIL), (SOIL_TOP, TURF, SNOW)])

    @staticmethod
    def edges():
        rnd = random.Random(14)
        out = []
        for along in (rnd.uniform(-50, -20), rnd.uniform(5, 45)):
            out += drift(rnd, HALF + rnd.uniform(-4, 4), along)
        for along in (rnd.uniform(-45, -10), rnd.uniform(15, 50)):
            out += drift(rnd, along, HALF + rnd.uniform(-4, 4))
        out += drift(rnd, HALF + rnd.uniform(-3, 3), HALF + rnd.uniform(-3, 3))
        for face in ("+x", "+y"):
            out.append(drip(face, HALF + rnd.uniform(-3, 3), rnd.uniform(14, 20),
                            rnd.choice((12, 18, 24)), SOIL_TOP, SNOW))
        return out

    @staticmethod
    def inside(seed):
        rnd = random.Random(seed)
        out = []
        for cx, cy in scatter(rnd, rnd.choice((5, 6, 7)), 22, 26):
            out += drift(rnd, cx, cy)
        for cx, cy in scatter(rnd, rnd.choice((2, 3)), 14, 20):
            out.append(lump(cx, cy, 83, rnd.choice((6, 8)), rnd.choice((ROCK, ROCK_DARK)), depth=8))
        out += face_drips(rnd, SOIL_TOP, SNOW, (8, 12, 16, 20, 26, 30))
        return out + face_stones(rnd, 3, 6, SOIL_TOP - 24, (ROCK, ROCK_DARK))


SNOW_SEEDS = (61, 62, 63)


# The frozen lake: a slab of clear blue ice over a paler body, a few low frost mounds and flat
# patches of the water showing through.
ICE_CRUST, ICE_TOP = 68, 81


class IceBlock:
    folder, looks, floor, surface = "ice", 3, ICE_TOP, ICE_TOP

    @staticmethod
    def mass(margin=0, around=False):
        return slab(margin, around, [(0, ICE_CRUST, SNOW_SHADE), (ICE_CRUST, ICE_TOP, ICE)])

    @staticmethod
    def frost(rnd, cx, cy):
        return [lump(cx, cy, 83, rnd.choice((8, 10, 12)), SNOW, depth=8,
                     stretch=(rnd.uniform(1, 1.6), rnd.uniform(1, 1.6)))]

    @staticmethod
    def edges():
        rnd = random.Random(15)
        out = []
        for along in (rnd.uniform(-46, -16), rnd.uniform(12, 46)):
            out += IceBlock.frost(rnd, HALF + rnd.uniform(-2, 2), along)
        for along in (rnd.uniform(-44, -14), rnd.uniform(14, 44)):
            out += IceBlock.frost(rnd, along, HALF + rnd.uniform(-2, 2))
        return out

    @staticmethod
    def inside(seed):
        rnd = random.Random(seed)
        out = []
        for cx, cy in scatter(rnd, rnd.choice((2, 3)), 22, 30):
            out += IceBlock.frost(rnd, cx, cy)
        for cx, cy in scatter(rnd, 1, 30, 30):
            size = rnd.choice((18, 22))
            out.append(lump(cx, cy, 82, size, WATER, depth=4,
                            stretch=(rnd.uniform(1, 1.5), rnd.uniform(1, 1.5))))
        out += face_drips(rnd, ICE_CRUST, ICE, (3, 4, 6))
        return out + face_stones(rnd, 2, 8, ICE_CRUST - 22, (SNOW,))


class Ground:
    folder, looks, floor, surface = "ground", 3, GROUND, GROUND

    @staticmethod
    def mass(margin=0, around=False):
        return slab(margin, around, [(0, GROUND, SOIL)])

    @staticmethod
    def clods(rnd, cx, cy):
        out = [lump(cx, cy, rnd.choice((84, 85)), rnd.choice((12, 15, 18)), SOIL_DARK,
                    stretch=(rnd.uniform(1, 1.4), rnd.uniform(1, 1.4)))]
        if rnd.random() < 0.6:
            out.append(lump(cx + rnd.uniform(-10, 10), cy + rnd.uniform(-10, 10), 83,
                            rnd.choice((7, 9)), SOIL))
        return out

    @staticmethod
    def edges():
        rnd = random.Random(8)
        out = []
        for along in (rnd.uniform(-48, -16), rnd.uniform(10, 46)):
            out += Ground.clods(rnd, HALF + rnd.uniform(-3, 3), along)
        for along in (rnd.uniform(-46, -12), rnd.uniform(14, 48)):
            out += Ground.clods(rnd, along, HALF + rnd.uniform(-3, 3))
        return out

    @staticmethod
    def inside(seed, clods=(4, 5)):
        rnd = random.Random(seed)
        out = []
        for cx, cy in scatter(rnd, rnd.choice(clods), 20, 28):
            out += Ground.clods(rnd, cx, cy)
        for cx, cy in scatter(rnd, rnd.choice((3, 4)), 12, 14):
            out.append(lump(cx, cy, rnd.choice((83, 84)), rnd.choice((6, 8, 9)), rnd.choice((ROCK, ROCK_DARK))))
        out += face_stones(rnd, 3, 8, GROUND - 18, (ROCK, ROCK_DARK))
        for face in ("+x", "+y"):       # darker clods pressed into the faces, rounded by their depth
            for _ in range(3):
                out.append(on_face(face, rnd.uniform(-HALF + 16, HALF - 16), 14, rnd.uniform(10, GROUND - 26),
                                   rnd.choice((14, 18, 22)), rnd.choice((12, 14)), SOIL_DARK, 6))
        return out


GROUND_SEEDS = (13, 29, 41)       # the inside of each plain ground look


# The ground's tops: whole ground blocks with the same edges as the plain looks, so they join
# any of them, and one thing of their own inside the cell that the terrain scatters in patches
# (src/terrain/terrain_view_appearance.rs, GROUND_TOPS). Everything of their own stays clear of
# the edges, so the neighbours never see it.

def wet_blob(rnd, cx, cy, radius):
    """The cells of a soft blob round (cx, cy), its rim wandering a little."""
    phase = rnd.uniform(0, 6.3)
    out = set()
    for i in range(int(cx - radius - 4), int(cx + radius + 5)):
        for j in range(int(cy - radius - 4), int(cy + radius + 5)):
            angle = math.atan2(j - cy, i - cx)
            reach = radius * (1 + 0.18 * math.sin(3 * angle + phase) + 0.1 * math.cos(5 * angle - phase))
            if math.hypot(i + .5 - cx, j + .5 - cy) < reach:
                out.add((i, j))
    return out


class Sink:
    """A patch of the top sunk into the block: inside the outline of `inside(x, y)` (voxels) the
    mass goes from `top` up, its walls in `wall`, and `layers` [(z0, z1, colour)] fill it back
    (a floor of another colour, standing water)."""

    def __init__(self, inside, top, layers, wall=SOIL):
        self.inside, self.top, self.layers, self.wall = inside, top, layers, wall

    def loops(self):
        return mesh_lib.outlines(self.inside, -HALF - MARGIN - 2, HALF + MARGIN + 2)

    def cutter(self, loops):
        mesh = mesh_lib.Mesh()
        for loop in loops:
            mesh_lib.prism(loop, self.top, TOP + 40, self.wall, mesh)
        return mesh

    def fill(self, loops):
        mesh = mesh_lib.Mesh()
        for z0, z1, colour in self.layers:
            for loop in loops:
                mesh_lib.prism(loop, z0, z1, colour, mesh)
        return mesh


def cells_of(cells):
    """`inside(x, y)` of a set of (i, j) cells."""
    return lambda x, y: (math.floor(x), math.floor(y)) in cells


def carve(cut, depth, bottom, fill=None):
    """A finish that sinks `cut` (a set of (i, j)) `depth` voxels into the ground: its floor
    turns `bottom`, and with `fill` the sunk floor is water up to two voxels under the ground's
    top."""
    floor = GROUND - depth
    layers = [(floor - 2, floor, bottom)] + ([(floor, GROUND - 2, fill)] if fill else [])
    return [Sink(cells_of(cut), floor, layers)]


def stain(patch, color, sink=1):
    """A finish that darkens `patch` (a set of (i, j)) on the bare top: the top `sink` voxels go,
    so the patch lies a little lower, and its floor turns `color`. Clods and stones standing on
    it keep their own colour."""
    return [Sink(cells_of(patch), GROUND - sink, [(GROUND - sink - 2, GROUND - sink, color)])]


def both(*finishes):
    return [sink for finish in finishes for sink in finish]


def patches(rnd, count, radius, keep=12):
    """The cells of `count` soft blobs inside the cell, kept `keep` clear of its edges."""
    cells = set()
    for cx, cy in scatter(rnd, count, keep + radius[1], radius[1]):
        cells |= wet_blob(rnd, cx, cy, rnd.uniform(*radius))
    lim = HALF - keep
    return {(i, j) for i, j in cells if -lim <= i < lim and -lim <= j < lim}


def ground_dark(seed):
    """block_dark: broad, soft patches of deeper earth across the top, as if the soil turned."""
    rnd = random.Random(seed)
    out = Ground.inside(seed, clods=(2, 3))
    return out, stain(patches(rnd, 3, (14, 20)), SOIL_DEEP)


def ground_stones(seed):
    """block_stones: flat stones half sunk in the earth and grit between them."""
    rnd = random.Random(seed)
    out = Ground.inside(seed, clods=(1, 2))
    for cx, cy in scatter(rnd, rnd.choice((5, 6)), 18, 22):
        sx, sy = rnd.choice((14, 18, 22, 26)), rnd.choice((12, 16, 20))
        color = rnd.choice((ROCK, ROCK, ROCK_DARK, STONE_SAND))
        out.append(dict(box(cx, cy, GROUND - 5, sx, sy, 8, color, min(sx, sy) * 0.3), surface=True))
    for cx, cy in scatter(rnd, 8, 14, 10):
        out.append(lump(cx, cy, GROUND + 1, rnd.choice((4, 5)), GRAVEL, depth=4))
    return out, None


def ground_damp(seed):
    """block_damp: a dark, damp hollow with a little water standing in it, and the earth round it
    darker where it soaked."""
    rnd = random.Random(seed)
    out = Ground.inside(seed, clods=(1, 2))
    cx, cy = rnd.uniform(-12, 8), rnd.uniform(-12, 8)
    out = [b for b in out if not (b.get("surface") and math.hypot(b["c"][0] / SCALE - cx, b["c"][1] / SCALE - cy) < 34)]
    soaked = wet_blob(rnd, cx, cy, 30) | wet_blob(rnd, cx + 10, cy - 8, 22)
    pool = wet_blob(rnd, cx, cy, 14)
    out.append(lump(cx + 19, cy - 15, 85, 9, REED, depth=10))      # a reed tussock at its rim
    lim = HALF - 10
    soaked = {(i, j) for i, j in soaked if -lim <= i < lim and -lim <= j < lim}
    return out, both(stain(soaked, SOIL_WET), carve(pool, 4, SOIL_WET, fill=BOG))


GROUND_TOPS = (("block_dark", ground_dark, 61),
               ("block_stones", ground_stones, 71), ("block_damp", ground_damp, 73))
# (block_dry, the dry tufts, stands taller than a terrain block may: grass_clay.py --ground lays
# it over the plain block like the grass's flowers.)


class Sand:
    folder, looks, floor, surface = "sand", 3, SAND, SAND

    @staticmethod
    def mass(margin=0, around=False):
        return slab(margin, around, [(0, CRUST, SAND_BODY), (CRUST, SAND, SAND_TOP)])

    @staticmethod
    def ripple(rnd, cx, cy):
        """A low dune ripple: a long soft ridge, running along y like the wind left it."""
        return [lump(cx + dx, cy + dy, 83, 11, SAND_TOP, depth=12, stretch=(1, rnd.uniform(1.8, 2.4)))
                for dx, dy in ((0, 0), (rnd.uniform(-3, 3), rnd.choice((-1, 1)) * rnd.uniform(14, 20)))]

    @staticmethod
    def edges():
        rnd = random.Random(9)
        out = []
        for along in (rnd.uniform(-46, -16), rnd.uniform(12, 46)):
            out += Sand.ripple(rnd, HALF + rnd.uniform(-2, 2), along)
        for along in (rnd.uniform(-44, -14), rnd.uniform(14, 44)):
            out += Sand.ripple(rnd, along, HALF + rnd.uniform(-2, 2))
        for face in ("+x", "+y"):
            out.append(drip(face, HALF + rnd.uniform(-3, 3), rnd.uniform(16, 22), rnd.choice((4, 6)),
                            CRUST, SAND_TOP))
        return out

    @staticmethod
    def inside(seed):
        rnd = random.Random(seed)
        out = []
        for cx, cy in scatter(rnd, rnd.choice((3, 4)), 24, 30):
            out += Sand.ripple(rnd, cx, cy)
        for cx, cy in scatter(rnd, rnd.choice((2, 3)), 14, 20):
            out.append(lump(cx, cy, 83, rnd.choice((6, 7)), rnd.choice((WHITE, ROCK, STONE_SAND)), depth=8))
        out += face_drips(rnd, CRUST, SAND_TOP, (3, 4, 5, 7, 9))
        return out + face_stones(rnd, 2, 8, CRUST - 22, (ROCK, STONE_SAND))


class Path:
    """A grass block with a bed of trodden earth: `mask` says which edges the bed reaches."""
    folder, looks, floor, surface = "path", 16, BED, TURF

    def __init__(self, mask):
        self.mask = mask

    mass = staticmethod(Grass.mass)

    @staticmethod
    def bare():
        """The hard-cube cell under the clay: only as high as the bed, or its lawn-high rim would
        show as a green line along every edge the bed crosses."""
        return slab(0, False, [(0, SOIL_TOP, SOIL), (SOIL_TOP, BED, GRASS_TOP)])

    def bed(self, x, y):
        """Whether the point (in voxels, model axes, margin included) lies in the bed."""
        edge = max(abs(x), abs(y))
        joined = [d for bit, d in DIRECTIONS.items() if self.mask & bit]
        for dx, dy in joined:                                  # runs on into a joined neighbour
            if (x * dx + y * dy) >= HALF and abs(x * dy - y * dx) < STRIP / 2:
                return True
        if edge >= HALF:
            return False
        fade = min(1.0, max(0.0, (HALF - edge) / FADE))
        fray = FRAY * fade * noise(x, y, self.mask)
        if math.hypot(x, y) < BLOB + fray:
            return True
        return any((x * dx + y * dy) >= 0 and abs(x * dy - y * dx) < STRIP / 2 + fray for dx, dy in joined)

    def clear_of_bed(self, boxes):
        """The lumps (tufts) whose footprint stays out of the bed."""
        out = []
        for b in boxes:
            x, y = b["c"][0] / SCALE, b["c"][1] / SCALE
            reach = max(b["h"][0], b["h"][1]) / SCALE + 2
            if b["c"][2] / SCALE > SOIL_TOP and any(
                    self.bed(x + dx * reach, y + dy * reach) for dx, dy in
                    ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (.7, .7), (-.7, .7), (.7, -.7), (-.7, -.7))):
                continue
            out.append(b)
        return out

    def stones(self, seed):
        """Patches of darker earth and a few stones, well inside the bed."""
        rnd = random.Random(seed)
        out = []
        deep = [(x, y) for x in range(-HALF + 10, HALF - 10, 4) for y in range(-HALF + 10, HALF - 10, 4)
                if all(self.bed(x + dx, y + dy) for dx in (-9, 0, 9) for dy in (-9, 0, 9))]
        rnd.shuffle(deep)
        picked = []
        for spot in deep:
            if len(picked) >= 2 + bin(self.mask).count("1"):
                break
            if all(abs(spot[0] - a) + abs(spot[1] - b) > 16 for a, b in picked):
                picked.append(spot)
        for n, (x, y) in enumerate(picked):
            if n % 3 == 0:
                patch = box(x, y, BED - 3, rnd.choice((14, 18)), rnd.choice((12, 16)), 3, EARTH_DARK, 5)
                out.append(dict(patch, patch=True))
            elif n % 3 == 1:
                size = rnd.choice((8, 10, 12))
                out.append(box(x, y, BED - 2, size * 1.15, size, size * 0.6, rnd.choice((ROCK, ROCK_DARK)), size * 0.4))
            else:
                out.append(box(x, y, BED - 1, 16, 12, 3, STONE_SAND, 4))
        return out

    def sink(self):
        """The bed sunk into the lawn: what lies over BED goes, and a floor of earth four voxels
        deep fills it back up to BED."""
        wall = self.mass()[-1]["color"]
        return [Sink(self.bed, BED, [(BED - 5, BED, EARTH)], wall)]


# A wide path cell always has a neighbour on two sides at right angles (it sits in a 2x2 square).
WIDE_MASKS = (3, 6, 7, 9, 11, 12, 13, 14, 15)


class WidePath(Path):
    """A path two blocks wide: the bed fills the cell right up to every edge it joins, so two of
    these side by side, or one after the other, leave no strip of lawn between them, and only the
    edges that join nothing keep a rim of grass."""
    folder = "widepath"
    RIM, ROUND = (HALF * 2 - STRIP) // 2, 16            # the grass rim of a closed edge, the corner's round

    def bed(self, x, y):
        joined = [d for bit, d in DIRECTIONS.items() if self.mask & bit]
        closed = [d for bit, d in DIRECTIONS.items() if not self.mask & bit]
        reach = HALF - self.RIM
        edge = max(abs(x), abs(y))
        if edge >= HALF:                                  # runs on into a joined neighbour
            if min(abs(x), abs(y)) >= HALF:
                return False
            if not any(x * dx + y * dy >= HALF for dx, dy in joined):
                return False
            return all(x * cx + y * cy <= reach for cx, cy in closed)
        fade = min(1.0, max(0.0, (HALF - edge) / FADE))
        limit = reach + 0.8 * FRAY * fade * noise(x, y, self.mask)
        dots = [x * cx + y * cy for cx, cy in closed]
        if any(dot > limit for dot in dots):
            return False
        for n, (ax, ay) in enumerate(closed):             # round the corner between two closed edges
            for bx, by in closed[n + 1:]:
                if ax * bx + ay * by == 0:
                    a, b = x * ax + y * ay, x * bx + y * by
                    if a > limit - self.ROUND and b > limit - self.ROUND:
                        if math.hypot(a - (limit - self.ROUND), b - (limit - self.ROUND)) > self.ROUND:
                            return False
        return True


# A wide cell next to a narrow road: the sides it shares with one are not widened but taper to the
# narrow bed's own width, so the two meet in the same strip. (wide mask, narrow mask) → block id W·16+N.
TAPER_PAIRS = [(w, n) for w in WIDE_MASKS for n in range(1, 16) if not n & w]


class WideTaper(WidePath):
    """A wide road cell whose sides in `narrow` join a one-column road: those sides keep their grass
    rim, and a strip of the narrow bed's width runs from the middle of the cell out through it."""
    folder = "widetaper"

    def __init__(self, wide, narrow):
        super().__init__(wide)
        self.narrow = narrow

    def bed(self, x, y):
        if super().bed(x, y):
            return True
        edge = max(abs(x), abs(y))
        for bit, (dx, dy) in DIRECTIONS.items():
            if not self.narrow & bit or x * dx + y * dy < 0:
                continue
            across = abs(x * dy - y * dx)
            if edge >= HALF:
                if x * dx + y * dy >= HALF and across < STRIP / 2:
                    return True
                continue
            fade = min(1.0, max(0.0, (HALF - edge) / FADE))
            if across < STRIP / 2 + FRAY * fade * noise(x, y, self.mask):
                return True
        return False


class SnowPath(Path):
    """The same bed of trodden earth sunk into snow: the path of the tundra."""
    folder = "snowpath"
    mass = staticmethod(Snow.mass)

    @staticmethod
    def bare():
        return slab(0, False, [(0, SOIL_TOP, SNOW_SOIL), (SOIL_TOP, BED, SNOW)])


class SnowWidePath(WidePath):
    """The two-column road laid in snow: the wide bed with the tundra's snow and soil."""
    folder = "snowwidepath"
    mass = staticmethod(Snow.mass)
    bare = staticmethod(SnowPath.bare)


# Grass that borders bare ground: a Wang set of corners. The four corners of the cell are ground
# or not, and the bed of earth is where the bilinear field of those corners passes EDGE_LEVEL.
# Two cells that share an edge share its two corners, so their beds meet on it, whatever the rest.
EDGE_BED = BED                    # the fringe lies as low as a path's bed: the lawn's rim hides no highlight
EDGE_LEVEL = 0.72                 # field value of the fringe's border: a shore is ~36 voxels deep
EDGE_WOBBLE = 0.1                 # how far the border wanders, in field units
# Corner bit → its direction on the model's top plane (engine corner (+x,−y) is model (+1,−1), …).
CORNERS = {1: (1, -1), 2: (-1, -1), 4: (-1, 1), 8: (1, 1)}


def edge_field(mask, x, y):
    """The corner field of `mask` at a point of the cell (voxels, clamped to the cell)."""
    u, v = max(-1.0, min(1.0, x / HALF)), max(-1.0, min(1.0, y / HALF))
    return sum((1 + sx * u) * (1 + sy * v) / 4 for bit, (sx, sy) in CORNERS.items() if mask & bit)


def edge_wobble(x, y):
    """Smooth noise that repeats every cell, so a border leaves one cell where it enters the next."""
    a, b = 2 * math.pi * x / CELL, 2 * math.pi * y / CELL
    return (math.sin(a + 1.3) * math.cos(b + 0.4) + 0.6 * math.sin(2 * a + b + 2.1)
            + 0.5 * math.cos(a - 2 * b + 0.7)) / 2.1


class GroundEdge(Path):
    """A grass block whose lawn gives way to earth toward the ground around it: `mask` says which
    of its four corners touch ground (1 +x−y, 2 +x+y, 4 −x+y, 8 −x−y in engine axes)."""
    folder, floor = "groundedge", EDGE_BED

    @staticmethod
    def bare():
        return slab(0, False, [(0, SOIL_TOP, SOIL), (SOIL_TOP, EDGE_BED, GRASS_TOP)])

    def in_bed(self, boxes):
        """The lumps (clods, ripples) whose whole footprint lies in the bed: the fringe's own detail."""
        out = []
        for b in boxes:
            x, y = b["c"][0] / SCALE, b["c"][1] / SCALE
            reach = max(b["h"][0], b["h"][1]) / SCALE + 2
            if all(self.bed(x + dx * reach, y + dy * reach) for dx, dy in
                   ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (.7, .7), (-.7, .7), (.7, -.7), (-.7, -.7))):
                out.append(b)
        return out

    def bed(self, x, y):
        return edge_field(self.mask, x, y) + EDGE_WOBBLE * edge_wobble(x, y) > EDGE_LEVEL

    def sink(self):
        wall = self.mass()[-1]["color"]
        return [Sink(self.bed, EDGE_BED, [(EDGE_BED - 5, EDGE_BED, SOIL)], wall)]


class GroundEdgeLayer(GroundEdge):
    """The fringe of earth alone, a flat patch over a road's lawn rim: `mask` says which corners touch ground.
    It reaches a little less far than the grass fringe, so it stays off the road's own bed."""
    folder, floor, surface, layer = "groundedgelayer", EDGE_BED, EDGE_BED - 6, True
    LEVEL = 0.76

    def bed(self, x, y):
        return edge_field(self.mask, x, y) + EDGE_WOBBLE * edge_wobble(x, y) > self.LEVEL

    def cover(self, tufts):
        """Clods of earth standing over the lawn's tufts that rise out of the patch, so no green sticks out."""
        out = []
        for b in tufts:
            x, y = b["c"][0] / SCALE, b["c"][1] / SCALE
            size = 2 * max(b["h"][0], b["h"][1]) / SCALE + 5
            if self.bed(x, y) and abs(x) < HALF + 8 and abs(y) < HALF + 8:
                out.append(lump(x, y, TOP, size, SOIL_DARK))
        return out


class SnowWideTaper(WideTaper):
    """The same taper laid in snow."""
    folder = "snowwidetaper"
    mass = staticmethod(Snow.mass)
    bare = staticmethod(SnowPath.bare)


class SandEdge(GroundEdge):
    """A grass block whose lawn gives way to sand toward the sand around it (same corner mask)."""
    folder = "sandedge"

    def sink(self):
        wall = self.mass()[-1]["color"]
        return [Sink(self.bed, EDGE_BED, [(EDGE_BED - 5, EDGE_BED, SAND_TOP)], wall)]


class GroundSandEdge(GroundEdge):
    """A ground block whose top gives way to sand toward the sand around it: the sand is a flat
    patch pressed a voxel into the ground, the same height as the sand blocks."""
    folder, floor, surface = "groundsandedge", GROUND, GROUND
    mass = staticmethod(Ground.mass)

    @staticmethod
    def bare():
        return slab(0, False, [(0, GROUND, SOIL)])

    def sink(self):
        return [Sink(self.bed, GROUND - 1, [(GROUND - 3, GROUND - 1, SAND_TOP)], SOIL)]


def noise(x, y, seed):
    """Smooth deterministic noise in about [−1, 1], over voxels."""
    x, y = x * 4, y * 4
    return (math.sin(x * 0.021 + seed * 1.7) * math.cos(y * 0.017 - seed * 0.9)
            + 0.6 * math.sin((x + y) * 0.043 + seed * 2.3)
            + 0.4 * math.cos((x - y) * 0.061 - seed * 1.1)) / 2.0


# ------------------------------------------------------------------ the model

def wrapped(boxes):
    """The boxes and their copies one cell over in every direction, so a feature that leaves the
    cell through one edge comes back in through the opposite one."""
    step = CELL * SCALE
    return [dict(b, c=(b["c"][0] + dx * step, b["c"][1] + dy * step, b["c"][2]))
            for b in boxes for dx in (-1, 0, 1) for dy in (-1, 0, 1)]


def render(sprite, kind, features, sinks, around):
    """One clay render of the block over its margin (behind it, or all round), cut back to the
    cell: the mass (its slabs and what is pressed into its faces) sunk where `sinks` say, filled
    back, melted into one clay skin and cut at the cell's edges; the features standing on it are
    kit shapes cut at the same edges. Without `around` the front stays whole, a little proud of
    the cell, so the faces the camera sees are real faces with their drips."""
    import bpy
    bpy.ops.wm.read_factory_settings(use_empty=True)
    mass = kind.mass(MARGIN, around) + [b for b in features if b.get("face")]
    # what is pressed into a face stops at the cell's corner, standing only its relief proud
    proud = [(0, HALF + RELIEF, 1), (1, HALF + RELIEF, 1)]
    shapes = mesh_lib.solid(mass, sharp=True, own=lambda b: proud if b.get("face") else [])
    block = mesh_lib.blender_object(shapes, name="block", wobble=False)
    for sink in sinks or ():
        loops = sink.loops()
        if loops:
            mesh_lib.boolean(block, sink.cutter(loops))
            mesh_lib.join(block, sink.fill(loops))
    mesh_lib.melt(block)

    def sunk(point):                     # the fill of a sink, which no box of the mass holds
        colour = None
        for sink in sinks or ():
            for z0, z1, c in sink.layers:
                if z0 <= point[2] <= z1 and sink.inside(point[0], point[1]):
                    colour = c
        return colour

    mesh_lib.paint(block, mass, sunk)
    patches = [b for b in features if b.get("patch")]      # flat stains painted on the bed
    mesh_lib.paint(block, patches)
    # Cut back to the cell. All round, only the top is kept (the sides are bare cuts, and the
    # sprite only takes this render's top face), so the cut keeps just a thin skin under it.
    front = HALF if around else HALF + RELIEF + 1
    floor = kind.surface - 6 if around else -10
    mesh_lib.boolean(block, mesh_lib.box_mesh((-HALF, -HALF, floor), (front, front, TOP + 40)), "INTERSECT")
    # the faces the cut opened take the colour of the mass behind them
    planes = ((0, -HALF), (0, front), (1, -HALF), (1, front))
    mesh_lib.paint(block, mass, sunk, only=lambda p: max(abs(p.normal[0]), abs(p.normal[1])) > 0.95 and any(
        abs((p.center[axis] if axis == 0 else -p.center[axis]) - at) < 0.05 for axis, at in planes))
    mesh_lib.add_wobble(block)
    objects = [block]
    planes = [(0, HALF, 1), (1, HALF, 1), (0, -HALF, -1), (1, -HALF, -1)]
    # a lump on the surface is mostly buried: only what stands over the mass is kept
    rest = mesh_lib.solid([b for b in features if not b.get("face") and not b.get("patch")], planes,
                          own=lambda b: [(2, kind.surface - 1, -1)] if b.get("surface") else [])
    if rest.faces:
        objects.append(mesh_lib.blender_object(rest, name="features", glow=mesh_lib.glows()))
    mesh_lib.shoot(objects, (1, 1, 1), sprite, SAMPLES)


def render_layer(sprite, kind, features):
    """One clay render of a patch of earth alone: its top over a margin, cut back to the cell,
    see-through everywhere else."""
    import bpy
    bpy.ops.wm.read_factory_settings(use_empty=True)
    patch = mesh_lib.Mesh()
    for loop in mesh_lib.outlines(kind.bed, -HALF - MARGIN - 2, HALF + MARGIN + 2):
        mesh_lib.prism(loop, EDGE_BED - 5, EDGE_BED, SOIL, patch)
    block = mesh_lib.blender_object(patch, name="block", wobble=False)
    mesh_lib.melt(block)
    mesh_lib.boolean(block, mesh_lib.box_mesh((-HALF - 2, -HALF - 2, EDGE_BED - 12), (HALF + 2, HALF + 2, TOP + 40)), "INTERSECT")
    mesh_lib.paint(block, (), lambda point: SOIL)             # the faces the cut opened take the earth's colour
    mesh_lib.add_wobble(block)
    objects = [block]
    planes = [(0, HALF, 1), (1, HALF, 1), (0, -HALF, -1), (1, -HALF, -1)]
    rest = mesh_lib.solid([b for b in features if not b.get("face") and not b.get("patch")], planes)
    if rest.faces:
        objects.append(mesh_lib.blender_object(rest, name="features", glow=mesh_lib.glows()))
    mesh_lib.shoot(objects, (1, 1, 1), sprite, SAMPLES)


def render_bare(sprite, boxes):
    """The hard render of the bare cell, sharp boxes in flat paint, that fills the silhouette."""
    import bpy
    bpy.ops.wm.read_factory_settings(use_empty=True)
    obj = mesh_lib.blender_object(mesh_lib.solid(boxes, sharp=True), hard=True)
    mesh_lib.shoot([obj], (1, 1, 1), sprite, SAMPLES)


def top_mask(floor):
    """The top face on the sprite: the diamond a little under the surface's lowest height (the
    side render rounds the edge itself, which would show a hairline between two blocks) and
    everything above it, at the sprite's size (512 × 427: a tile 512 × 256, a block 170.5 high)."""
    drop = (TOP - floor + 3) / TOP * 170.5       # 3 voxels lower: the edge row is the top's too
    w = SIZE[0]
    mask = Image.new("L", SIZE, 0)
    ImageDraw.Draw(mask).polygon([(0, 0), (w, 0), (w, 128 + drop), (w / 2, 256 + drop), (0, 128 + drop)], fill=255)
    return mask


def jobs():
    """(material, file name, model stem, features, finish) for every sprite."""
    for kind, seeds in ((Grass, GRASS_SEEDS), (Snow, SNOW_SEEDS), (IceBlock, (71, 72, 73)), (Ground, GROUND_SEEDS), (Sand, (17, 31, 43))):
        edges = wrapped(kind.edges())
        for n, seed in enumerate(seeds):
            name = "block.png" if n == 0 else f"block_{n + 1}.png"
            yield kind, name, f"terrain_{kind.folder}_{n + 1}", edges + kind.inside(seed), None
    ground_edges = wrapped(Ground.edges())
    for name, build, seed in GROUND_TOPS:
        features, finish = build(seed)
        yield Ground, name + ".png", f"terrain_ground_{name[6:]}", ground_edges + features, finish
    snow_edges = wrapped(Snow.edges())
    for mask in range(16):
        path = SnowPath(mask)
        features = path.clear_of_bed(snow_edges + Snow.inside(SNOW_SEEDS[0] + mask))
        yield path, f"block_{mask}.png", f"terrain_snow_path_{mask}", features + path.stones(200 + mask), path.sink()
    for mask in WIDE_MASKS:
        path = SnowWidePath(mask)
        features = path.clear_of_bed(snow_edges + Snow.inside(SNOW_SEEDS[0] + mask))
        yield path, f"block_{mask}.png", f"terrain_snow_path_wide_{mask}", features + path.stones(400 + mask), path.sink()
    for wide, narrow in TAPER_PAIRS:
        path = SnowWideTaper(wide, narrow)
        features = path.clear_of_bed(snow_edges + Snow.inside(SNOW_SEEDS[0] + wide * 16 + narrow))
        yield path, f"block_{wide * 16 + narrow}.png", f"terrain_snow_taper_{wide}_{narrow}", features + path.stones(600 + wide * 16 + narrow), path.sink()
    grass_edges = wrapped(Grass.edges())
    sand_edges = wrapped(Sand.edges())
    for wide, narrow in TAPER_PAIRS:
        path = WideTaper(wide, narrow)
        features = path.clear_of_bed(grass_edges + Grass.inside(GRASS_SEEDS[0] + wide * 16 + narrow))
        yield path, f"block_{wide * 16 + narrow}.png", f"terrain_taper_{wide}_{narrow}", features + path.stones(500 + wide * 16 + narrow), path.sink()
    for mask in WIDE_MASKS:
        path = WidePath(mask)
        features = path.clear_of_bed(grass_edges + Grass.inside(GRASS_SEEDS[0] + mask))
        yield path, f"block_{mask}.png", f"terrain_widepath_{mask}", features + path.stones(300 + mask), path.sink()
    for mask in range(1, 16):
        edge = GroundEdge(mask)
        features = edge.clear_of_bed(grass_edges + Grass.inside(GRASS_SEEDS[0] + mask))
        features += edge.in_bed(ground_edges + Ground.inside(GROUND_SEEDS[0] + mask))
        yield edge, f"block_{mask}.png", f"terrain_groundedge_{mask}", features, edge.sink()
    for mask in range(1, 16):
        edge = GroundEdgeLayer(mask)
        yield edge, f"block_{mask}.png", f"terrain_groundedgelayer_{mask}", edge.in_bed(ground_edges + Ground.inside(GROUND_SEEDS[0] + mask)) + edge.cover(grass_edges), None
    for mask in range(1, 16):
        edge = SandEdge(mask)
        features = edge.clear_of_bed(grass_edges + Grass.inside(GRASS_SEEDS[0] + mask))
        features += edge.in_bed(sand_edges + Sand.inside(17 + mask))
        yield edge, f"block_{mask}.png", f"terrain_sandedge_{mask}", features, edge.sink()
    for mask in range(1, 16):
        edge = GroundSandEdge(mask)
        features = edge.clear_of_bed(ground_edges + Ground.inside(GROUND_SEEDS[0] + mask))
        features += edge.in_bed(sand_edges + Sand.inside(17 + mask))
        yield edge, f"block_{mask}.png", f"terrain_groundsandedge_{mask}", features, edge.sink()
    for mask in range(16):
        path = Path(mask)
        features = path.clear_of_bed(grass_edges + Grass.inside(GRASS_SEEDS[0] + mask))
        yield path, f"block_{mask}.png", f"terrain_path_{mask}", features + path.stones(100 + mask), path.sink()


def main():
    only = sys.argv[1:]
    with tempfile.TemporaryDirectory() as tmp:
        for kind, name, stem, features, finish in jobs():
            label = f"{kind.folder}/{os.path.splitext(name)[0]}"
            if only and not any(label == o or kind.folder == o for o in only):
                continue
            layers, maps = [], []
            os.makedirs(asset_tree.folder(label), exist_ok=True)
            if getattr(kind, "layer", False):
                render_layer(os.path.join(tmp, "clay.png"), kind, features)
                mask = top_mask(kind.floor).filter(ImageFilter.MaxFilter(5))      # a hair past the cell's border
                for sprite, target in (("clay.png", asset_tree.sprite(label)), ("clay.normal.png", asset_tree.normal(label))):
                    out = Image.open(os.path.join(tmp, sprite)).convert("RGBA").resize(SIZE, Image.LANCZOS)
                    out.putalpha(Image.composite(out.getchannel("A"), Image.new("L", SIZE, 0), mask))
                    os.makedirs(os.path.dirname(target), exist_ok=True)
                    out.save(target)
                asset_tree.write_data(label)
                print("ok", label)
                continue
            for around in (False, True):
                render(os.path.join(tmp, "clay.png"), kind, features, finish, around)
                for sprite, stack in (("clay.png", layers), ("clay.normal.png", maps)):
                    stack.append(Image.open(os.path.join(tmp, sprite)).convert("RGBA").resize(SIZE, Image.LANCZOS))
            render_bare(os.path.join(tmp, "bare.png"), kind.bare() if hasattr(kind, "bare") else kind.mass())
            mask = top_mask(kind.floor)
            # The sprite and its normal map are laid up the same way: the bare cube under the
            # side render, and over both the top render inside the top face.
            asset = label                                # `grass/block_2`: its folder holds both
            for stack, base, target in ((layers, "bare.png", asset_tree.sprite(asset)),
                                        (maps, "bare.normal.png", asset_tree.normal(asset))):
                out = Image.open(os.path.join(tmp, base)).convert("RGBA").resize(SIZE, Image.LANCZOS)
                out.alpha_composite(stack[0])
                top = stack[1].copy()                    # the top render, only inside the top face,
                alpha = Image.composite(top.getchannel("A"), Image.new("L", SIZE, 0), mask)
                top.putalpha(alpha)                      # and over the side render, which fills
                out.alpha_composite(top)                 # wherever the top one is see-through
                os.makedirs(os.path.dirname(target), exist_ok=True)
                out.save(target)
            asset_tree.write_data(asset)
            print("ok", label)


if __name__ == "__main__":
    main()
