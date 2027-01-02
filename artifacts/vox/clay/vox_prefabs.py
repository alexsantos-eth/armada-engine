#!/usr/bin/env python3
# vox_prefabs.py — the prefab kits: small clay pieces (a leaf block, a trunk
# segment, a fruit…) to assemble the game's entities by hand, instead of one model per asset.
#
#   python3 vox_prefabs.py [out_dir]      → one .glb per piece and colour (default: lib/assets/prefabs)
#
# vox_models.py assembles the game's entities from these pieces. A piece is a list of shapes
# (rounded boxes, ellipsoids, cylinders, turned or slanted) that clay.py makes into clay
# meshes in Blender: no voxels in between. The .glb files are those meshes, for looking at the kit
# or building with it in Blender.
#
# Conventions (see lib/docs or the catalogue): 1 voxel = 4 skill units, so a tile is 128 voxels
# and a block is 85 high. Pieces snap to a 28-voxel module (three modules = one block of
# height) and leave 1 voxel of air per side, so two neighbours show a 2-voxel seam by
# themselves. Every file carries the same palette, flat material colours, no baked light.
# Sizes below are in voxels: (x, y, z0, size x, size y, size z, colour, corner radius).
import functools
import json
import math
import os
import sys



SCALE = 4
MODULE = 28

LEAF, LEAF_DARK, LEAF_AUTUMN = "#80c034", "#4c8f3a", "#f0a830"
ROSETTE = "#6fb81e"
WOOD, BIRCH, BIRCH_MARK, BARK, CUT, MOSS = "#8a5a30", "#f1ece1", "#4a4038", "#7a5a3a", "#d9b98a", "#6f8f4a"
RED, WHITE, YELLOW, PINK = "#d9463a", "#f4f1e6", "#f4bd43", "#f7a8c9"
CAP, STEM, DOT = "#b5473a", "#eee8d8", "#fff2dc"
OCHRE, RUST = "#d9a441", "#c9702e"
ROCK, ROCK_DARK = "#9a9a96", "#7c7c7a"
# kit 2 (stone) and kit 3 (construction)
STONE_SAND, STONE_CLAY, GRAVEL, DIRT = "#d8c9a3", "#c8694a", "#b8ae9c", "#a8794f"
RUNE_BLUE, RUNE_CYAN, RUNE_DARK = "#3f8fd9", "#49c8c0", "#8a3a2a"
PLANK, TIMBER, PLASTER, DOOR = "#a8713d", "#5e3d24", "#eadfc4", "#b98345"
THATCH, TURF, TILE, SHINGLE, SHINGLE_DARK = "#e3c56a", "#69a83c", "#d9703a", "#9a5b2e", "#8a3f2c"
GLOW, IRON, FIRE, BREW = "#ffd66b", "#4a4a52", "#f7802a", "#5fd03a"
STEP, STEP_DEEP, TREAD = "#a79e8d", "#8f8777", "#c6bfae"       # the stairs block (vox_stairs.py)
# the beach: palm bark and its rings, coconut husk, sun-bleached driftwood, stockfish, rope
PALM_BARK, PALM_RING, COCONUT = "#b08a5a", "#80603c", "#6b4528"
DRIFT, FISH, ROPE = "#cbbfa6", "#b9c6c8", "#cfae6e"
# the grass block (terrain_clay.py): the terrain's lime turf, a deeper green for its tufts, and
# the soil under it (the same top and soil colours as the flat terrain blocks)
GRASS_TOP, GRASS_DEEP, SOIL = "#a4de00", "#8cc400", "#bcb857"
# the other clay terrain (terrain_clay.py): clods on bare ground, the sand's crust and body, the
# trodden earth of a path and its darker patches (the colours of the flat blocks they replace)
SOIL_DARK, SAND_TOP, SAND_BODY, EARTH, EARTH_DARK = "#a39f47", "#f3dc96", "#dcc07a", "#c08a4e", "#a8743d"
# the open field: peat and its murky water, reeds and their cattails, the dark water of a well
PEAT, BOG, REED, CATTAIL, WELL_WATER = "#5b4532", "#4f6b5c", "#b3a85a", "#73472a", "#2f5470"
# the bare ground: old bone, cold ash, soot and charcoal, rusted iron, the dry thistle's stalk and
# its faded head, amber ore and the bright steel of a blade or a vein of iron
BONE, ASH, SOOT, RUSTED = "#e6dab8", "#9b968e", "#3b3632", "#9c5a36"
THISTLE, THISTLE_HEAD, AMBER, STEEL = "#8c6b45", "#9a7096", "#eda23a", "#b9bec6"
# the animated entities: candle wax, the pale sinter of a geyser's cone and its hot pool
WAX, SINTER, HOT_WATER = "#f3e6c2", "#d9d0b6", "#5fb8c8"
# the ground's own looks (terrain_clay.py): deep, damp earth and the dark at the bottom of a crack
SOIL_DEEP, SOIL_WET, CRACK = "#8f8a3e", "#7a7536", "#55512a"   # CRACK: unused since the cracked look went
# the dead wood of the bare ground: a trunk long dead, weathered grey
DEADWOOD = "#8e8576"
# the rabbit NPC (artifacts/vox/rabbit/rabbit.py): a pale fawn coat, light enough that every tint
# the game multiplies it by (only ever darker) still reads as fur
FUR = "#dcc6a2"
# the trees of the bare ground: dry olive scrub leaf, and the char of a tree a lightning bolt split
LEAF_DRY, CHAR = "#a39c46", "#4a423c"
COPPER = "#a8532c"                                             # copper ore: the dropped item
FLINT, COPPER_BRIGHT = "#59606b", "#df8c50"                    # the tools: a flint head, a copper edge
HANDLE, NET, BONE_EDGE = "#9a6a3c", "#d9c58a", "#f4ecd2"       # a shaft's wood, the net's cord, a honed bone edge
# the space minigame (artifacts/vox/space): the game's water, a deeper ocean and a glass cockpit
WATER, WATER_DEEP, GLASS = "#4cc2e6", "#3586a8", "#9fe3ff"
# the tundra (terrain_clay.py Snow, the snowy pines, rocks and bushes): fresh snow, its blue
# shade for drifts and the underside of a cap, and the clear blue of ice
SNOW, SNOW_SHADE, ICE = "#f4f8fc", "#d3e2ee", "#bfe6f2"
# the crashed ship (vox_buildings.py crashed_ship): pale hull metal, its shaded panels and a blue trim
HULL, HULL_DARK, HULL_BLUE = "#d3dae1", "#8a96a6", "#3f6fb0"
# the red-and-cream ship of the spawn (kit "nave"): warm cream plating and the dark of its engine rings
CREAM, SHIP_DARK = "#efe0d6", "#4b3f4a"
# the glowing mouth of its engines: the only colours that give off light in a render (GLOWING)
SHIP_FIRE, SHIP_GLOW = "#f7812b", "#ffd76c"
PLANET_SEA, PLANET_SEA_DEEP, PLANET_LAND = "#2470d4", "#1f63c2", "#4cae42"
# more tones of the home planet's sea, lighter and darker than PLANET_SEA
PLANET_SEA_LIGHT, PLANET_SEA_DEEPER = "#2c80e4", "#1b57b0"
GLOWING = {SHIP_FIRE: 1.5, SHIP_GLOW: 3.0}
# New colours go at the end: the indices of the files already written must not move.
PALETTE = [LEAF, LEAF_DARK, LEAF_AUTUMN, ROSETTE, WOOD, BIRCH, BIRCH_MARK, BARK, CUT, MOSS,
           RED, WHITE, YELLOW, PINK, CAP, STEM, DOT, OCHRE, RUST, ROCK, ROCK_DARK,
           STONE_SAND, STONE_CLAY, GRAVEL, DIRT, RUNE_BLUE, RUNE_CYAN, RUNE_DARK,
           PLANK, TIMBER, PLASTER, DOOR, THATCH, TURF, TILE, SHINGLE, SHINGLE_DARK,
           GLOW, IRON, FIRE, BREW, STEP, STEP_DEEP, TREAD,
           PALM_BARK, PALM_RING, COCONUT, DRIFT, FISH, ROPE,
           GRASS_TOP, GRASS_DEEP, SOIL,
           SOIL_DARK, SAND_TOP, SAND_BODY, EARTH, EARTH_DARK,
           PEAT, BOG, REED, CATTAIL, WELL_WATER,
           BONE, ASH, SOOT, RUSTED, THISTLE, THISTLE_HEAD, AMBER, STEEL,
           WAX, SINTER, HOT_WATER,
           SOIL_DEEP, SOIL_WET, CRACK, DEADWOOD, FUR,
           LEAF_DRY, CHAR, COPPER, FLINT, COPPER_BRIGHT, HANDLE, NET, BONE_EDGE,
           WATER, WATER_DEEP, GLASS, SNOW, SNOW_SHADE, ICE,
           HULL, HULL_DARK, HULL_BLUE, CREAM, SHIP_DARK, SHIP_FIRE, SHIP_GLOW,
           PLANET_SEA, PLANET_SEA_DEEP, PLANET_LAND, PLANET_SEA_LIGHT, PLANET_SEA_DEEPER]


def box(x, y, z0, sx, sy, sz, color, r):
    """One rounded box in voxels, centred on (x, y), from z0 up. Its edges are snapped to
    whole voxels, so an odd size comes out exactly that many voxels wide."""
    s = SCALE
    x, y = round(x - sx / 2) + sx / 2, round(y - sy / 2) + sy / 2
    return dict(c=(x * s, y * s, (z0 + sz / 2) * s), h=(sx / 2 * s, sy / 2 * s, sz / 2 * s),
                r=min(r, sx / 2, sy / 2, sz / 2) * s, color=color, zs=0, pocket=None)


def leaf(sx, sy, sz, r):
    """One rounded block of the given size: leaves, and the wall and roof cells of kit 3."""
    return lambda color: [box(0, 0, 0, sx, sy, sz, color, r)]


def trunk(color):
    marks = [box(4, 6.5, 8, 5, 2, 2, BIRCH_MARK, 1), box(6.5, -3, 18, 2, 5, 2, BIRCH_MARK, 1)]
    return [rod(0, 0, 0, 14, 28, color, 3)] + (marks if color == BIRCH else [])


def wildflower(petal):
    out = [stick((0, 0, 0), (0, 0, 12), 2.6, ROSETTE, 1.1)]
    out += [blob(dx, dy, 12, 5, 5, 3, petal) for dx, dy in ((2.6, 0), (-2.6, 0), (0, 2.6), (0, -2.6))]
    return out + [ball(0, 0, 12, 3.4, 3.4, 3, YELLOW)]


def sunflower(petal):
    """A tall stem with a broad leaf and a head turned to the camera: a ring of petals and a dark
    seed disc pushed toward +x and +y, the faces the sprite shows."""
    return [stick((0, 0, 0), (0, 0, 24), 3, ROSETTE, 1.2), blob(4, 0, 9, 9, 2, 4, ROSETTE, rot_y(-0.4)),
            blob(-1, 3, 15, 2, 8, 4, ROSETTE, rot_x(-0.4)),
            blob(0, 0, 26, 14, 14, 11, petal), blob(3, 3, 27, 9, 9, 8, BARK)]


def stone(sx, sy, sz, r, moss=False):
    """A stone that takes any of the stone colours, with an optional slab of moss on top."""
    def build(color):
        cap = [box(-1, 1, sz - 1, sx * .6, sy * .6, 3, MOSS, 1.4)] if moss else []
        return [box(0, 0, 0, sx, sy, sz, color, r)] + cap
    return build


def rune(color):
    """A glyph pressed into a +x face (turn it for a +y face): its pivot is on the face plane."""
    return [box(0, 0, 0, 2, 3, 12, color, 0), box(0, 3, 7, 2, 3, 3, color, 0), box(0, -3, 3, 2, 3, 3, color, 0)]


def rune_flat(color):
    """The same glyph lying on a top face: its pivot sits one voxel under the surface."""
    return [box(0, 0, 0, 12, 3, 2, color, 0), box(3, 3, 0, 3, 3, 2, color, 0), box(-3, -3, 0, 3, 3, 2, color, 0)]


def door(color):
    return [box(0, 0, 0, 3, 20, 32, TIMBER, 1), box(1, 0, 0, 3, 14, 28, color, 1), box(2, 4, 12, 2, 3, 3, YELLOW, 0)]


def window(color):
    return [box(0, 0, 0, 3, 16, 16, TIMBER, 1), box(1, 0, 3, 3, 10, 10, color, 1)]


def shield(color):
    return [box(0, 0, 0, 3, 15, 15, color, 7), box(1, 0, 5, 3, 5, 5, YELLOW, 2)]


def dragon(color):
    """The carved head that ends a ridge: a neck rising outward along +x and a snout."""
    return [box(0, 0, 0, 6, 6, 14, color, 2), box(4, 0, 10, 6, 6, 10, color, 2), box(9, 0, 15, 8, 5, 5, color, 2)]


def arrow_board(sign):
    """A signboard on a +x face with an arrow cut in it, pointing along +y when `sign` is 1 and
    along -y when it is -1; `turned` lays it on a +y face to point along x."""
    def build(color):
        k = sign
        return [box(0, 0, 0, 3, 44, 22, color, 2),
                box(1, -4 * k, 8, 3, 24, 6, CUT, 1.5),
                box(1, 12 * k, 4, 3, 6, 14, CUT, 1.5), box(1, 16 * k, 7, 3, 4, 8, CUT, 1.5)]
    return build


def palm_trunk(color):
    """One ringed segment of a palm trunk: stacked every 14 the rings read as the bark scars."""
    return [rod(0, 0, 0, 11, 13, color, 4), rod(0, 0, 11, 13, 3, PALM_RING, 1.4)]


def frond(color):
    """One palm frond hanging out along +x from the crown: a long leaf blade arching out and down,
    broad at its root and thinning to the tip. Its pivot is the crown, so it reaches 21 below it;
    spin it for the other sides."""
    return leaf_arc(((0, 0, 1), (16, 0, -2), (32, 0, -9), (45, 0, -16), (54, 0, -21)), (17, 15, 12, 9, 5), color, stretch=1.3)


def frond_diag(color):
    """The same frond hanging out along the diagonal between +x and +y."""
    return leaf_arc(((0, 0, 1), (11, 11, -2), (22, 22, -9), (31, 31, -16), (37, 37, -21)), (17, 15, 12, 9, 5), color, stretch=1.3)


def frond_short(color):
    """A short, stout frond along +x: a broad leaf blade, for dense or young crowns."""
    return leaf_arc(((0, 0, 1), (12, 0, -2), (22, 0, -6), (31, 0, -10)), (16, 14, 11, 6), color)


def frond_short_diag(color):
    """The short frond along the diagonal between +x and +y."""
    return leaf_arc(((0, 0, 1), (9, 9, -2), (16, 16, -6), (22, 22, -10)), (16, 14, 11, 6), color)


def frond_up(color):
    """A frond rising along +x like a young palm's: a blade climbing and leaning out."""
    return leaf_arc(((0, 0, 3), (9, 0, 8), (15, 0, 15), (18, 0, 24)), (14, 12, 10, 6), color)


def frond_up_diag(color):
    """The rising frond along the diagonal between +x and +y."""
    return leaf_arc(((0, 0, 3), (6, 6, 8), (11, 11, 15), (13, 13, 24)), (14, 12, 10, 6), color)


def hull_mid(color):
    """One module of a longship hull, along x: a bottom as wide as the hull, two side strakes
    standing on it from z = 0 and the dark gunwales, open on top. 60 wide and 26 high."""
    return ([box(0, 0, 0, 26, 50, 8, color, 3)]
            + [b for s in (-1, 1) for b in (box(0, s * 24, 0, 26, 8, 22, color, 3),
                                             box(0, s * 27, 18, 26, 6, 8, TIMBER, 2.4))])


def hull_end(color):
    """The bow of a longship hull, closing toward +x in three steps up to the tall stem post
    (spin it twice for the stern). Each step's bottom reaches out under its side strakes, so the
    sides stand on it instead of floating beside a narrow keel."""
    out = [box(-7, 0, 0, 12, 46, 8, color, 3), box(4, 0, 0, 12, 34, 8, color, 3),
           box(12, 0, 0, 8, 20, 8, color, 3), box(16, 0, 0, 8, 8, 40, TIMBER, 2.4)]
    for s in (-1, 1):
        out += [box(-7, s * 20, 0, 12, 8, 22, color, 3), box(4, s * 14, 0, 12, 8, 24, color, 3),
                box(12, s * 7, 0, 8, 7, 26, color, 2.6),
                box(-7, s * 23, 18, 12, 6, 8, TIMBER, 2.4), box(4, s * 17, 20, 12, 6, 8, TIMBER, 2.4)]
    return out


def anchor(color):
    """An iron anchor stood on its crown: curved arms on the sand along x, shank, stock along y, ring."""
    out = arc((0, 0, 20), 18, 270, 345, 4, 7, 6, color, plane="xz") + arc((0, 0, 20), 18, 270, 195, 4, 7, 6, color, plane="xz")
    out += [blob(17.4, 0, 14, 5, 7, 12, color, rot_y(-0.5)), blob(-17.4, 0, 14, 5, 7, 12, color, rot_y(0.5))]
    out += [stick((0, 0, 3), (0, 0, 52), 7, color, 2.6), stick((0, -16, 45.5), (0, 16, 45.5), 6, color, 2.4)]
    return out + ring((0, 0, 57), 4.5, 2.6, color, plane="yz", n=10)


def flag(color):
    """A striped flag on a +x face, flying toward +y from its pole: its pivot is on the face."""
    out = [box(0, 20, 0, 2, 40, 28, color, 0.6)]
    return out + [box(1, 20, z, 2, 40, 5, WHITE, 0) for z in (6, 17)]


def rope_coil(color):
    """A coil of rope: two round turns lying one on the other round a hollow middle."""
    return ring((0, 0, 2), 6, 3.6, color, plane="xy", n=14) + ring((0.6, 0.4, 5), 5, 3.2, color, plane="xy", n=12)


def crab(color):
    """A beach crab facing +x: body, two claws, legs and eyes."""
    out = [box(0, 0, 2, 16, 19, 7, color, 3.2), box(12, 7, 1, 8, 7, 5, color, 2.2), box(12, -7, 1, 8, 7, 5, color, 2.2)]
    out += [box(dx, s * 11, 0, 3, 5, 3, color, 1.2) for s in (-1, 1) for dx in (-5, 2)]
    return out + [box(6, s * 3, 8, 3, 3, 3, BIRCH_MARK, 1.2) for s in (-1, 1)]


def gull(color):
    """A gull standing and looking toward +x: body, grey wing, head, yellow beak and legs."""
    return [box(-1, 0, 0, 3, 6, 5, YELLOW, 1), box(0, 0, 5, 20, 11, 11, color, 4.5),
            box(-3, 0, 13, 16, 12, 4, ROCK, 1.8), box(-13, 0, 10, 8, 6, 3, ROCK_DARK, 1.2),
            box(9, 0, 13, 9, 9, 9, color, 3.8), box(15, 0, 16, 6, 3, 3, YELLOW, 1)]


# ------------------------------------------------------------------ the open field (kit 1-3)
def toadstool(color):
    """A big toadstool: a pale stem under a wide cap, three white dots on the cap."""
    return ([rod(0, 0, 0, 9, 19, STEM, 3.6), ball(0, 0, 15, 27, 25, 12, color)]
            + [box(dx, dy, 25, 4, 4, 3, DOT, 1.4) for dx, dy in ((6, -4), (-4, 6), (-6, -6), (7, 7))])


def grass_tuft(color):
    """A tuft of tall grass: blades fanning out of a low clump like a fountain, each a whole
    blade that thins to a point and bends further out as it rises. Up to 34 high."""
    out = [ball(0, 0, 0, 12, 12, 8, color)]
    blades = (((0, 0), 34), ((1.2, 0), 28), ((0, 1.2), 30), ((-1.2, 0), 25), ((0, -1.2), 26),
              ((1, 1), 24), ((-1, 1), 22), ((1, -1), 23), ((-1, -1), 20))
    for (dx, dy), h in blades:
        out += leaf_arc(((dx, dy, 2), (dx * 4, dy * 4, h * 0.45), (dx * 9, dy * 9, h * 0.8), (dx * 14, dy * 14, h)),
                        (5, 4, 3, 1.6), color, thick=2.2)
    return out


def reed(color):
    """A reed: a thin stalk with its brown cattail near the top and a blade beside it."""
    return [stick((0, 0, 0), (0, 0, 36), 3, color, 1.2), blob(0, 0, 27, 5, 5, 11, CATTAIL),
            stick((3, 1, 0), (5, 2, 22), 3, color, 1.2)]


def puddle(color):
    """A peat puddle lying on the ground: an uneven rim of wet peat round murky water. 52 x 40,
    4 high: a flat piece, like a fallen leaf or a cloth, not a floor."""
    return [box(0, 0, 0, 52, 32, 3, PEAT, 1.4), box(-6, 4, 0, 40, 40, 3, PEAT, 1.4),
            box(8, -6, 0, 30, 30, 3, PEAT, 1.4),
            box(0, 1, 1, 40, 22, 3, color, 1), box(-5, 4, 1, 28, 30, 3, color, 1)]


def log_long(color):
    """A long fallen trunk along x with pale cut ends and moss on its back: 150 x 20 x 19."""
    return [rod(0, 0, 0, 20, 150, color, 7, "x"), rod(75.5, 0, 3, 14, 2, CUT, 1.4, "x"),
            rod(-75.5, 0, 3, 14, 2, CUT, 1.4, "x"), box(-30, -2, 17, 36, 10, 3, MOSS, 1.4),
            box(32, -1, 17, 20, 8, 3, MOSS, 1.4)]


def disc(d, t, color, plane, z0=0, rows=6):
    """A round disc of diameter d and thickness t, one whole cylinder. plane: "xz" stands facing +y,
    "yz" stands facing +x, "xy" lies flat. Its pivot is the centre of its base. (`rows` is kept
    for the callers; a mesh disc needs no rows.)"""
    s = SCALE
    if plane == "xy":
        c, rot = (0, 0, z0 + t / 2), UPRIGHT
    elif plane == "xz":
        c, rot = (0, 0, z0 + d / 2), ACROSS
    else:
        c, rot = (0, 0, z0 + d / 2), IDENTITY
    return [dict(kind="cyl", c=tuple(v * s for v in c), h=(t / 2 * s, d / 2 * s, d / 2 * s),
                 r=min(t / 2.2, 1.6) * s, rot=rot, color=color, zs=0, pocket=None)]


def root_plate(color):
    """The torn-up root plate at a fallen trunk's foot: a round disc standing across x, earth
    still caught in its face and roots reaching out of its rim."""
    out = disc(46, 10, color, "yz") + [blob(5, 0, 23, 6, 28, 28, EARTH_DARK)]
    return out + [stick((0, 20, 10), (2, 30, 4), 6, color, 2.4), stick((0, -20, 16), (3, -31, 12), 6, color, 2.4),
                  stick((0, 8, 42), (2, 12, 52), 6, color, 2.4), stick((0, -12, 40), (3, -16, 50), 5, color, 2)]


def wheel(color):
    """A cart wheel standing on its rim, its face toward +y: a timber rim, a plank face, spokes and
    an iron hub."""
    out = ring((0, 0, 16), 14, 3.6, color, plane="xz", n=16) + disc(26, 3.5, PLANK, "xz", z0=3)
    out += [stick((0, 0, 16), (11 * math.cos(a), 0, 16 + 11 * math.sin(a)), 2.4, color, 1)
            for a in (k * math.pi / 3 for k in range(6))]
    return out + [rod(0, 0, 12, 8, 9, IRON, 2.4, "y")]


def wheel_flat(color):
    """The same wheel lying on the ground, its hub up."""
    out = ring((0, 0, 1.8), 14, 3.6, color, plane="xy", n=16) + disc(26, 3, PLANK, "xy")
    return out + [rod(0, 0, 0, 8, 6, IRON, 2)]


def spear(color):
    """A spear stuck upright in the ground: a long round shaft and a leaf-shaped iron head. 80 high."""
    return [stick((0, 0, 0), (0, 0, 68), 3, color, 1.2), rod(0, 0, 65, 4.6, 3, IRON, 1.2),
            blob(0, 0, 72, 5, 2.6, 13, IRON)]


def chest(color):
    """A treasure chest closed (34 x 24 x 25), facing +x: the body, a rounded lid, two iron bands and the gold
    lock on its front."""
    out = [box(0, 0, 0, 34, 24, 16, color, 3), box(0, 0, 15, 34, 24, 10, color, 4.6)]
    out += [box(dx, 0, 0, 4, 25, 25, IRON, 1.6) for dx in (-10, 10)]
    return out + [box(17, 0, 12, 2, 7, 7, YELLOW, 1.4)]


def totem(color):
    """One carved section of a totem pole, its face toward +x: a heavy brow, two eyes, a nose and
    a red mouth. 22 x 22 x 28, stacked every 28 like a trunk."""
    return [box(0, 0, 0, 22, 22, 26, color, 5), box(11, 0, 18, 3, 20, 4, color, 1.4),
            box(12, 5, 13, 2, 5, 4, BIRCH_MARK, 1), box(12, -5, 13, 2, 5, 4, BIRCH_MARK, 1),
            box(12, 0, 7, 4, 5, 8, color, 1.6), box(12, 0, 2, 2, 10, 3, RED, 1)]


def bucket(color):
    return [rod(0, 0, 0, 9, 10, color, 2.4), rod(0, 0, 6, 10, 2, IRON, 1)]


def sack(color):
    """A tied grain sack: a fat body and its knotted neck."""
    return [box(0, 0, 0, 13, 11, 13, color, 5), box(0, 0, 12, 5, 5, 4, color, 2)]


# ------------------------------------------------------------------- the bare ground (kit 1-3)
def bone(color):
    """A long bone lying along x: a round shank and a double knob at each end. 24 x 7 x 5."""
    return [stick((-9, 0, 2.2), (9, 0, 2.2), 4, color, 1.8)] + [ball(dx, dy, 0, 5, 4.4, 5, color)
                                                               for dx in (-9.5, 9.5) for dy in (-1.6, 1.6)]


def rib(color):
    """One rib arching across y over a carcass: one bowed bar on a half circle, 30 wide and 18
    high, its feet on the ground."""
    return arc((0, 0, 0), 13, 180, 0, 8, 4.4, 3.4, color, plane="yz")


def skull(color):
    """A skull facing +x: the round cranium, the jaw under its front, two dark eye sockets and the nose."""
    return [ball(0, 0, 1, 13, 11.5, 12, color), blob(3.5, 0, 2.5, 8, 8, 5, color),
            ball(5.6, -2.5, 5, 2.4, 3, 3, SOOT), ball(5.6, 2.5, 5, 2.4, 3, 3, SOOT), ball(6.2, 0, 2.4, 1.8, 2, 2, SOOT)]


def skull_horned(color):
    """An ox skull facing +x: a long face narrowing to the muzzle, eye sockets, and two pale horns
    curving out and up."""
    out = [blob(-3, 0, 5, 13, 13, 10, color), blob(5, 0, 3.5, 12, 9, 7, color), blob(10, 0, 2.5, 6, 7, 5, color)]
    out += [ball(3.4, s * 4.4, 4.4, 2.4, 3, 3, SOOT) for s in (-1, 1)]
    for s in (-1, 1):
        out += bent(((-5, s * 6, 7), (-5, s * 11, 8), (-5, s * 14, 11), (-5, s * 14.5, 15)), (4.4, 3.6, 2.8, 1.6), CUT)
    return out


def helmet(color):
    """A round iron helmet, its nose guard toward +x: a dome on a band, the guard hanging 5 below
    the rim. 17 x 17 x 11, its pivot at the rim."""
    return [box(0, 0, 0, 17, 17, 3, color, 1.4), box(0, 0, 1, 15, 15, 10, color, 6.5),
            box(8, 0, -5, 2, 3, 7, color, 0.8), box(0, 0, 9, 3, 11, 3, color, 1.2)]


def sword(color):
    """A sword lying along x, its point toward +x: blade, crossguard, grip and pommel. 50 long."""
    return [box(8, 0, 0, 34, 5, 2, color, 1), box(26, 0, 0, 4, 3, 2, color, 1), box(-10, 0, 0, 3, 12, 3, IRON, 1.2),
            box(-15, 0, 0, 7, 3, 3, TIMBER, 1.2), box(-20, 0, 0, 4, 4, 4, IRON, 1.6)]


def shield_flat(color):
    """A round shield lying face up on the ground: a painted disc and its iron boss."""
    return disc(26, 3, color, "xy", rows=8) + [box(0, 0, 2, 8, 8, 3, IRON, 2.6)]


def link(color):
    """One chain link lying flat along x: an oval ring 12 x 8 x 3 with its hole open."""
    return ring((0, 0, 1.5), (5, 3), 2.2, color, plane="xy", n=12)


def link_up(color):
    """The next link of a chain, standing on its edge along x: 12 long, 3 thick, 8 high."""
    return ring((0, 0, 4), (5, 3), 2.2, color, plane="xz", n=12)


def pickaxe(color):
    """A pickaxe leaning toward +x: a round handle rising to the iron head, which curves down to its
    points across y. 54 high."""
    return ([stick((0, 0, 0), (19, 0, 47), 4, color, 1.6), ball(19, 0, 45, 6, 6, 6, IRON)]
            + arc((19, 0, 37), 12, 90, 20, 4, 4.6, 2.4, IRON, plane="yz")
            + arc((19, 0, 37), 12, 90, 160, 4, 4.6, 2.4, IRON, plane="yz"))


def thistle(height):
    """A dry thistle `height` high: a stiff stalk, spiny leaves jutting from it in pairs, and three
    prickly heads, their tufts faded to a dry mauve, on short side branches."""
    def build(color):
        out = [stick((0, 0, 0), (0, 0, height), 3, color, 1.2)]
        for k, z in enumerate(range(3, height - 12, 7)):
            dx, dy = (1, 0) if k % 2 == 0 else (0, 1)
            for s in (-1, 1):
                out.append(stick((0, 0, z), (s * dx * 10, s * dy * 10, z + 5), 2, color, 0.8))
                out.append(blob(s * dx * 5, s * dy * 5, z + 2.5, 8 if dx else 3, 3 if dx else 8, 1.6, color,
                                rot_y(-s * 0.45) if dx else rot_x(s * 0.45)))
        heads = ((0, 0, height), (7, 0, height - 9), (0, -6, height - 15))
        for x, y, z in heads:
            if (x, y) != (0, 0):
                out.append(stick((0, 0, z - 6), (x, y, z - 1), 2, color, 0.8))
            out += [ball(x, y, z - 4, 7, 7, 6, color), ball(x, y, z, 5.5, 5.5, 6, THISTLE_HEAD)]
            out += [stick((x, y, z - 1), (x + sx * 5, y + sy * 5, z + 1), 1.4, color, 0.6)
                    for sx, sy in ((1, 0), (-1, 0), (0, 1), (0, -1))]
        return out
    return build


def vein(color):
    """A streak of ore pressed into a +x face (turn it for +y): three lumps stepping up and
    across, its pivot on the face plane. 3 x 20 x 16."""
    return [box(0, -6, 0, 3, 8, 5, color, 1.6), box(0, 0, 5, 3, 9, 5, color, 1.6), box(0, 6, 10, 3, 8, 6, color, 1.6),
            box(1, 1, 6, 2, 3, 3, WHITE, 1)]


def menhir(color):
    """A rough granite menhir about two blocks high: three uneven courses that lean back and narrow
    as they rise, and a blunt top."""
    return [box(0, 0, 0, 32, 22, 62, color, 7), box(-2, 1, 56, 28, 20, 52, color, 7),
            box(-4, 2, 102, 22, 17, 40, color, 6.5), box(-6, 2, 138, 12, 13, 12, color, 4.5)]


def ash(color):
    """A low heap of cold ash with charcoal lumps in it."""
    return [box(0, 0, 0, 22, 18, 4, color, 2), box(-1, 1, 2, 16, 13, 5, color, 3.4), box(-2, 1, 5, 9, 8, 4, color, 3.6),
            box(6, -5, 2, 6, 5, 5, SOOT, 2), box(-7, 5, 1, 5, 6, 5, SOOT, 2), box(2, 6, 4, 4, 4, 4, SOOT, 1.6)]


def pit(color):
    """The floor of a dug pit: a dark earth rim round a darker hollow. 50 x 44, 2 high: a flat
    piece like the puddle, not a floor."""
    return [box(0, 0, 0, 50, 36, 2, color, 1), box(-3, 3, 0, 40, 44, 2, color, 1),
            box(-1, 1, 0, 36, 28, 3, SOOT, 1)]


def crossbow(color, loosed=False):
    """A tower's crossbow aimed along +x and a little down: a stock, two bent arms of `color`, the cord
    and a loaded bolt with an iron point, on a swivel; `loosed`, its arms sprung forward and no bolt.
    56 x 58 x 26, its pivot under the swivel."""
    out = [rod(0, 0, 0, 13, 5, IRON, 1.6), rod(0, 0, 4, 8, 9, TIMBER, 1.6),
           stick((-19, 0, 18), (16, 0, 13), 9, TIMBER, 2.4)]
    if loosed:
        for s in (-1, 1):
            out += [stick((14, 0, 16), (13, s * 16, 17), 8, color, 2.2), stick((13, s * 16, 17), (6, s * 29, 18), 6, color, 2),
                    stick((6, s * 29, 18), (5, 0, 20), 2, ROPE)]
        return out
    for s in (-1, 1):
        out += [stick((14, 0, 16), (8, s * 16, 17), 8, color, 2.2), stick((8, s * 16, 17), (-4, s * 27, 18), 6, color, 2),
                stick((-4, s * 27, 18), (-12, 0, 20), 2, ROPE)]
    return out + [stick((-13, 0, 23), (26, 0, 17.6), 4, CUT, 1.2), blob(29, 0, 17.2, 12, 8, 6, IRON)]


def catapult(color, loosed=False):
    """A tower's catapult: two uprights and their axle of `color`, the arm thrown back and a boulder
    waiting in its cup; `loosed`, the arm flung over and its cup empty. 48 x 32 x 40, throwing toward +x."""
    out = [stick((8, s * 12, 0), (0, s * 11, 22), 5.4, color, 1.6) for s in (-1, 1)]
    out += [stick((-10, s * 12, 0), (0, s * 11, 22), 5.4, color, 1.6) for s in (-1, 1)]
    out += [stick((0, -14, 20), (0, 14, 20), 5, IRON, 1.4)]
    if loosed:
        return out + [stick((-9, 0, 9), (12, 0, 43), 5.6, color, 1.6), blob(14, 0, 46, 9, 15, 15, TIMBER, rot_y(0.5))]
    out += [stick((12, 0, 11), (-16, 0, 29), 5.6, color, 1.6)]
    return out + [blob(-18, 0, 30, 15, 15, 7, TIMBER), blob(-18, 0, 35, 13, 13, 12, ROCK)]


def resin(color):
    """Resin running down a +x face from a knot and pooling into a drop. 7 x 16 x 24, its pivot on the face."""
    return [blob(1, 0, 20, 7, 15, 9, color), blob(1.4, -4, 12, 5, 5, 17, color), blob(1.6, 4, 9, 5.6, 6, 20, color),
            blob(2.4, 4, 2.5, 7, 7.4, 7, color), blob(3.6, 2, 21, 2.4, 4, 3, WHITE)]


def post_tip(color):
    """The cut point of a fence post: it goes on a trunk_thin. 10 x 10 x 14."""
    return [stick((0, 0, 0), (0, 0, 7), 9, WOOD, 2.2), stick((0, 0, 5), (0, 0, 13), 5.5, color, 2)]


def stake(color):
    """A sharpened stake leaning out over +x: a stout round shaft and a pale cut point. 26 x 8 x 36,
    its pivot under the middle of its foot."""
    return [stick((-8, 0, 0), (7, 0, 25), 8, WOOD, 2.2), stick((6, 0, 23.4), (10.4, 0, 30.6), 6, color, 2),
            stick((10, 0, 30), (13, 0, 35), 3.4, color, 1.4)]


CUT_AMBER = "#ffd06a"


def shard(x, y, z, height, width, color, lean=0, turn=0):
    """A cut crystal standing at (x, y, z): a square prism set edge on under a cube on its corner, which is
    its point, all leaning `lean` degrees towards `turn`."""
    edge = width * 0.76
    tall = height - edge * 0.87
    point = matmul(rot_y(math.atan(math.sqrt(2))), rot_z(math.radians(45)))
    body = [box(0, 0, 0, width, width, tall, color, 0.8)]
    body += posed([box(0, 0, -edge / 2, edge, edge, edge, CUT_AMBER, 0.6)], point, 0, 0, tall)
    tilt = matmul(rot_z(math.radians(turn)), rot_y(math.radians(lean)))
    return posed(body, tilt, x, y, z)


def crystal(color):
    """A cluster of cut crystals: a tall one and four that lean away from it. 30 x 30 x 46."""
    out = shard(0, 0, 0, 46, 13, color)
    for turn, height, tone in ((48, 24, OCHRE), (-42, 22, color), (138, 28, color), (228, 24, OCHRE)):
        out += shard(5 * math.cos(math.radians(turn)), 5 * math.sin(math.radians(turn)), 0, height, 7.5, tone, 24, turn)
    return out


def fire_bowl(color, loosed=False):
    """The bowl of a flame tower with the maw it breathes through: a hood behind the coals and a
    copper-lipped horn along +x; `loosed`, the hood tipped forward and coals out in the horn. Its pivot is
    the foot of the bowl."""
    lean = 6 if loosed else 0
    out = [box(0, 0, 0, 20, 20, 5, IRON, 2), rod(0, 0, 4, 30, 6, IRON, 2.4), rod(0, 0, 8, 37, 5, IRON, 2.2),
           rod(0, 0, 11, 29, 3, SOOT, 1.4), ball(-4, 4, 11, 11, 11, 5, FIRE), ball(4, -5, 11, 10, 10, 5, FIRE)]
    out += [rod(20, 0, 5, 16, 22, color, 2.4, "x"), rod(26, 0, 7, 12, 11, SOOT, 1, "x")]
    out += ring((31, 0, 13), 8.4, 4.6, COPPER_BRIGHT, "yz")
    out += [stick((-14, y, 11), (-12 + lean, y * 0.8, 30 - lean / 2), 7, color, 2.4) for y in (-13, -6.5, 0, 6.5, 13)]
    out += [ball(31, 0, 8, 7, 11, 10, FIRE), ball(33, 0, 10, 6, 6, 6, YELLOW)] if loosed else []
    return out


def spire_head(color, loosed=False):
    """The crystal of an amber spire in its claws, leaning along +x at who it strikes; `loosed`, it lunges
    further and its claws spring open. Its pivot is the top of the pillar."""
    lean, gape = (0.62, 24) if loosed else (0.34, 17)
    out = posed(crystal(AMBER), rot_y(lean), 0, 0, 0)
    for turn in (45, 135, 225, 315):
        c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        tip = gape - 5 if not loosed else gape + 2
        out += [stick((c * 14, s * 14, -4), (c * gape * 1.3, s * gape * 1.3, 14), 6, color, 1.6),
                stick((c * gape * 1.3, s * gape * 1.3, 13), (c * tip * 1.3 + 4, s * tip * 1.3, 27), 4.6, color, 1.4)]
    return out


def mine_shell(color):
    """The shell of a mine: a flat drum under a low dome, a ring of blunt horns round it and the glowing cap
    that is stepped on. 50 x 50 x 26."""
    horn = CUT if color == COCONUT else STEEL
    out = [rod(0, 0, 0, 40, 8, color, 2.4), blob(0, 0, 8, 35, 35, 26, color), rod(0, 0, 6, 42, 3.4, SOOT, 1.2)]
    for turn in range(0, 360, 60):
        c, s = math.cos(math.radians(turn + 15)), math.sin(math.radians(turn + 15))
        out += [stick((c * 13, s * 13, 14), (c * 21, s * 21, 20), 6, horn, 2)]
    return out + [rod(0, 0, 18, 15, 5, SOOT, 1.4), rod(0, 0, 21, 10, 4.4, FIRE, 1.6)]


def torch_cup(color):
    """An iron fire cup for a post's head: a narrow foot, a flaring bowl and glowing coals heaped
    just over its rim. 14 x 14 x 13; the flame itself is drawn by the game."""
    return [box(0, 0, 0, 8, 8, 4, color, 1.6), box(0, 0, 3, 14, 14, 8, color, 3),
            box(0, 0, 9, 10, 10, 3, SOOT, 1.4), box(0, 0, 10, 8, 8, 3, FIRE, 1.6), box(1, -1, 11, 4, 4, 2, YELLOW, 1.2)]


def bowl(color):
    """A brazier's wide iron bowl: a narrow base flaring out to a thick rim, heaped with coals
    that glow in two places. 38 x 38 x 15; the flames are drawn by the game."""
    return [box(0, 0, 0, 20, 20, 5, color, 2), box(0, 0, 4, 30, 30, 6, color, 2.6),
            box(0, 0, 8, 38, 38, 5, color, 2.2), box(0, 0, 11, 30, 30, 3, SOOT, 1.4),
            box(-4, 3, 12, 11, 11, 3, FIRE, 2.4), box(6, -4, 12, 10, 10, 3, FIRE, 2.4),
            box(1, 6, 13, 7, 7, 2, YELLOW, 1.6), box(-6, -6, 12, 6, 6, 3, SOOT, 1.6)]


def candle(h):
    """A church candle h voxels high with a drip of wax down its lit side and a black wick on
    top; the flame is drawn by the game."""
    def build(color):
        return [box(0, 0, 0, 7, 7, h, color, 2.8), box(4, 1, h - 7, 2, 3, 6, color, 1),
                box(0, 0, h, 2, 2, 3, SOOT, 0.8)]
    return build


def sinter(sx, sy, sz):
    """A ledge of the mineral crust a geyser builds round its mouth: a flat, irregular slab."""
    def build(color):
        return [box(0, 0, 0, sx, sy, sz, color, 3.2), box(-2, 3, sz - 2, sx * .6, sy * .55, 3, color, 1.4)]
    return build


def fish_flat(color):
    """A dead fish lying on its side along x: body, head and a fanned tail. 22 x 9 x 4."""
    return [box(0, 0, 0, 14, 8, 4, color, 1.8), box(-8, 0, 0, 5, 7, 4, color, 1.8),
            box(9, 0, 0, 4, 9, 3, color, 1), box(-9, 2, 2, 2, 2, 2, SOOT, 0)]


LEAVES = dict(green=LEAF, dark=LEAF_DARK, autumn=LEAF_AUTUMN, blossom=PINK, dry=LEAF_DRY, snow=SNOW)
BARKS = dict(brown=WOOD, birch=BIRCH, timber=TIMBER, dead=DEADWOOD, char=CHAR)
STONES = dict(grey=ROCK, dark=ROCK_DARK, sand=STONE_SAND, clay=STONE_CLAY)
WALLS = dict(plank=PLANK, timber=TIMBER, plaster=PLASTER)
ROOFS = dict(thatch=THATCH, turf=TURF, tile=TILE, shingle=SHINGLE, dark=SHINGLE_DARK, red=RED, white=WHITE)
def shape(kind, x, y, z, sx, sy, sz, color, r=0.0):
    """A centred ellipsoid ("ell") or cylinder along x ("cyl", sy = sz = its diameter) in voxels:
    the curved shapes a box cannot round into."""
    s = SCALE
    return dict(kind=kind, c=(x * s, y * s, z * s), h=(sx / 2 * s, sy / 2 * s, sz / 2 * s), r=r * s,
                color=color, zs=0, pocket=None)


IDENTITY = ((1, 0, 0), (0, 1, 0), (0, 0, 1))
UPRIGHT = ((0, 0, -1), (0, 1, 0), (1, 0, 0))      # a cylinder's own x stood up along z
ACROSS = ((0, -1, 0), (1, 0, 0), (0, 0, 1))       # …or laid along y


def rod(x, y, z0, d, length, color, r=1.0, axis="z"):
    """A round rod in voxels: standing (`axis` "z", foot at z0) or lying along x or y (its underside
    at z0), `d` across and `length` long, its rims rounded by r. Trunks, logs, barrels."""
    s = SCALE
    if axis == "z":
        c, rot = (x, y, z0 + length / 2), UPRIGHT
    else:
        c, rot = (x, y, z0 + d / 2), (IDENTITY if axis == "x" else ACROSS)
    return dict(kind="cyl", c=tuple(v * s for v in c), h=(length / 2 * s, d / 2 * s, d / 2 * s), r=r * s,
                rot=rot, color=color, zs=0, pocket=None)


def ball(x, y, z0, sx, sy, sz, color):
    """An ellipsoid in voxels, sx x sy x sz, its underside at z0: fruit, nuts, pebbles, caps."""
    return shape("ell", x, y, z0 + sz / 2, sx, sy, sz, color)


def stick(p0, p1, d, color, r=None):
    """A round rod `d` across from voxel point p0 to p1, at any slant: handles, hoops, hooks."""
    s = SCALE
    axis = [p1[i] - p0[i] for i in range(3)]
    length = math.sqrt(sum(v * v for v in axis)) or 1e-9
    x = [v / length for v in axis]
    up = (0, 0, 1) if abs(x[2]) < 0.9 else (1, 0, 0)
    y = [up[1] * x[2] - up[2] * x[1], up[2] * x[0] - up[0] * x[2], up[0] * x[1] - up[1] * x[0]]
    m = math.sqrt(sum(v * v for v in y))
    y = [v / m for v in y]
    z = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]]
    rot = tuple(tuple((x, y, z)[j][i] for j in range(3)) for i in range(3))
    c = tuple((p0[i] + p1[i]) / 2 * s for i in range(3))
    return dict(kind="cyl", c=c, h=(length / 2 * s, d / 2 * s, d / 2 * s), r=(d / 3 if r is None else r) * s,
                rot=rot, color=color, zs=0, pocket=None)


def blob(x, y, z, sx, sy, sz, color, turn=None):
    """An ellipsoid in voxels centred on (x, y, z), turned by `turn` (3 x 3): blades, leaves, nuggets."""
    b = shape("ell", x, y, z, sx, sy, sz, color)
    if turn:
        b["rot"] = turn
    return b


def bent(points, widths, color):
    """A bar through `points` (voxels), `widths[k]` across at point k: sticks that run a little into
    each other, so a bent blade, bough or horn reads as one piece instead of a stair of cubes."""
    out = []
    for k in range(len(points) - 1):
        a, b = points[k], points[k + 1]
        d = (widths[k] + widths[k + 1]) / 2
        lap = [(b[i] - a[i]) * 0.15 for i in range(3)]
        out.append(stick(tuple(a[i] - lap[i] * (k > 0) for i in range(3)), tuple(b[i] + lap[i] for i in range(3)),
                         d, color, d * 0.48))
    return out


def arc(centre, radius, a0, a1, n, d0, d1, color, plane="xz", tip=None):
    """A curved bar: `n` sticks along a circle about `centre` from angle a0 to a1 (degrees, in the
    x–z, y–z or x–y plane), tapering from d0 across to d1; `tip` caps the far end with a ball."""
    def at(a):
        a = math.radians(a)
        u, w = radius * math.cos(a), radius * math.sin(a)
        if plane == "xz":
            return (centre[0] + u, centre[1], centre[2] + w)
        if plane == "yz":
            return (centre[0], centre[1] + u, centre[2] + w)
        return (centre[0] + u, centre[1] + w, centre[2])
    out = []
    lap = 0.35      # each stick runs a little into the next, so the bar reads as one bend, not beads
    for k in range(n):
        t0, t1 = (k - lap) / n, (k + 1 + lap) / n
        d = d0 + (d1 - d0) * (k + 0.5) / n
        out.append(stick(at(a0 + (a1 - a0) * t0), at(a0 + (a1 - a0) * t1), d, color, d / 4))
    if tip:
        p = at(a1)
        out.append(blob(*p, d1 * 1.1, d1 * 1.1, d1 * 1.1, tip))
    return out


def ring(centre, radius, d, color, plane="xy", n=12):
    """A closed hoop `d` thick: a wheel's rim, a chain link, a turn of rope, a well's kerb.
    `radius` may be (along the first axis, along the second) for an oval."""
    ru, rw = radius if isinstance(radius, tuple) else (radius, radius)
    def at(a):
        u, w = ru * math.cos(a), rw * math.sin(a)
        if plane == "xz":
            return (centre[0] + u, centre[1], centre[2] + w)
        if plane == "yz":
            return (centre[0], centre[1] + u, centre[2] + w)
        return (centre[0] + u, centre[1] + w, centre[2])
    out = []
    for k in range(n):
        a0, a1 = 2 * math.pi * (k - 0.3) / n, 2 * math.pi * (k + 1.3) / n
        out.append(stick(at(a0), at(a1), d, color, d / 4))
    return out


def leaf_arc(points, widths, color, thick=6, across=False, stretch=1.45):
    """A leaf blade through `points`: flattened ellipsoids along the line, each laid along its
    stretch and as wide as `widths` says, overlapping into one arching blade (a palm frond). With
    `across`, the blade's flat faces look sideways instead of up (a grass blade standing up)."""
    out = []
    for k in range(len(points) - 1):
        a, b = points[k], points[k + 1]
        dx, dy, dz = (b[i] - a[i] for i in range(3))
        flat = math.hypot(dx, dy) or 1e-9
        yaw, pitch = math.atan2(dy, dx), math.atan2(dz, flat)
        length = math.sqrt(dx * dx + dy * dy + dz * dz) * stretch
        turn = matmul(rot_z(yaw), rot_y(-pitch))
        c = tuple((a[i] + b[i]) / 2 for i in range(3))
        w = (widths[k] + widths[k + 1]) / 2
        t = thick * (1 - 0.12 * k)
        out.append(blob(*c, length, t if across else w, w if across else t, color, turn))
    return out


def rot_x(a):
    c, s = math.cos(a), math.sin(a)
    return ((1, 0, 0), (0, c, -s), (0, s, c))


def rot_y(a):
    c, s = math.cos(a), math.sin(a)
    return ((c, 0, s), (0, 1, 0), (-s, 0, c))


def rot_z(a):
    c, s = math.cos(a), math.sin(a)
    return ((c, -s, 0), (s, c, 0), (0, 0, 1))


def matmul(a, b):
    return tuple(tuple(sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)) for i in range(3))


def frame(n, t):
    """The turn whose z axis is the normal n and whose x axis follows t across it: how a tile lies
    on a curved surface."""
    def unit(v):
        m = math.sqrt(sum(c * c for c in v)) or 1e-9
        return [c / m for c in v]
    n = unit(n)
    d = sum(t[i] * n[i] for i in range(3))
    x = unit([t[i] - d * n[i] for i in range(3)])
    y = [n[1] * x[2] - n[2] * x[1], n[2] * x[0] - n[0] * x[2], n[0] * x[1] - n[1] * x[0]]
    return tuple((x[i], y[i], n[i]) for i in range(3))


def posed(boxes, turn, x, y, z):
    """The boxes of a piece turned by `turn` about its pivot, then set at (x, y, z) in voxels, without
    rounding: the inclined and curved placements whole-voxel `moved` cannot make."""
    out = []
    for b in boxes:
        c = b["c"]
        rc = tuple(sum(turn[a][j] * c[j] for j in range(3)) for a in range(3))
        rot = matmul(turn, b["rot"]) if b.get("rot") else turn
        out.append(dict(b, c=(rc[0] + x * SCALE, rc[1] + y * SCALE, rc[2] + z * SCALE), rot=rot))
    return out


SHIP_U = 14          # one brick of the ship, in voxels
SHIP_GAP, SHIP_R = 0.35, 1.5   # the seam between bricks and the roundness of their edges: fine, like the reference
NOSE_R = 1.6                   # the canopy's front panes are rounder than the hull bricks
CORE_IN = 1.5                  # how far the canopy's glass core sits inside its panes, in voxels
CANOPY_GAP = 0.4               # the canopy's panes: a seam as fine as the hull's, so the glass reads as one dome


def _cut_from(b, body, keep=False, plane=None):
    """The brick `b` cut from the rounded solid `body` (centre, half sizes, exponents ex (tail,
    nose), ey, ez; voxels, the piece's frame): the solid kept in the brick's own frame."""
    centre, half, ex, ey, ez = body
    return dict(b, body=dict(c=[centre[a] * SCALE - b["c"][a] for a in range(3)], h=[h * SCALE for h in half],
                             ex=list(ex), ey=ey, ez=ez, **({"keep": True} if keep else {}), **({"plane": list(plane)} if plane else {})))


def _inside(body, p):
    centre, half, ex, ey, ez = body
    d = [p[a] - centre[a] for a in range(3)]
    e = ex[1] if d[0] > 0 else ex[0]
    return abs(d[0] / half[0]) ** e + abs(d[1] / half[1]) ** ey + abs(d[2] / half[2]) ** ez


SHIP_TONES = dict(C=CREAM, R=RED, G=GLASS, D=SHIP_DARK)
SHIP_AWAY = dict(f=(0, 1), b=(0, -1), p=(1, 1), s=(1, -1), h=(2, 1), u=(2, -1))
FAR = 1000.0


def ship_curve(b, flags):
    """A brick rounded off on the sides `flags` names, by a quarter round as deep as the brick: f
    nose (+x), b tail, p +y, s -y, and h its top or u its underside. With one side and h (or u) it
    is the reference's slope edge; with two sides and no h or u, a corner rounded in plan (a wing
    tip); with two sides and h, a rounded corner of a dome."""
    half = [v / SCALE for v in b["h"]]
    centre, size, ex, ey, ez = [v / SCALE for v in b["c"]], [FAR] * 3, 2.0, 2.0, 2.0
    for ch in flags:
        axis, sign = SHIP_AWAY[ch]
        centre[axis] -= sign * half[axis]
        size[axis] = 2 * half[axis]
    return _cut_from(b, (centre, size, (ex, ex), ey, ez))


def ship_bricks(layers, v0, tall=1.0, gap=SHIP_GAP, r=SHIP_R, tones=SHIP_TONES, long=1.0):
    """Studless clay bricks from a layer map: layers[w][u] is a row of tokens across v (from v0),
    each a brick of SHIP_U: its colour letter (`tones`) and, after it, the sides it is rounded off
    on (ship_curve), or "." for none. A layer `tall` bricks high makes a plate, a row `long` bricks long
    along u. The piece's pivot is the bottom middle of brick (0, 0, 0)."""
    U, out = SHIP_U, []
    for w, rows in enumerate(layers):
        for u, row in enumerate(rows):
            for i, token in enumerate(row.split()):
                if token == ".":
                    continue
                brick = dict(box(u * U * long, (v0 + i) * U, w * U * tall, U * long - gap, U - gap, U * tall - gap, tones[token[0]], r),
                             crisp=True)
                out.append(ship_curve(brick, token[1:]) if len(token) > 1 else brick)
    return out


SHIP_LONG, SHIP_WIDE, SHIP_TALL = 6, 4, 3          # the hull, in bricks (deck included)
SHIP_BACK = -3.5 * SHIP_U                           # where the tail starts along x: the ship's origin is not its middle


def ship_block(u, v, w, size, color, gap=SHIP_GAP, r=SHIP_R):
    """One crisp ship brick of `size` bricks (along u, v, w) whose first cell is (u, v, w)."""
    U = SHIP_U
    lo = [u - 0.5, v - 0.5, w]
    return dict(box((lo[0] + size[0] / 2) * U, (lo[1] + size[1] / 2) * U, w * U, size[0] * U - gap,
                    size[1] * U - gap, size[2] * U - gap, color, r), crisp=True)


def ship_hull(_color):
    """The body of the ship, the reference brick by brick, kept chunky: 7 long (u, tail to nose), 4 across, two
    courses of hull and, behind the canopy (which sits on the hull over u 2..4), a deck that steps up
    to a red block carrying the fin, reaching back under it. Its belly is rounded off along both
    sides; the nose is a red block two wide with its edges rounded, flanked by two cream pieces two
    courses tall rounded off like it and in plan, so the red tip does not stick out alone. A red brick sits low on
    each side by the nose."""
    U = SHIP_U
    out = ship_bricks([
        ["Csu C C Cpu", "Rsu C C Rpu", "Csu C C Cpu", "Csu C C Cpu", "Rsu C C Rpu", ". Rfu Rfu ."],
        ["C C C C", "C C C C", "C C C C", "C C C C", "C C C C", ". Rfh Rfh ."],
        ["Csh C C Cph", "Csh R R Cph"],
        [". C C .", ". Rfh Rfh ."],
    ], v0=-1.5)
    for v in (-1.5, 1.5):        # the nose's cream corners: rounded like the red tip, and in plan
        side = 1 if v > 0 else -1
        corner = ((4.5 * U, (v - side * 0.5) * U, U), (U, U, U), (2, 2), 2, 2)
        out.append(_cut_from(ship_block(5, v, 0, (1, 1, 2), CREAM), corner))
    for v in (-0.5, 0.5):                                  # the deck under the fin's overhang
        out.append(ship_curve(ship_block(-1, v, 3, (1, 1, 1), CREAM), "bh"))
    return out


def ship_canopy(_color):
    """The glass canopy, four bricks across, three long and two courses tall, every pane cut from one
    dome: a back row of bricks, then two curved panes per column, one over the other, each two long and one
    tall, which together make the quarter round of the front down to the hull. Its pivot is the middle of the foot of its back row."""
    U = SHIP_U
    dome = ((0.5 * U, 0, 0), (2 * U, 2.1 * U, 2 * U), (14, 2), 8, 2)
    out = []
    for i in range(4):
        v = i - 1.5
        out += [_cut_from(ship_block(0, v, w, (1, 1, 1), GLASS, CANOPY_GAP, SHIP_R), dome, plane=(0, 1, 2)) for w in (0, 1)]
        for w in (0, 1):                                   # the front: two panes, one over the other, two long and one tall
            out.append(_cut_from(ship_block(1, v, w, (2, 1, 1), GLASS, CANOPY_GAP, NOSE_R), dome, keep=True, plane=(0, 1, 2)))
    inner = (dome[0], tuple(h - CORE_IN for h in dome[1]), dome[2], dome[3], dome[4])      # a glass core under the panes: no seam shows the dark inside
    core = dict(box(U, 0, 0, 3 * U - 2 * CORE_IN, 4 * U - 2 * CORE_IN, 2 * U - CORE_IN, GLASS, SHIP_R), crisp=True)
    out.append(_cut_from(core, inner, plane=(0, 1, 2)))
    return out


def ship_fin(_color):
    """The tail fin, a little thinner than a brick, two courses tall: a cream column at the back and
    in front of it one red ramp, two long and two tall, its leading edge a straight slope. Its pivot
    is the bottom middle of its back brick."""
    U = SHIP_U
    ramp = ((0.5 * U, 0, 0), (2 * U, FAR, 2 * U), (1, 1), 2, 1)
    out = [ship_block(0, 0, w, (1, 1, 1), CREAM) for w in (0, 1)]
    out.append(_cut_from(ship_block(1, 0, 0, (2, 1, 2), RED), ramp))
    return [dict(b, h=(b["h"][0], b["h"][1] * 0.8, b["h"][2])) for b in out]


def ship_wing(_color):
    """A wing, three bricks out from the hull (+y) and three of chord built from two pieces a brick
    and a half long each, a brick thick: red at the root, cream, and a red tip rounded off in plan.
    Its pivot is the middle of its first piece."""
    return ship_bricks([["R C Rbp", "R C Rfp"]], v0=0, tall=1.0, long=WING_LONG)


WING_LONG = 1.5                      # each of a wing's two pieces, in bricks along the hull
SHIP_TYRE = (10.0, 21.0, 12.5)       # the engine's tyre: inner and outer radius, depth of a ring (voxels)


def ship_engine(color):
    """An engine: a fat dark tyre along x, two rings of eight curved tread blocks round a dark hub,
    with a glowing block sunk in its back (-x) mouth. Its pivot is the middle of its axis."""
    inner, outer, deep = SHIP_TYRE
    mid, thick = (inner + outer) / 2, outer - inner
    wide = 2 * math.pi * outer / 8 - 1.4
    out = [shape("cyl", 0, 0, 0, 2 * deep - 1, 2 * outer - 3, 2 * outer - 3, color, 5),
           shape("cyl", 0.5 * deep, 0, 0, deep, 2 * inner + 2, 2 * inner + 2, color, 3)]
    for ring in (-0.5, 0.5):
        for k in range(8):
            a = 2 * math.pi * (k + 0.5) / 8
            n = (0, math.cos(a), math.sin(a))
            seg = dict(box(0, 0, -thick / 2, deep - 0.8, wide, thick, color, 3.2), crisp=True)
            seg = dict(seg, body=dict(c=[0, 0, -mid * SCALE], h=[FAR * SCALE, outer * SCALE, outer * SCALE],
                                      ex=[2, 2], ey=2.0, ez=2.0))
            out += posed([seg], frame(n, (1, 0, 0)), ring * deep, mid * n[1], mid * n[2])
    out += [dict(box(-deep + 3.5, 0, -8, 10, 16, 16, SHIP_FIRE, 5), crisp=True),
            dict(box(-deep - 1, 0, -5, 2, 10, 10, SHIP_GLOW, 3), crisp=True)]
    return out


def ship():
    """The whole ship, level, from its pieces: the hull with the canopy on its middle, the fin over
    its back, a striped wing each side and the two tyre engines at the tail. The middle of the
    hull's foot is the origin, the nose points +x. The crashed ship of the spawn tips it into a
    crater (vox_buildings.crashed_ship); the space minigame flies it (artifacts/vox/space)."""
    U, back = SHIP_U, SHIP_BACK
    out = moved(piece("ship_hull"), back + U / 2, 0, 0)
    out += moved(piece("ship_canopy"), back + 2 * U + U / 2, 0, 2 * U)
    out += moved(piece("ship_fin"), back - U / 2, 0, 4 * U)
    wing = piece("ship_wing")
    out += moved(wing, back + U + 0.75 * U, 2 * U + U / 2, U)                       # u 1..4 of the hull
    out += posed(wing, rot_z(math.pi), back + 3.25 * U, -2 * U - U / 2, U)
    for side in (-1, 1):
        out += posed(piece("ship_engine"), IDENTITY, back - 0.55 * U, side * 1.55 * U, 2.1 * U)
    return out


RUNES = dict(blue=RUNE_BLUE, cyan=RUNE_CYAN, red=RED, dark=RUNE_DARK)

def sprout(color):
    """A young sprout: three leaves standing up out of the ground and leaning apart."""
    return [blob(0, 0, 6, 7, 7, 13, color), blob(6, 2, 4.5, 5, 5, 10, color, rot_y(0.4)),
            blob(1, 6, 3.5, 5, 5, 8, color, rot_x(-0.4))]


# name → (builder, {variant: colour}); a single unnamed variant exports `<name>.glb`.
PIECES = {
    "ship_hull": (ship_hull, {"": CREAM}),
    "ship_canopy": (ship_canopy, {"": GLASS}),
    "ship_fin": (ship_fin, {"": CREAM}),
    "ship_wing": (ship_wing, {"": RED}),
    "ship_engine": (ship_engine, {"": SHIP_DARK}),
    "earth_mound": (lambda c: [box(0, 0, 0, 36, 30, 16, c, 7), box(2, 2, 14, 22, 18, 7, c, 4)], dict(earth=EARTH, dark=EARTH_DARK)),
    "leaf_block": (leaf(26, 26, 26, 6), LEAVES),
    "leaf_block_small": (leaf(20, 20, 20, 5), LEAVES),
    "leaf_cap": (leaf(32, 32, 24, 7), LEAVES),
    "leaf_slab": (leaf(36, 36, 12, 5), LEAVES),
    "leaf_tuft": (leaf(20, 20, 11, 4.5), LEAVES),
    "leaf_dome": (leaf(30, 30, 18, 8), LEAVES),                 # a low rounded cap
    "leaf_column": (leaf(18, 18, 36, 8), LEAVES),               # a tall narrow clump (cell 20)
    "leaf_beam": (leaf(54, 26, 16, 6), LEAVES),                 # a long bough of leaves along x
    "leaf_drop": (leaf(12, 12, 22, 5), LEAVES),                 # a hanging strand (willow)
    "trunk": (trunk, BARKS),
    "trunk_thick": (lambda c: [rod(0, 0, 0, 20, 28, c, 4.5)], BARKS),   # an old, stout trunk
    "trunk_root": (lambda c: [box(0, 0, 0, 28, 28, 10, c, 6)], BARKS),      # the flare at a trunk's foot
    "branch_long": (lambda c: [box(0, 0, 0, 40, 9, 9, c, 3)], BARKS),
    "trunk_thin": (lambda c: [rod(0, 0, 0, 9, 28, c, 2)], BARKS),
    "branch": (lambda c: [rod(0, 0, 0, 8, 26, c, 2.5, "x")], BARKS),
    "stump": (lambda c: [rod(0, 0, 0, 16, 14, c, 3), rod(0, 0, 12.5, 11, 2, CUT, 1)], {"": WOOD}),
    "log": (lambda c: [rod(0, 0, 0, 12, 30, c, 4, "x"), rod(14.5, 0, 2, 8, 2, CUT, 1, "x"),
                       rod(-14.5, 0, 2, 8, 2, CUT, 1, "x"), box(-3, 0, 9.5, 14, 8, 3, MOSS, 1.4)], {"": BARK}),
    "firewood": (lambda c: [rod(0, 0, 0, 12, 30, c, 4, "x"), rod(14.5, 0, 2, 8, 2, CUT, 1, "x"),
                            rod(-14.5, 0, 2, 8, 2, CUT, 1, "x")], {"": WOOD}),
    "fruit": (lambda c: [ball(0, 0, 0, 7, 7, 7, c)], {"": RED}),
    "flower_big": (lambda c: [box(0, 0, 0, 17, 17, 4, ROSETTE, 2), box(0, 0, 4, 10, 10, 7, c, 3.5)],
                   dict(white=WHITE, red=RED, yellow=YELLOW, pink=PINK)),
    "wildflower": (wildflower, dict(red=RED, white=WHITE)),
    "sunflower": (sunflower, {"": YELLOW}),                     # 13 x 13 x 32, a garden flower
    "mushroom": (lambda c: [rod(0, 0, 0, 4, 8, STEM, 1.5), ball(0, 0, 5, 10, 9, 5, c),
                            box(-2, 1, 9, 2, 2, 2, DOT, 0.9)], {"": CAP}),
    "sprout": (sprout, {"": ROSETTE, "dry": THATCH, "straw": REED}),
    "fallen_leaf": (lambda c: [box(0, 0, 0, 15, 11, 2, c, 1)], dict(ochre=OCHRE, rust=RUST)),
    "pebble_s": (lambda c: [box(0, 0, 0, 6, 5, 3, c, 1.2)], {"": ROCK}),
    "pebble_m": (lambda c: [box(0, 0, 0, 9, 8, 4, c, 1.6)], {"": ROCK_DARK}),
    "pebble_l": (lambda c: [box(0, 0, 0, 12, 10, 6, c, 2.4)], {"": ROCK}),
    "rock_s": (lambda c: [box(0, 0, 0, 14, 12, 8, c, 3.4)], {"": ROCK_DARK}),
    # the tundra: the same rocks under a cap of snow, and a low drift
    "rock_s_snow": (lambda c: [box(0, 0, 0, 14, 12, 8, ROCK_DARK, 3.4), box(0, 0, 5, 12, 10, 5, c, 3)], {"": SNOW}),
    "rock_l_snow": (lambda c: [box(0, 0, 0, 30, 26, 18, ROCK, 7), box(-1, 0, 13, 26, 22, 8, c, 6.5)], {"": SNOW}),
    "snow_drift": (lambda c: [box(0, 0, 0, 40, 34, 12, c, 5.5), box(-6, -4, 7, 24, 20, 8, c, 4)], {"": SNOW}),
    "rock_l": (lambda c: [box(0, 0, 0, 30, 26, 18, c, 7), box(-2, -1, 16, 20, 16, 3, MOSS, 1.4)], {"": ROCK}),

    # ---- kit 2: stone -------------------------------------------------------------------
    "stone_block": (stone(26, 26, 26, 5), STONES),             # masonry: one cell of the module
    "stone_half": (stone(26, 26, 12, 4), STONES),              # footing, step, low wall
    "stone_small": (stone(14, 14, 14, 3.5), STONES),           # chimney course, plinth, brazier
    "standing_stone": (stone(22, 16, 54, 7), dict(grey=ROCK, sand=STONE_SAND)),
    "standing_stone_tall": (stone(24, 17, 78, 7.5), dict(grey=ROCK, sand=STONE_SAND)),
    "standing_stone_small": (stone(16, 13, 30, 5.5), dict(grey=ROCK, sand=STONE_SAND)),
    "stone_lying": (stone(54, 20, 10, 4), dict(grey=ROCK, sand=STONE_SAND)),
    "moss_patch": (lambda c: [box(0, 0, 0, 10, 8, 3, c, 1.4)], {"": MOSS}),
    "rune": (rune, RUNES),
    "rune_flat": (rune_flat, RUNES),

    # ---- kit 3: construction ------------------------------------------------------------
    "wall_block": (leaf(26, 26, 26, 4), WALLS),                # one cell of wall, like stone_block
    "wall_half": (leaf(26, 26, 12, 3.5), WALLS),               # gable fill, counter, deck
    "roof_block": (leaf(26, 26, 12, 4.5), ROOFS),              # a roof course: steps 14 in, 12 up
    "ridge": (lambda c: [box(0, 0, 0, 26, 8, 6, c, 2.5)], dict(timber=TIMBER, plank=PLANK)),
    "door": (door, {"": DOOR}),
    "window": (window, dict(lit=GLOW, dark=BIRCH_MARK)),
    "shield": (shield, dict(red=RED, white=WHITE)),
    "dragon": (dragon, dict(timber=TIMBER, plank=PLANK)),
    "banner": (lambda c: [box(0, 0, 0, 2, 12, 18, c, 0), box(1, 0, 7, 2, 4, 4, YELLOW, 0)], {"": RED}),
    "barrel": (lambda c: [rod(0, 0, 0, 12, 15, c, 4), rod(0, 0, 3, 13, 2, IRON, 1),
                          rod(0, 0, 10, 13, 2, IRON, 1)], {"": PLANK}),
    "crate": (lambda c: [box(0, 0, 0, 13, 13, 12, c, 1.5), box(0, 0, 11, 9, 9, 2, CUT, 0.5)], {"": SHINGLE}),
    "loaf": (lambda c: [box(0, 0, 0, 10, 7, 5, c, 2.4)], {"": OCHRE}),
    "anvil": (lambda c: [box(0, 0, 0, 8, 8, 6, c, 1.5), box(1, 0, 6, 14, 7, 5, c, 1.5)], {"": IRON}),
    "fire": (lambda c: [box(0, 0, 0, 10, 10, 6, c, 3), box(0, 0, 5, 6, 6, 7, YELLOW, 2.6)], {"": FIRE}),
    "cauldron": (lambda c: [ball(0, 0, 0, 15, 15, 12, c), rod(0, 0, 10, 13, 2, c, 1), rod(0, 0, 10.5, 10, 2, BREW, 1)], {"": IRON}),
    # ---- the beach (kits 1 and 3) ---------------------------------------------------------
    "palm_trunk": (palm_trunk, {"": PALM_BARK}),                # stacked every 14
    "frond": (frond, dict(green=LEAF, dark=LEAF_DARK)),
    "frond_short": (frond_short, dict(green=LEAF, dark=LEAF_DARK)),
    "frond_short_diag": (frond_short_diag, dict(green=LEAF, dark=LEAF_DARK)),
    "frond_up": (frond_up, dict(green=LEAF, dark=LEAF_DARK)),
    "frond_up_diag": (frond_up_diag, dict(green=LEAF, dark=LEAF_DARK)),
    "frond_diag": (frond_diag, dict(green=LEAF, dark=LEAF_DARK)),
    "coconut": (lambda c: [ball(0, 0, 0, 11, 11, 11, c)], {"": COCONUT}),
    "coconut_half": (lambda c: [box(0, 0, 0, 12, 12, 6, c, 2.6), box(0, 0, 5, 8, 8, 2, WHITE, 1.2)], {"": COCONUT}),
    "driftwood": (lambda c: [box(0, 0, 0, 58, 14, 13, c, 5.5), box(29, 0, 2, 2, 10, 10, CUT, 1.4),
                             box(-10, 9, 5, 7, 14, 7, c, 2.8), box(12, -8, 6, 6, 10, 6, c, 2.5)], {"": DRIFT}),
    "beach_rock": (stone(46, 38, 26, 10), dict(grey=ROCK, sand=STONE_SAND)),
    "shell": (lambda c: [box(0, 0, 0, 9, 8, 4, c, 2), box(0, 0, 3, 6, 4, 2, WHITE, 1)], dict(pink=PINK, white=PLASTER)),
    "crab": (crab, {"": RED}),
    "gull": (gull, {"": WHITE}),
    "hull_mid": (hull_mid, dict(plank=PLANK, timber=TIMBER)),
    "hull_end": (hull_end, dict(plank=PLANK, timber=TIMBER)),
    "anchor": (anchor, {"": IRON}),
    "flag": (flag, dict(red=RED, blue=RUNE_BLUE)),
    "rope_coil": (rope_coil, {"": ROPE}),
    "cloth": (lambda c: [box(0, 0, 0, 14, 26, 3, c, 1.2)], dict(red=RED, white=WHITE)),
    "fish": (lambda c: [box(0, 0, 5, 4, 8, 16, c, 1.8), box(0, 0, 0, 3, 10, 6, c, 1.2)], {"": FISH}),
    "boat": (lambda c: [box(0, 0, 0, 44, 14, 8, c, 4), box(0, 0, 6, 36, 8, 2, CUT, 1),
                        box(21, 0, 4, 5, 5, 10, c, 2)], {"": SHINGLE}),
    # the open field
    "toadstool": (toadstool, dict(red=CAP, tan=OCHRE)),
    "grass_tuft": (grass_tuft, dict(green=GRASS_DEEP, light=ROSETTE, dry=THATCH)),
    "reed": (reed, {"": REED}),
    "puddle": (puddle, {"": BOG}),
    "log_long": (log_long, {"": BARK}),
    "root_plate": (root_plate, {"": BARK}),
    "turf_block": (leaf(26, 26, 26, 9), dict(turf=TURF, moss=MOSS)),   # a cell of a grassy mound
    "wheel": (wheel, {"": TIMBER}),
    "wheel_flat": (wheel_flat, {"": TIMBER}),
    "spear": (spear, {"": TIMBER}),
    "chest": (chest, {"": PLANK}),
    "coin": (lambda c: [box(0, 0, 0, 5, 5, 2, c, 1)], {"": YELLOW}),
    "clod": (lambda c: [box(0, 0, 0, 14, 12, 7, c, 3.4)], dict(earth=EARTH, dark=EARTH_DARK)),
    "totem": (totem, dict(timber=TIMBER, wood=WOOD, plank=PLANK)),
    "bucket": (bucket, {"": PLANK}),
    "sack": (sack, {"": PLASTER}),
    "well_water": (lambda c: [box(0, 0, 0, 30, 30, 3, c, 1)], {"": WELL_WATER}),
    "shovel": (lambda c: [box(0, 0, 0, 3, 11, 13, IRON, 1.2), box(0, 0, 12, 3, 3, 40, c, 1.2),
                          box(0, 0, 50, 3, 9, 3, c, 1.2)], {"": TIMBER}),
    # the bare ground
    "bone": (bone, {"": BONE}),
    "rib": (rib, {"": BONE}),
    "skull": (skull, {"": BONE}),
    "skull_horned": (skull_horned, {"": BONE}),
    "helmet": (helmet, dict(iron=IRON, rusted=RUSTED)),
    "sword": (sword, {"": STEEL}),
    "shield_flat": (shield_flat, dict(red=RED, white=WHITE)),
    "link": (link, dict(rusted=RUSTED, iron=IRON)),
    "link_up": (link_up, dict(rusted=RUSTED, iron=IRON)),
    "pickaxe": (pickaxe, {"": TIMBER}),
    "thistle": (thistle(44), {"": THISTLE}),
    "thistle_short": (thistle(30), {"": THISTLE}),
    "vein": (vein, dict(iron=STEEL, amber=AMBER)),
    "ore": (lambda c: [box(0, 0, 0, 8, 7, 5, ROCK_DARK, 2.4), box(1, 0, 3, 5, 4, 3, c, 1.4)], dict(iron=STEEL, amber=AMBER, copper=COPPER)),
    "flat_stone": (stone(32, 26, 8, 3.5), STONES),            # a cairn's slab
    "flat_stone_small": (stone(22, 18, 8, 3), STONES),
    "menhir": (menhir, dict(grey=ROCK, sand=STONE_SAND)),
    "ash": (ash, {"": ASH}),
    "pit": (pit, {"": PEAT}),
    "mouth": (lambda c: [box(0, 0, 0, 6, 30, 54, c, 2)], {"": SOOT}),   # the dark of a doorway
    # the animated entities (their flames, lanterns and particles are drawn by the game)
    "crossbow": (crossbow, {"timber": HANDLE, "steel": STEEL, "copper": COPPER}),
    "catapult": (catapult, {"timber": HANDLE, "steel": STEEL, "copper": COPPER}),
    "resin": (resin, {"": AMBER}),
    "post_tip": (post_tip, {"": CUT}),
    "stake": (stake, {"wood": CUT, "steel": STEEL, "copper": COPPER_BRIGHT}),
    "crystal": (crystal, {"": AMBER}),
    "mine_shell": (mine_shell, {"coconut": COCONUT, "iron": IRON, "copper": COPPER_BRIGHT}),
    "torch_cup": (torch_cup, {"": IRON}),
    "bowl": (bowl, {"": IRON}),
    "fire_bowl": (fire_bowl, {"timber": IRON, "steel": STEEL, "copper": COPPER}),
    "spire_head": (spire_head, {"timber": IRON, "steel": STEEL, "copper": COPPER_BRIGHT}),
    "rod": (lambda c: [box(0, 0, 0, 4, 4, 21, c, 1.4)], {"": IRON}),          # stacks every 21
    "candle": (candle(16), dict(wax=WAX, red=RED)),
    "candle_tall": (candle(25), dict(wax=WAX, red=RED)),
    "candle_short": (candle(10), dict(wax=WAX, red=RED)),
    "wax": (lambda c: [box(0, 0, 0, 12, 10, 2, c, 1)], {"": WAX}),
    "sinter": (sinter(30, 24, 8), dict(sinter=SINTER, grey=ROCK)),
    "sinter_small": (sinter(22, 18, 8), dict(sinter=SINTER, grey=ROCK)),
    "hot_pool": (lambda c: disc(26, 3, c, "xy", rows=6), {"": HOT_WATER}),
    "fish_flat": (fish_flat, {"": FISH}),
    # the waymarks beside the roads
    "arrow_board": (arrow_board(1), {"": PLANK}),
    "arrow_board_back": (arrow_board(-1), {"": PLANK}),
}


def moved(boxes, x, y, z):
    """The same boxes shifted by whole voxels: how a piece is placed when assembling."""
    x, y, z = round(x), round(y), round(z)
    return [dict(b, c=(b["c"][0] + x * SCALE, b["c"][1] + y * SCALE, b["c"][2] + z * SCALE)) for b in boxes]


def _reoriented(b, m, c):
    """A shape moved to `c` and, when it has its own axes (a turn, or a cylinder, which runs along
    its own x), with those axes carried by `m`: its half sizes stay its own."""
    if b.get("rot") or b.get("kind") == "cyl":
        return dict(b, c=c, rot=matmul(m, b.get("rot") or IDENTITY))
    return None


def turned(boxes):
    """The same boxes turned a quarter: what ran along x now runs along y."""
    swap = ((0, 1, 0), (1, 0, 0), (0, 0, 1))
    out = []
    for b in boxes:
        c = (b["c"][1], b["c"][0], b["c"][2])
        out.append(_reoriented(b, swap, c) or dict(b, c=c, h=(b["h"][1], b["h"][0], b["h"][2])))
    return out


def spun(boxes, quarters):
    """The same boxes spun a quarter turn at a time around z: +x goes to +y, then −x, then −y.
    Unlike `turned`, which swaps the axes (a mirror), this keeps a piece's handedness."""
    quarter = ((0, -1, 0), (1, 0, 0), (0, 0, 1))
    for _ in range(quarters % 4):
        boxes = [_reoriented(b, quarter, (-b["c"][1], b["c"][0], b["c"][2]))
                 or dict(b, c=(-b["c"][1], b["c"][0], b["c"][2]), h=(b["h"][1], b["h"][0], b["h"][2])) for b in boxes]
    return boxes


_PLACED = {}


@functools.lru_cache(maxsize=None)
def _collectable():
    """The pieces some item of items.json is made of: the ones a piece of an entity is collectable
    as by default."""
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "lib", "data", "items.json")
    with open(path) as source:
        return {name for item in json.load(source)["items"] for name in item.get("pieces", [])}


def piece(name, variant="", collect=None):
    """The boxes of a piece of the kit, in one of its colours. Each call is one instance, and its
    boxes carry that instance's number (`part`), so `parts_of` can tell the pieces an entity was
    assembled from once `moved`, `turned` and `spun` have put them in place. `collect` says whether
    the piece stays floating as an item to pick up when the entity is gathered (written to its
    `.parts.json`); by default it does when some item is made of that piece."""
    build, variants = PIECES[name]
    _PLACED[len(_PLACED) + 1] = (name, variant, collect)
    return [dict(b, part=len(_PLACED)) for b in build(variants[variant])]


def _voxels(value):
    """A length in skill units as voxels, to a tenth."""
    return round(value / SCALE * 10) / 10


def parts_of(boxes):
    """How an entity is built, from the boxes `piece`, `moved`, `turned` and `spun` put in place:
    its pieces in assembly order, each with its kit name and colour variant, the voxel where it
    stands (`at`: the middle of its footprint, on its lowest point) and its boxes around that
    point (centre `c`, half sizes `h` and corner radius `r`, in voxels, and `color`). Loose boxes the model drew
    without a piece each stand as a piece named `box`. Lengths are in voxels from the anchor
    tile's foot, the unit the models are measured in."""
    order, loose = [], 0
    groups = {}
    for b in boxes:
        key = b.get("part")
        if key is None:
            loose += 1
            key = -loose
        if key not in groups:
            groups[key] = []
            order.append(key)
        groups[key].append(b)
    parts = []
    for key in order:
        group = groups[key]
        lo = [min(b["c"][a] - b["h"][a] for b in group) for a in range(3)]
        hi = [max(b["c"][a] + b["h"][a] for b in group) for a in range(2)]
        at = ((lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, lo[2])
        name, variant, collect = _PLACED[key] if key > 0 else ("box", "", None)
        parts.append(dict(
            piece=name, variant=variant, collect=(name in _collectable()) if collect is None else collect, at=[_voxels(v) for v in at],
            boxes=[_shape_entry(b, at) for b in group]))
    return parts


def _shape_entry(b, at):
    """One shape of a part as parts.json keeps it: centre from the part's origin, half sizes and edge
    radius in voxels, colour, and its kind and turn when it has them."""
    entry = dict(c=[_voxels(b["c"][a] - at[a]) for a in range(3)], h=[_voxels(b["h"][a]) for a in range(3)],
                 r=_voxels(b["r"]), color=b["color"].lstrip("#"))
    if b.get("kind"):
        entry["kind"] = b["kind"]
    for key in ("rot", "shear"):
        if b.get(key):
            entry[key] = [[round(v, 4) for v in row] for row in b[key]]
    if b.get("crisp"):
        entry["crisp"] = True
    if b.get("body"):       # the rounded solid it is cut from, in its own frame: a curved brick stays curved
        body = b["body"]
        entry["body"] = dict(c=[round(v / SCALE, 3) for v in body["c"]], h=[round(v / SCALE, 3) for v in body["h"]],
                             ex=list(body["ex"]), ey=body["ey"], ez=body["ez"], **({"keep": True} if body.get("keep") else {}),
                             **({"plane": list(body["plane"])} if body.get("plane") else {}))
    return entry


def tile_volume(tiles):
    """((x0, y0, z0), size) in voxels of a footprint; the anchor tile is centred on (0, 0)."""
    nx, ny, nz = tiles
    return (-64, -64, 0), (128 * nx, 128 * ny, 85 * nz)


def main():
    import clay
    from iso_assets import blender
    out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "lib", "assets", "prefabs")
    meshes = {name + ("_" + variant if variant else ""): clay.mesh_of(build(color))
              for name, (build, variants) in PIECES.items() for variant, color in variants.items()}
    blender.export(meshes, out, clay.Clay())
    print(f"{len(meshes)} pieces → {os.path.relpath(out)}")



if __name__ == "__main__":
    main()
