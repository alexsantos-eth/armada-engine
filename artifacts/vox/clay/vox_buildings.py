#!/usr/bin/env python3
# vox_buildings.py — the game's built entities (standing stones, houses, buildings) assembled
# from the stone and construction pieces of vox_prefabs.py (kits 2 and 3).
#
#   python3 vox_buildings.py                    → parts.json and data.json of every model, in its
#                                                 asset's folder (asset_tree.py)
#   python3 vox_buildings.py --render           → …and each one rendered onto its asset
#   python3 vox_buildings.py --render smithy    only those
#
# Same rules as vox_models.py: positions in voxels, the anchor tile's foot at (0, 0, 0), x down-
# right and y down-left on screen, so the faces the sprite shows are +x (lit) and +y (shaded).
#
# A building is written once with its ridge along x, around (0, 0), and `along` lays it on its
# tiles for either axis. No entity brings its own ground (a slab, a deck, a bed of gravel): it
# stands straight on the terrain's. Walls and roofs sit on the 28-voxel module:
#   walls(nu, nv, …)    the perimeter of an nu × nv rectangle of wall or stone cells
#   gable(nu, nv, …)    a pitched roof over it: each course steps 14 in and 12 up
#   pyramid(sizes, …)   square courses, one per entry of `sizes` (cells per side)
#   face_x / face_y     a door, window, shield or rune pressed onto a +x or a +y face
import sys

from vox_models import M, put, run
import math

from vox_prefabs import (COPPER, CUT, GLASS, LEAF, LEAF_DARK, PINK, ROCK_DARK, ROPE, STONE_SAND, THISTLE_HEAD,
                         WOOD, YELLOW, arc)
from vox_prefabs import AMBER, COPPER_BRIGHT, FIRE, IRON, PLANK, shard, stick, rod, SOOT, TIMBER, WELL_WATER, ball, bent, blob, box, disc, rot_z, matmul, moved, piece, posed, rot_x, rot_y, ship, spun, turned


def cells(n):
    """Centres of n cells of the module, around 0."""
    return [(i - (n - 1) / 2) * M for i in range(n)]


def walls(nu, nv, z, levels, variant, name="wall_block", rise=M, skip=()):
    """The perimeter of an nu × nv rectangle of cells, `levels` courses up from z.
    skip: (i, j) cells left open on every course (a doorway, an open front)."""
    out = []
    for k in range(levels):
        for i, x in enumerate(cells(nu)):
            for j, y in enumerate(cells(nv)):
                edge = i in (0, nu - 1) or j in (0, nv - 1)
                if edge and (i, j) not in skip:
                    out += put(name, x, y, z + k * rise, variant)
    return out


def gable(nu, nv, z, variant, fill=None, ridge="timber", stripes=None):
    """A pitched roof over nu × nv cells, ridge along x, eaves 14 past the walls on every side.
    fill: the wall variant closing the two gable ends (None leaves them open).
    stripes: a second variant alternating with the first along the ridge (an awning)."""
    out, half = [], nv * M / 2
    if fill:
        for k in range(nv):
            for x in (cells(nu)[0], cells(nu)[-1]):
                for y in cells(nv - k):
                    out += put("wall_half", x, y, z + 4 + 12 * k, fill)
    for k in range(nv + 1):
        offset = half + 1 - 14 * k
        for i, x in enumerate(cells(nu + 1)):
            colour = stripes if stripes and i % 2 else variant
            for y in ([offset, -offset] if offset > 7 else [0]):
                out += put("roof_block", x, y, z + 12 * k, colour)
    if ridge:
        for x in cells(nu + 1):
            out += put("ridge", x, 0, z + 12 * (nv + 1), ridge)
    return out


def gable_top(nv, z):
    """Height of the ridge of a gable over nv cells started at z."""
    return z + 12 * (nv + 1) + 6


def pyramid(sizes, z, variant, name="roof_block", rise=12):
    """Square courses stacked from z, `sizes` cells per side from the bottom up. Only the rim of
    a course shows unless the next one is two or more cells smaller, so each is laid whole."""
    out = []
    for k, n in enumerate(sizes):
        for x in cells(n):
            for y in cells(n):
                out += put(name, x, y, z + k * rise, variant)
    return out


def face_x(name, x, y, z, variant=""):
    """A piece pressed onto a +x face whose plane is at x."""
    return put(name, x, y, z, variant)


def face_y(name, x, y, z, variant=""):
    """The same piece on a +y face whose plane is at y."""
    return put(name, x, y, z, variant, turn=True)


def side(n):
    """Where the outer face of n cells is, from their centre."""
    return n * M / 2 - 1


def stack(name, x, y, z, count, variant, rise):
    return [b for k in range(count) for b in put(name, x, y, z + k * rise, variant)]


def along(boxes, axis, tiles=2):
    """Lay a building written along x on a `tiles`-long footprint along x or y."""
    centre = (tiles - 1) * 64
    return moved(boxes, centre, 0, 0) if axis == "x" else moved(turned(boxes), 0, centre, 0)


def strake(points, h, t, color, r=1.4):
    """One plank bent through `points` (voxels): rounded boards `h` high and `t` thick laid along
    each stretch, turned to follow it and running into the next, so a hull's side curves."""
    out = []
    for k in range(len(points) - 1):
        a, b = points[k], points[k + 1]
        dx, dy, dz = (b[i] - a[i] for i in range(3))
        length = math.sqrt(dx * dx + dy * dy + dz * dz) * 1.12 + h * 0.4
        turn = matmul(rot_z(math.atan2(dy, dx)), rot_y(-math.atan2(dz, math.hypot(dx, dy))))
        mid = tuple((a[i] + b[i]) / 2 for i in range(3))
        out += posed([box(0, 0, -h / 2, length, t, h, color, r)], turn, *mid)
    return out


def hull(length, width, courses, color, rail=TIMBER, gap=None, steps=7):
    """A clinker-built hull along x, `length` and `width` across at the gunwale (voxels): a keel
    plank lying on the sand and `courses` strakes, each wider and higher than the one below and
    sweeping up toward the pointed bow and stern, the top one dark. `gap` = (side, u0, u1) leaves
    the planks out of that stretch of one side (-1 or 1; u from -1 at the stern to 1 at the bow)."""
    def plan(j):
        f = (j + 1) / courses
        return length / 2 * (0.7 + 0.3 * f), width / 2 * (0.5 + 0.5 * f), f
    L0, W0, _ = plan(0)
    # The floor and keel: as wide as the lowest strake, so the sides stand on it, and planks
    # laid inside each course, so no gap opens between a side and the bottom.
    out = [blob(0, 0, 4, L0 * 1.6, W0 * 2.1, 12, color)]
    for j in range(1, courses - 1):
        L, W, _ = plan(j)
        out.append(blob(0, 0, 4 + j * 5, L * 1.55, W * 1.75, 6, color))
    for j in range(courses):
        L, W, f = plan(j)
        z = 2 + j * 5
        for side in (-1, 1):
            pts = []
            for k in range(steps + 1):
                u = -1 + 2 * k / steps
                if gap and side == gap[0] and gap[1] < u < gap[2] and j < courses - 1:
                    if len(pts) > 1:
                        out += strake(pts, 8, 5.2, color)
                    pts = []
                    continue
                pts.append((L * u, side * W * (1 - u * u), z + 8 + 7 * f * u * u))
            if len(pts) > 1:
                out += strake(pts, 8, 5.2, rail if j == courses - 1 else color)
    return out


def stone_ring(radius, z, count, variant_of, size=(18, 13, 12), offset=0.0):
    """A course of `count` stones set round a circle, each turned to follow it: a well's kerb."""
    out = []
    for k in range(count):
        a = 2 * math.pi * (k + offset) / count
        stone = piece("stone_half", variant_of(k))
        stone = [dict(b, h=(size[0] / 2 * 4, size[1] / 2 * 4, size[2] / 2 * 4), c=(0, 0, size[2] / 2 * 4),
                      r=min(b["r"], 3.4 * 4)) for b in stone]
        out += posed(stone, rot_z(a + math.pi / 2), radius * math.cos(a), radius * math.sin(a), z)
    return out


# ------------------------------------------------------------------------- standing stones

def runestone():
    """runestone: one stone with blue runes, a small stone and pebbles."""
    return (put("standing_stone", -8, -10, 0, "grey") + face_x("rune", 3, -10, 31, "blue")
            + face_x("rune", 3, -10, 13, "blue")
            + put("standing_stone_small", 24, 18, 0, "grey") + face_x("rune", 32, 18, 9, "red")
            + put("rock_s", -28, 12, 0) + put("pebble_l", 22, -26, 0) + put("pebble_m", -4, 30, 0)
            + put("moss_patch", 6, 12, 0))


def runestone_tall():
    """runestone_tall: a tall mossy stone with cyan runes, rocks at its foot."""
    return (put("standing_stone_tall", -6, -6, 0, "grey")
            + face_x("rune", 6, -6, 53, "cyan") + face_x("rune", 6, -6, 35, "cyan")
            + face_x("rune", 6, -6, 17, "cyan")
            + put("moss_patch", -6, 3, 45) + put("moss_patch", -8, -6, 78)
            + put("rock_l", 20, 24, 0) + put("rock_s", -30, 16, 0) + put("pebble_l", 26, -24, 0))


def runestone_pair():
    """runestone_pair: a tall grey stone and a shorter pale one, both with red runes."""
    return (put("standing_stone_tall", -14, -12, 0, "grey")
            + face_x("rune", -2, -12, 53, "red") + face_x("rune", -2, -12, 33, "red")
            + put("standing_stone", 20, 14, 0, "sand")
            + face_x("rune", 31, 14, 31, "red") + face_x("rune", 31, 14, 11, "red")
            + put("moss_patch", -4, 6, 0) + put("rock_s", -26, 26, 0) + put("pebble_m", 28, -22, 0))


def runestone_circle():
    """runestone_circle: four stones in a ring, a low altar stone in the middle."""
    out = put("standing_stone", -38, -38, 0, "grey") + put("moss_patch", -38, -36, 54)
    out += put("standing_stone_small", 38, -36, 0, "grey") + face_x("rune", 46, -36, 9, "red")
    out += put("standing_stone_small", -36, 38, 0, "sand") + face_x("rune", -28, 38, 9, "red")
    out += put("standing_stone", 38, 38, 0, "sand") + face_x("rune", 49, 38, 27, "red")
    out += put("moss_patch", 38, 40, 54)
    return out + put("stone_small", 0, 0, 0, "sand") + put("rune_flat", 0, 0, 13, "red")


def runestone_fallen():
    """runestone_fallen: the broken foot of a stone still standing, the rest lying in front
    with its runes up, moss over both."""
    return (put("standing_stone_small", -16, -20, 0, "sand") + put("moss_patch", -16, -19, 30)
            + put("stone_small", 8, -24, 0, "sand")
            + put("stone_lying", 2, 14, 0, "sand") + put("rune_flat", -10, 14, 9, "blue")
            + put("rune_flat", 10, 14, 9, "blue") + put("moss_patch", 22, 16, 10)
            + put("rock_s", -30, -2, 0) + put("pebble_l", 30, -12, 0) + put("moss_patch", -6, 32, 0))


# --------------------------------------------------------------------------------- houses

def hut_moss():
    """hut_moss: dark plank walls under a turf roof, door in the lit gable, dragon heads."""
    top = 56
    return (walls(3, 3, 0, 2, "timber") + gable(3, 3, top - 4, "turf", fill="timber")
            + face_x("door", side(3), 0, 0) + face_x("shield", side(3), 0, 38, "red")
            + face_y("window", -14, side(3), 24, "lit")
            + put("dragon", 46, 0, gable_top(3, top - 4) - 4, "timber")
            + put("barrel", 50, 30, 0))


def hut_thatch():
    """hut_thatch: a pale stone round-house under a stepped thatch cap."""
    return (walls(3, 3, 0, 1, "sand", name="stone_block") + walls(3, 3, 28, 1, "sand", name="stone_half")
            + pyramid([4, 4, 3, 3, 2, 2, 1], 36, "thatch")
            + put("stone_small", 0, 0, 120, "sand")
            + face_x("door", side(3), 0, 0) + face_y("window", 0, side(3), 14, "dark")
            + put("crate", 52, 32, 0) + put("leaf_tuft", -30, 52, 0, "green"))


def cottage_tile():
    """cottage_tile: plaster over a stone footing, timber corners, a tile roof and a chimney."""
    top = 12 + 56
    out = walls(3, 3, 0, 1, "grey", name="stone_half") + walls(3, 3, 12, 2, "plaster")
    for x, y in ((41, 41), (41, -41), (-41, 41)):
        out += stack("trunk_thin", x, y, 12, 2, "timber", M)
    out += gable(3, 3, top - 4, "tile", fill="plaster")
    out += stack("stone_small", -28, -22, top + 20, 3, "grey", 14)
    out += face_x("door", side(3), 0, 12) + face_y("window", -14, side(3), 34, "lit")
    return out + face_x("window", side(3), 0, top + 8, "lit")


def house_thatch():
    """house_thatch: plank walls on a grey footing under a deep thatch gable, a woodpile at
    the lit gable beside the door."""
    top = 12 + 56
    out = walls(3, 3, 0, 1, "grey", name="stone_half") + walls(3, 3, 12, 2, "plank")
    out += gable(3, 3, top - 4, "thatch", fill="plank")
    out += face_x("door", side(3), -8, 12) + face_y("window", 0, side(3), 34, "lit")
    out += put("firewood", 52, 30, 0, turn=True) + put("firewood", 52, 30, 12, turn=True)
    return out + put("leaf_tuft", -24, 54, 0, "green")


def house_stone():
    """house_stone: two courses of grey masonry, timber gable ends under a turf
    roof, a stone chimney at the back and a barrel by the door."""
    top = 2 * M
    out = walls(3, 3, 0, 2, "grey", name="stone_block")
    out += gable(3, 3, top - 4, "turf", fill="timber")
    out += stack("stone_small", -28, -30, top + 16, 4, "dark", 14)
    out += face_x("door", side(3), 0, 0) + face_y("window", -14, side(3), 26, "dark")
    out += put("moss_patch", 30, 42, 52) + put("moss_patch", -42, 20, 26)
    return out + put("barrel", 52, 32, 0) + put("rock_s", 50, -36, 0)


def house_annex():
    """house_annex: a plaster house two cells deep pushed to the back, a plank lean-to under
    its own lower shingle roof along the shaded side, a lit window in the lean-to."""
    body = walls(3, 2, 0, 1, "grey", name="stone_half") + walls(3, 2, 12, 2, "plaster")
    body += gable(3, 2, 64, "shingle", fill="plaster")
    body += face_x("door", side(3), 0, 12) + face_x("window", side(3), 0, 78, "lit")
    out = moved(body, 0, -14, 0)
    for x in (-28, 0):                                      # the lean-to: two cells along y = +28
        out += put("wall_block", x, 28, 0, "plank") + put("wall_half", x, 28, 28, "plank")
    for x in (-42, -14, 14):                                # its roof steps down toward +y
        out += put("roof_block", x, 28, 40, "shingle") + put("roof_block", x, 42, 28, "shingle")
    out += face_y("window", -14, 41, 10, "lit") + face_x("door", 13, 28, 0)
    return out + put("crate", 30, 32, 0) + put("crate", 30, 32, 12)


def house_twowood():
    """house_twowood: a course of pale plank under a course of dark timber, timber posts at the
    seen corners, a red-brown shingle gable closed in plank and a shield over the door."""
    top = 2 * M
    out = walls(3, 3, 0, 1, "plank") + walls(3, 3, M, 1, "timber")
    for x, y in ((41, 41), (41, -41), (-41, 41)):
        out += stack("trunk_thin", x, y, 0, 2, "timber", M)
    out += gable(3, 3, top - 4, "dark", fill="plank", ridge="plank")
    out += face_x("door", side(3), 0, 0) + face_x("shield", side(3), 0, 40, "white")
    out += face_y("window", 0, side(3), 30, "lit")
    out += put("dragon", 46, 0, gable_top(3, top - 4) - 4, "plank")
    return out + put("barrel", 52, -30, 0)


def hedge_row(x0, y0, x1, y1, skip=()):
    """A hedge of leaf blocks from (x0, y0) to (x1, y1) along one axis, a berry here and there;
    `skip` lists the (x, y) spots left open (a gate)."""
    out, n = [], 0
    count = round(max(abs(x1 - x0), abs(y1 - y0)) / 24) + 1
    for k in range(count):
        t = k / max(count - 1, 1)
        x, y = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
        if any(abs(x - sx) < 20 and abs(y - sy) < 20 for sx, sy in skip):
            continue
        out += put("leaf_block", x, y, 0, "green" if k % 3 else "dark")
        if k % 2 == 0:
            out += put("leaf_tuft", x, y, 26, "green")
        if k % 3 == 1:
            out += put("fruit", x + 12, y + 6, 18) + put("fruit", x + 6, y + 13, 8)
    return out


def fence_row(x0, y0, x1, y1, gap=34):
    """A rail fence from (x0, y0) to (x1, y1): posts every `gap` voxels and two rails between."""
    out = []
    along_x = abs(x1 - x0) >= abs(y1 - y0)
    count = round(max(abs(x1 - x0), abs(y1 - y0)) / gap)
    for k in range(count + 1):
        t = k / count
        x, y = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
        out += put("trunk_thin", x, y, 0, "timber")
        if k < count:
            rx, ry = x + (x1 - x0) / count / 2, y + (y1 - y0) / count / 2
            for z in (8, 19):
                out += put("branch_long", rx, ry, z, "brown", turn=not along_x)
    return out


def garden_fence(axis):
    """garden_fence: one column of rail fence, posts and two rails, along `axis` ("x" or "y"), to
    close the plot of a house; it stands on the foot of the column, so a row of them reads as one."""
    return fence_row(-56, 0, 56, 0, 37.4) if axis == "x" else fence_row(0, -56, 0, 56, 37.4)


def house_garden():
    """house_garden: a plaster cottage under a thatch gable on the back tile of a 2 x 2 plot, its
    door on the lit gable, a path of flat stones through the garden to a gap in the berry hedge
    along the front, a rail fence down the shaded side, and sunflowers and wildflowers between."""
    top = 12 + 56
    cottage = walls(4, 4, 0, 1, "grey", name="stone_half") + walls(4, 4, 12, 2, "plaster")
    for x, y in ((55, 55), (55, -55), (-55, 55), (-55, -55)):
        cottage += stack("trunk_thin", x, y, 12, 2, "timber", M)
    cottage += gable(4, 4, top - 4, "thatch", fill="plaster")
    cottage += face_x("door", side(4), 8, 12) + face_y("window", -20, side(4), 34, "lit")
    cottage += face_x("window", side(4), -34, 40, "lit")
    cottage += stack("stone_small", -30, -34, top + 16, 3, "grey", 14)
    out = moved(cottage, 8, 8, 0)
    gate = [(176, 4)]
    out += hedge_row(176, -46, 176, 176, skip=gate)             # the front, along y
    out += fence_row(-50, 180, 150, 180)                          # the shaded side, along x
    for x, y in ((78, 6), (104, 2), (130, 6), (156, 2)):          # the path to the gate
        out += put("flat_stone_small", x, y, 0, "sand")
    for x, y in ((100, 46), (132, 58), (160, 40), (96, 150), (62, 162), (128, 156), (150, 118),
                 (112, 118), (150, 90), (30, 150)):
        out += put("sunflower", x, y, 0)
    for k, (x, y) in enumerate(((78, 100), (130, 136), (150, 140), (166, 100), (40, 120), (78, 140),
                                (120, 80), (166, 70), (60, 100), (110, 170), (90, 120), (140, 104),
                                (166, 150), (46, 100), (100, 90), (160, 20), (90, 28), (124, 26))):
        out += (put("flower_big", x, y, 0, ("red", "white", "yellow", "pink")[k % 4]) if k % 2 == 0
                else put("wildflower", x, y, 0, "red" if k % 4 == 1 else "white"))
    out += hedge_row(-44, 90, 44, 90)                              # a berry hedge along the cottage
    out += put("barrel", 70, 120, 0) + put("leaf_tuft", 70, 120, 14, "green")
    out += put("crate", 60, -48, 0) + put("firewood", 86, -44, 0, turn=True)
    return out


def garden_beds(rows, x0=96, x1=164, y0=40, y1=150):
    """Rows of one flower each between the path and the shaded side: `rows` is a list of the
    (piece, variant) every row repeats, laid along y from y0 to y1 and spread along x."""
    out = []
    for r, (name, variant) in enumerate(rows):
        x = x0 + (x1 - x0) * r / max(len(rows) - 1, 1)
        for k in range(5):
            out += put(name, x, y0 + (y1 - y0) * k / 4 + (8 if r % 2 else 0), 0, variant)
    return out


def house_garden_stone():
    """house_garden_stone: a masonry cottage under a turf gable with a stone chimney, a rail fence
    along the front with a gate, and rows of flowers in beds behind a berry hedge on the shaded
    side."""
    top = 2 * M
    cottage = walls(4, 4, 0, 2, "grey", name="stone_block")
    cottage += gable(4, 4, top - 4, "turf", fill="timber")
    cottage += stack("stone_small", -30, -34, top + 16, 4, "dark", 14)
    cottage += face_x("door", side(4), 8, 0) + face_y("window", -20, side(4), 26, "dark")
    cottage += face_x("window", side(4), -34, 30, "dark")
    cottage += put("moss_patch", 40, side(4) + 2, 30) + put("moss_patch", -46, 20, 26)
    out = moved(cottage, 8, 8, 0)
    out += fence_row(176, -46, 176, 4) + fence_row(176, 60, 176, 176)   # the front, a gate at y 4..60
    out += hedge_row(-50, 166, 150, 166)                                  # the shaded side
    for x, y in ((78, 30), (104, 32), (130, 30), (156, 30)):               # the path to the gate
        out += put("flat_stone_small", x, y, 0, "sand")
    out += garden_beds([("flower_big", "red"), ("wildflower", "white"), ("flower_big", "yellow"),
                        ("wildflower", "red"), ("flower_big", "pink")], 96, 160, 70, 156)
    out += put("bucket", 40, 150, 0) + put("barrel", 70, 150, 0) + put("leaf_tuft", 70, 150, 14, "green")
    out += put("sunflower", 150, 56, 0) + put("sunflower", 120, 60, 0)
    return out + put("firewood", 86, -44, 0, turn=True) + put("crate", 60, -48, 0)


def house_garden_wood():
    """house_garden_wood: a two-tone timber house under a dark shingle gable, a shield over its
    door, a berry hedge round the front and the shaded side with a gate, sunflowers and bushes
    with fruit in the yard and a woodpile at the back."""
    top = 2 * M
    cottage = walls(4, 4, 0, 1, "plank") + walls(4, 4, M, 1, "timber")
    for x, y in ((55, 55), (55, -55), (-55, 55), (-55, -55)):
        cottage += stack("trunk_thin", x, y, 0, 2, "timber", M)
    cottage += gable(4, 4, top - 4, "dark", fill="plank", ridge="plank")
    cottage += face_x("door", side(4), 8, 0) + face_x("shield", side(4), 8, 40, "white")
    cottage += face_y("window", -20, side(4), 30, "lit") + face_x("window", side(4), -40, 30, "lit")
    cottage += put("dragon", 62, 0, gable_top(4, top - 4) - 4, "plank")
    out = moved(cottage, 8, 8, 0)
    out += hedge_row(176, -46, 176, 176, skip=[(176, 8)])                 # the front, a gate at y 8
    out += hedge_row(-50, 166, 150, 166, skip=[(30, 166)])                # the shaded side
    for x, y in ((78, 8), (104, 4), (130, 8), (156, 4)):
        out += put("flat_stone_small", x, y, 0, "sand")
    for x, y in ((100, 70), (130, 56), (160, 90), (100, 150), (150, 150), (60, 150), (150, 40)):
        out += put("sunflower", x, y, 0)
    for k, (x, y) in enumerate(((120, 130), (84, 90), (150, 120), (70, 130), (130, 90))):
        out += put("leaf_block", x, y, 0, "green" if k % 2 else "dark") + put("fruit", x + 8, y + 6, 20)
    for k, (x, y) in enumerate(((60, 80), (96, 120), (160, 64), (40, 110), (110, 56), (150, 100))):
        out += put("flower_big", x, y, 0, ("red", "white", "yellow", "pink")[k % 4])
    out += put("firewood", 86, -44, 0, turn=True) + put("firewood", 86, -44, 12, turn=True)
    return out + put("barrel", 40, 150, 0) + put("crate", 60, -48, 0)


# The ship's origin is not its middle: these move the tipped ship's plan (tail to nose, wing to wing)
# onto the middle of its 2x2 footprint, (64, 64).
SHIP_CENTRE_X, SHIP_CENTRE_Y = 16.4, 0.8


def crashed_ship():
    """crashed_ship: the player's red-and-cream ship (vox_prefabs.ship, piece by piece: hull, canopy, fin,
    wings and tyre engines), tipped nose down. Gathering it blows the whole ship apart into its
    pieces; the wings (ailerons) and the tyre engines (thrusters) are the ones the player keeps."""
    return posed(ship(), matmul(rot_y(0.08), rot_x(0.04)), 64 + SHIP_CENTRE_X, 64 + SHIP_CENTRE_Y, -3)


SHIP_LIFT = 24           # how high the mended ship stands on its blocks


def mended_ship(level, bare=False):
    """ship_<level>: the player's ship set level on four blocks, lived in. Level 1 has a lantern, a crate and a
    barrel by the door; 2 carries a crossbow on its near wing; 3 stands on runed stone, with a flag and amber
    grown by its nose. `bare`, as in dart_tower."""
    x, y = 64 + SHIP_CENTRE_X, 64 + SHIP_CENTRE_Y
    out = posed(ship(), rot_z(0), x, y, SHIP_LIFT)
    stone = "grey" if level < 3 else "dark"
    for u in (-30, 22):
        for v in (-16, 16):
            out += put("stone_block", 64 + u, 64 + v, 0, stone)
    out += put("crate", 112, 22, 0) + put("barrel", 92, 14, 0)
    out += stack("trunk_thin", 44, 122, 0, 2, "timber", M) + put("torch_cup", 44, 122, 2 * M)
    place = (64 + 4, 64 + 46, SHIP_LIFT + 42)
    if level > 1:
        out += put("stone_small", place[0], place[1], SHIP_LIFT + 28, "dark")
    if level > 2:
        out += face_y("rune", 64 + 22, 64 + 30, 6, "cyan") + face_y("rune", 64 - 30, 64 + 30, 6, "cyan")
        out += stack("rod", 20, 64, SHIP_LIFT + 60, 3, "", 14) + put("flag", 22, 64, SHIP_LIFT + 86, "red")
        for u, v, turn in ((112, 100, 45), (100, 116, 90), (122, 84, 0)):
            out += shard(u, v, 0, 26, 11, AMBER, 16, turn)
    if bare:
        return out, place
    return out + put("crossbow", *place, METALS[level - 1]) if level > 1 else out


# ------------------------------------------------------------------------------ buildings

def healer_hut():
    """healer_hut: a stone round-house under a tall turf cone, a cauldron by the door."""
    return (walls(3, 3, 0, 2, "grey", name="stone_block")
            + pyramid([4, 4, 3, 3, 2, 2, 1, 1], 52, "turf")
            + put("trunk_thin", 0, 0, 140, "brown")
            + face_x("door", side(3), 0, 0) + face_y("window", 0, side(3), 26, "lit")
            + put("cauldron", 54, 34, 0) + put("leaf_tuft", 30, 54, 0, "dark"))


def smithy():
    """smithy: an open shed on four posts, with the forge, its chimney, the
    anvil and a barrel."""
    out = []
    for x in (-40, 40):
        for y in (-40, 40):
            out += stack("trunk_thin", x, y, 0, 2, "timber", M)
    out += gable(3, 3, 56, "shingle")
    out += put("stone_block", -28, -28, 0, "dark") + put("stone_block", 0, -28, 0, "dark")
    out += put("fire", 0, -28, 26) + stack("stone_small", -28, -28, 26, 6, "grey", 14)
    out += put("anvil", 16, 14, 0) + put("barrel", -26, 34, 0) + put("crate", 34, -8, 0)
    return out


def sawmill():
    """sawmill: an open shed on tall posts under a tile roof, a plank bench with a log laid for the
    saw at the front, a stack of cut firewood beside it and stumps and a crate by the posts."""
    out = []
    for x in (-40, 40):
        for y in (-40, 40):
            out += stack("trunk_thin", x, y, 0, 3, "timber", M)
    out += gable(3, 3, 84, "tile")
    out += put("wall_half", 30, -14, 0, "plank") + put("wall_half", 30, 14, 0, "plank")
    out += put("log", 30, -14, 12) + put("log", 30, 14, 12) + put("log", 30, 0, 24)
    out += stack("firewood", -20, -34, 0, 5, "", 12) + stack("firewood", 10, -36, 0, 4, "", 12)
    out += put("stump", 52, 36, 0) + put("stump", 36, 46, 0) + put("crate", -34, 30, 0)
    return out + put("leaf_tuft", 54, -34, 0, "green")


def net_loft():
    """net_loft: a thatched drying shed on tall posts: a lattice of pale cord hangs at the front like
    a net, with rope coils, a barrel and a stranded fish below."""
    out = []
    for x in (-40, 40):
        for y in (-40, 40):
            out += stack("trunk_thin", x, y, 0, 3, "timber", M)
    out += gable(3, 3, 84, "thatch", ridge="plank")
    for y in (-30, -10, 10, 30):                       # the net: strands down along z ...
        out += stack("trunk_thin", 38, y, 8, 2, "birch", M)
    for z in (14, 34, 54):                             # ... and across along y
        out += [b for y in (-20, 0, 20) for b in put("branch", 38, y, z, "birch", turn=True)]
    out += put("rope_coil", 24, 36, 0) + put("rope_coil", 24, 36, 4) + put("barrel", -30, -30, 0)
    return out + put("fish", 18, -34, 0) + put("crate", -30, 32, 0) + put("boat", -10, 0, 0)


BRICK, BRICK_DARK, INGOT, INGOT_LIGHT = "#c0593d", "#a5472f", "#767d90", "#959cae"


def lumber_yard():
    """lumber_yard: a shed open to the front under a roof that falls to one side, two piles of sawn boards on
    bearers before it, round logs waiting their turn and a two-man saw on a stump."""
    out = []
    for y in (-42, 42):
        out += stack("trunk_thin", -44, y, 0, 4, "timber", M) + stack("trunk_thin", 0, y, 0, 3, "timber", M)
    for k, x in enumerate((-50, -26, -2)):
        for y in cells(4):
            out += put("roof_block", x, y, 104 - 9 * k, "shingle")
    for y in cells(3):                                  # the back wall of planks
        out += put("wall_block", -40, y, 0, "plank") + put("wall_block", -40, y, M, "plank")
    for x0, courses in ((34, 6), (-8, 9)):              # the boards, crossed by bearers every third course
        z = 0
        for k in range(courses):
            if k % 3 == 0:
                out += [box(x0, y, z, 30, 5, 4, TIMBER, 1) for y in (-26, 14)]
                z += 4
            out += [box(x0 + dx, -6 + (k * 5) % 4, z, 9, 66, 5, (WOOD, CUT)[(k + j) % 2], 1.2)
                    for j, dx in enumerate((-10, 0, 10))]
            z += 5
    out += put("log", 18, 44, 0, turn=False) + put("log", 18, 56, 0) + put("log", 18, 50, 10)
    return out + put("stump", 54, 44, 0) + put("leaf_tuft", 54, -46, 0, "green")


def quarry_yard():
    """quarry_yard: a stonecutters' yard: squared blocks piled at the back, a timber crane swinging one more on
    its rope, a pallet of red bricks in front, a pickaxe and a cart wheel."""
    out = []
    for x, y, tall in ((-38, -38, 3), (-10, -38, 2), (-38, -10, 2), (18, -38, 1)):
        for k in range(tall):
            out += put("stone_block", x, y, k * M, ("grey", "sand", "dark")[(k + x // 28 + y // 28) % 3])
    out += put("stone_half", 18, -38, M, "sand")
    mast = (-12, -12)                                   # the crane: a braced mast, its boom and the load
    out += [stick((*mast, 0), (*mast, 104), 9, TIMBER, 2), stick((-12, -12, 66), (-12, 14, 96), 5, TIMBER, 1.4),
            stick((-12, -34, 96), (-12, 44, 106), 7, TIMBER, 2), stick((-12, 38, 104), (-12, 38, 60), 2, ROPE, 0.8),
            ball(-12, 38, 100, 9, 9, 9, IRON), box(-12, -32, 84, 14, 14, 14, IRON, 3)]
    out += [box(-12, 38, 38, 22, 22, 22, STONE_SAND, 3), box(-12, 38, 37.4, 24, 5, 23.4, ROPE, 1), box(-12, 38, 37.4, 5, 24, 23.4, ROPE, 1)]
    for x in (28, 48):                                  # the pallet and its bricks, joints staggered
        out += [box(x, -10, 0, 5, 40, 4, TIMBER, 1)]
    for k in range(4):
        for j in range(3):
            out += [box(38 + dx, -23 + j * 13 + (k % 2) * 2, 4 + k * 8, 13, 12, 7.4, (BRICK, BRICK_DARK)[(j + k + (dx > 0)) % 2], 1.6)
                    for dx in (-7, 7)]
    out += put("wheel", 14, 44, 0) + put("pebble_l", 38, 34, 0) + put("pebble_m", 54, 46, 0)
    return out + put("rock_s", -46, 14, 0)


def herb_bundle(x, y, z, bloom, facing):
    """A bunch of herbs hung head down from a cord at height z: stalks bound at the top, blooms below."""
    out = [stick((x, y, z), (x, y, z - 8), 1.6, ROPE, 0.6), rod(x, y, z - 13, 6.5, 4, ROPE, 1.2)]
    for k, lean in enumerate((-7, 0, 7)):
        foot = (x, y + lean, z - 30 + abs(lean) * 0.5) if facing == "x" else (x + lean, y, z - 30 + abs(lean) * 0.5)
        out += [stick((x, y, z - 11), foot, 3, (LEAF_DARK, LEAF, LEAF_DARK)[k], 1), ball(*foot[:2], foot[2] - 6, 9, 9, 9, bloom)]
    return out


def herbalist():
    """herbalist: a stall under a pointed turf roof, bunches of herbs drying head down from its two front
    eaves, a counter with mushrooms and jars, and sunflowers beside it."""
    out = []
    for x in (-38, 38):
        for y in (-38, 38):
            out += stack("trunk_thin", x, y, 0, 3, "birch", M)
    out += pyramid([4, 3, 2, 1], 84, "turf")
    out += put("trunk_thin", 0, 0, 132, "birch")
    for y in cells(2):
        out += put("wall_half", 20, y, 0, "plank") + put("wall_half", 20, y, 12, "timber")
    out += put("toadstool", 22, -20, 24, "red") + put("mushroom", 24, -4, 24)
    for y, color in ((8, GLASS), (20, AMBER)):          # the jars, each under its cork
        out += [rod(22, y, 24, 10, 12, color, 2.4), rod(22, y, 36, 6, 4, CUT, 1.2)]
    for along_eave, color in ((-24, THISTLE_HEAD), (0, YELLOW), (24, PINK)):
        out += herb_bundle(44, along_eave, 84, color, "x")
    for along_eave, color in ((-22, PINK), (4, THISTLE_HEAD)):
        out += herb_bundle(along_eave, 44, 84, color, "y")
    out += put("sack", -18, 26, 0) + put("crate", -34, -4, 0) + put("cauldron", 52, 20, 0)
    return out + put("sunflower", 50, -46, 0) + put("sunflower", -46, 50, 0) + put("wildflower", 8, 56, 0, "white")


def foundry():
    """foundry: a great stone furnace, its arched mouth full of fire and a runnel of molten metal to the mould, a
    square chimney of dark stone rimmed in copper, and iron bars stacked by its side."""
    out = []
    for z, name in ((0, "grey"), (M, "dark")):
        for x in cells(3):
            for y in cells(3):
                if x > 0 and y == 0 and z == 0:
                    continue                            # the mouth
                out += put("stone_block", x - 14, y - 8, z, name)
    for x in cells(2):
        for y in cells(2):
            out += put("stone_block", x - 18, y - 12, 2 * M, "grey")
    for k in range(2):
        out += put("stone_block", -22, -16, (3 + k) * M, "dark")
    out += [box(-22, -16, 5 * M, 31, 31, 7, COPPER, 3), box(-22, -16, 5 * M + 4.4, 18, 18, 4, SOOT, 1.4)]
    out += put("fire", 12, -8, 0) + [box(6, -8, 0, 20, 27, 26, SOOT, 3), ball(18, -8, 0, 13, 20, 20, FIRE), ball(23, -8, 0, 8, 12, 13, YELLOW)]
    out += arc((28, -8, 14), 16, 0, 180, 7, 7, 7, ROCK_DARK, plane="yz")
    out += [box(40, -8, 0, 26, 12, 6, IRON, 2), box(40, -8, 3, 22, 7, 4, FIRE, 1.4), box(53, -8, 3, 9, 7, 4, YELLOW, 1.4)]
    for k in range(3):                                  # the bars, one course across the other
        for j in range(4 - k):
            out += [box(8 + j * 11 + k * 5.5, 48, k * 8, 9.6, 24, 7.6, (INGOT, INGOT_LIGHT)[(j + k) % 2], 2)]
    return out + put("anvil", 50, -42, 0) + put("barrel", -36, 48, 0) + put("bucket", 52, 26, 0)


def market_stall():
    """market_stall: a flat striped awning resting on four posts, a counter with produce."""
    out = []
    for x in (-40, 40):
        for y in (-36, 36):
            out += stack("trunk_thin", x, y, 0, 2, "timber", M)
    for i, x in enumerate(cells(4)):
        for y in cells(4):
            out += put("roof_block", x, y, 2 * M, "red" if i % 2 == 0 else "white")
    out += put("wall_half", -14, 30, 0, "plank") + put("wall_half", 14, 30, 0, "plank")
    out += put("loaf", -18, 30, 12) + put("fruit", -4, 26, 12) + put("fruit", 4, 33, 12)
    out += put("leaf_tuft", 18, 30, 12, "green")
    return out + put("barrel", 12, -14, 0) + put("crate", -18, -16, 0) + put("crate", 36, 4, 0)


def stone_shrine():
    """stone_shrine: a stepped pyramid of red stone, runes on its courses, a fire on top."""
    out = pyramid([4, 3, 2], 0, "clay", name="stone_block", rise=M)
    out += put("stone_small", 0, 0, 84, "clay") + put("fire", 0, 0, 98)
    for y in (-28, 0, 28):
        out += face_x("rune", side(4), y + 14, 8, "dark")
    for x in (-28, 0, 28):
        out += face_y("rune", x - 14, side(4), 8, "dark")
    out += face_x("rune", side(3), 0, 36, "dark") + face_y("rune", 0, side(3), 36, "dark")
    out += put("moss_patch", 44, -30, 26) + put("moss_patch", -30, 30, 54) + put("moss_patch", -40, 44, 26)
    return out


def watchtower():
    """watchtower: a stone shaft, a plank gallery jutting out on top and a turf-roofed lookout."""
    deck = 5 * M
    out = walls(2, 2, 0, 5, "grey", name="stone_block")
    out += pyramid([4], deck, "plank", name="wall_half")
    out += walls(4, 4, deck + 12, 1, "timber", name="wall_half", skip={(3, 1), (3, 2), (1, 3), (2, 3)})
    out += walls(2, 2, deck + 12, 1, "plank") + gable(2, 2, deck + 36, "turf", fill="plank")
    out += face_x("door", side(2), 0, 0) + face_x("window", side(2), 0, 76, "dark")
    out += face_y("window", 0, side(2), 98, "dark") + face_y("banner", 14, side(4) + 1, deck - 20)
    return out


def stave_temple():
    """stave_temple: three dark timber storeys, each under its own shingle skirt, and a spire."""
    out = walls(3, 3, 0, 2, "timber") + pyramid([4, 3], 56, "dark")
    out += walls(2, 2, 80, 1, "timber") + pyramid([3, 2], 108, "dark")
    out += put("wall_block", 0, 0, 132, "timber") + pyramid([2, 1], 160, "dark")
    out += stack("trunk_thin", 0, 0, 184, 2, "timber", M)
    out += put("dragon", 34, 0, 132, "plank") + face_x("door", side(3), 0, 0)
    out += face_y("window", 0, side(3), 26, "lit") + face_x("shield", side(2), 0, 88, "red")
    return out + put("moss_patch", -30, 40, 68) + put("moss_patch", 20, -20, 120)


def mead_hall(axis):
    """mead_hall: a long timber hall on a stone footing, shingle roof, a row of shields down
    the long side, the door in the gable and a dragon head at the ridge."""
    nu, nv, top = 7, 3, 12 + 56
    out = walls(nu, nv, 0, 1, "grey", name="stone_half") + walls(nu, nv, 12, 2, "timber")
    out += gable(nu, nv, top - 4, "shingle", fill="timber", ridge="plank")
    out += face_x("door", side(nu), 0, 12) + face_x("shield", side(nu), 0, top + 6, "red")
    for n, x in enumerate(cells(nu)[1:-1]):
        out += face_y("shield", x, side(nv), 34, "red" if n % 2 == 0 else "white")
    out += put("dragon", side(nu) + 14, 0, gable_top(nv, top - 4) - 6, "plank")
    return along(out, axis)


def boathouse(axis):
    """boathouse: a plank shed under turf, its lit gable open, a boat half out of it and a
    barrel by the wall."""
    nu, nv, top = 6, 3, 56
    out = walls(nu, nv, 0, 2, "plank", skip={(nu - 1, 1)})
    out += gable(nu, nv, top - 4, "turf", fill="timber")
    out += put("boat", side(nu) - 8, 0, 0) + put("barrel", side(nu) + 8, 34, 0)
    for n, x in enumerate(cells(nu)[1:-1:2]):
        out += face_y("window", x, side(nv), 26, "dark")
    return along(out, axis)


# ------------------------------------------------------------------------------- the beach

def wreck(axis):
    """wreck: a longship run aground: the clinker hull with its dragon prow, the mast snapped
    short and the striped sail fallen on the sand beside it, a shield and a barrel washed up. Two tiles along `axis`."""
    out = hull(196, 60, 4, PLANK)
    out += put("dragon", 100, 0, 44, "timber")
    out += stack("trunk", -6, 0, 8, 2, "brown", M)        # the mast, snapped at two lengths
    for n in range(7):                                    # the striped sail, fallen on the lit side
        out += put("cloth", -42 + 14 * n, 46, 0, "red" if n % 2 == 0 else "white")
    for x in (-56, -28, 56):                              # shields on the shaded side, off the gap
        out += face_y("shield", x, round(30 * (1 - (x / 98) ** 2)) + 2, 16, "red" if x != -28 else "white")
    out += put("barrel", 50, -46, 0) + put("rope_coil", -50, -46, 0)
    return along(out, axis)


def rowboat():
    """rowboat: a small clinker-built boat pulled up on the sand: a pointed hull of curved planks
    sweeping up to its stem posts, its two oars across the gunwales, a crate and a rope beside it."""
    out = moved(hull(84, 46, 3, PLANK), 0, -8, 0)
    out += put("branch", 6, -8, 24, "timber", turn=True) + put("branch", -14, -8, 24, "timber", turn=True)
    return out + put("crate", -30, 40, 0) + put("rope_coil", 30, 36, 0)


def anchor_rest():
    """anchor: a great iron anchor stood on its crown, its rope coiled at the foot, a stone."""
    return (put("anchor", -8, -8, 0) + put("rope_coil", 22, 20, 0) + put("rope_coil", 22, 20, 4)
            + put("stone_small", -30, 22, 0, "grey") + put("pebble_m", 26, -24, 0))


def flag_post():
    """flag_post: a tall pole with a red striped flag, a dragon at the top and a cairn at its foot."""
    out = stack("trunk_thin", -6, -6, 0, 5, "timber", M)
    out += face_x("flag", -1, -6, 100, "red") + put("dragon", -6, -6, 140, "timber")
    out += face_x("shield", -1, -6, 30, "white")
    return (out + put("stone_small", -26, 8, 0, "grey") + put("stone_small", 12, -22, 0, "sand")
            + put("stone_small", -12, 14, 0, "grey") + put("pebble_l", 20, 18, 0))


def signpost(toward):
    """signpost_<px|mx|py|my>: a timber post with a plank board near its head and an arrow cut in
    it pointing along the road (+x, -x, +y or -y): grass and a stone at its foot. The board is on
    the +x face for an arrow along y, and on the +y face for one along x."""
    out = stack("trunk_thin", -6, -6, 0, 3, "timber", M)
    forward = toward in ("py", "px")
    name = "arrow_board" if forward else "arrow_board_back"
    if toward in ("py", "my"):
        out += put(name, -1, -6, 58)
    else:
        out += put(name, -6, -1, 58, turn=True)
    out += put("stone_small", 14, 12, 0, "grey") + put("grass_tuft", -26, 14, 0, "green")
    return out + put("pebble_m", 20, -22, 0)


def fish_rack():
    """fish_rack: a drying rack of stockfish: two posts, a long bar along y and the fish hanging,
    with a barrel at its foot."""
    out = stack("trunk_thin", 0, -40, 0, 2, "timber", M) + stack("trunk_thin", 0, 40, 0, 2, "timber", M)
    out += [b for y in (-27, 0, 27) for b in put("branch", 0, y, 56, "brown", turn=True)]
    out += [b for y in (-24, -12, 0, 12, 24) for b in put("fish", 0, y, 40)]
    return out + put("barrel", 30, 28, 0) + put("fish", 24, -30, 0)


def gull_post():
    """gull_post: two mooring posts, a rope round the tall one and a gull standing on it."""
    out = stack("trunk", -8, -8, 0, 2, "brown", M) + put("trunk", 22, 14, 0, "brown")
    out += put("rope_coil", -8, -8, 36) + put("gull", -8, -8, 56)
    return out + put("pebble_l", 30, -20, 0) + put("shell", -28, 26, 0, "white")


def campfire():
    """campfire: a ring of stones round a bed of coals, three logs crossed over it. The flames
    and the smoke are drawn by the game, so the model keeps the fire itself low and dark."""
    out = []
    for n, (x, y) in enumerate(((30, 0), (21, 21), (0, 30), (-21, 21), (-30, 0), (-21, -21), (0, -30), (21, -21))):
        out += put("stone_small", x, y, 0, "dark" if n % 3 == 1 else "grey")
    out += put("fire", 6, 0, 0) + put("fire", -8, 6, 0)
    out += put("firewood", -2, -15, 0) + put("firewood", -2, 15, 0) + put("firewood", -12, 0, 12, turn=True)
    return out + put("pebble_m", 38, -22, 0) + put("pebble_s", -34, -26, 0)


# ------------------------------------------------------------- what the player raises against the raids

# What the machine of a tower is made of at each level.
METALS = ("timber", "steel", "copper")


def dart_tower(level, bare=False):
    """dart_tower_<level>: a crossbow on a timber deck. Level 1 stands on four posts; 2 on a course of
    stone, with shields and steel arms; 3 on two courses, copper arms, spears and a red banner. `bare`,
    only the tower and where its machine stands (vox_turrets.py)."""
    out, foot = [], (0, M, 2 * M)[level - 1]
    if foot:
        out += walls(2, 2, 0, level - 1, "grey", name="stone_block")
    posts = 2 if level == 1 else 1
    for x, y in ((-20, -20), (20, -20), (-20, 20), (20, 20)):
        out += stack("trunk_thin", x, y, foot, posts, "timber", M)
    deck = foot + posts * M
    if level == 1:
        out += put("branch_long", 20, 0, 20, "timber", turn=True) + put("branch_long", 0, 20, 34, "timber")
    out += pyramid([2], deck, "plank", name="wall_half")
    if level > 1:
        out += face_x("shield", 27, -14, foot - 22, "red") + face_y("shield", 14, 27, foot - 22, "white")
    if level == 3:
        out += [b for y in (-22, 22) for b in put("trunk_thin", -22, y, deck + 12, "timber")]
        out += face_y("banner", -14, side(2) + 1, deck - 8)
    return (out, (-4, 0, deck + 12)) if bare else out + put("crossbow", -4, 0, deck + 12, METALS[level - 1])


def boulder_tower(level, bare=False):
    """boulder_tower_<level>: a catapult on a stout tower of stone. Each level adds a course or a better
    stone: grey, then banded in dark, then red with runes and iron. `bare`, as in dart_tower."""
    courses, stone = ((2, "grey"), (3, "grey"), (3, "dark"))[level - 1]
    out = []
    for k in range(courses):
        out += walls(2, 2, k * M, 1, "dark" if level == 2 and k == 1 else stone, name="stone_block")
    top = courses * M
    out += pyramid([2], top, "timber" if level == 3 else "plank", name="wall_half")
    out += put("rock_s", 38, -14, 0) + put("pebble_l", -14, 40, 0)
    if level > 1:
        out += face_x("shield", side(2), -14, 6, "red") + face_y("window", 0, side(2), 32, "dark")
    if level == 3:
        out += face_x("rune", side(2), 0, 36, "red") + face_x("rune", side(2), 0, 64, "red")
        out += [b for y in (-24, 24) for b in put("stone_small", 24, y, top + 12, "dark")]
    return (out, (-2, 0, top + 12)) if bare else out + put("catapult", -2, 0, top + 12, METALS[level - 1])


def resin_totem(level):
    """resin_totem_<level>: carved faces stacked as high as the level goes, amber resin running down them
    and pooled round the foot."""
    faces = level + 1
    out = [b for k in range(faces) for b in put("totem", -4, -4, k * M, ("wood", "plank")[k % 2])]
    for k in range(faces):
        out += put("resin", 7, 5 if k % 2 else -7, k * M + 2, "") if k == faces - 1 else []
        out += put("resin", -4 + (6 if k % 2 else -5), 7, k * M, "", turn=True)
    top = faces * M
    out += put("branch", -4, 20, top - 16, "brown", turn=True) + put("branch", -4, -28, top - 16, "brown", turn=True)
    out += put("leaf_tuft", -4, -4, top, "green") + put("ore", -4, -4, top + 9, "amber")
    if level > 1:
        out += put("leaf_tuft", -4, 34, top - 12, "dark") + put("leaf_tuft", -4, -42, top - 12, "dark")
    if level == 3:
        out += put("skull", 22, -26, 0) + put("ore", -28, 26, 0, "amber")
    return out + put("ore", 26, 16, 0, "amber") + put("ore", -26, -24, 0, "amber")


def barricade(level):
    """barricade_<level>: a square of logs bristling with stakes on every side. Level 2 sits on a course of
    stone and has steel points; 3 adds shields, a horned skull and copper points."""
    foot = 14 if level > 1 else 0
    out = pyramid([2], 0, "grey" if level == 2 else "dark", name="stone_half") if foot else []
    for z, turn in ((foot, False), (foot + 9, True)):
        for s in (-16, 16):
            out += (put("branch_long", s, 0, z, "timber", turn=True) if turn else put("branch_long", 0, s, z, "timber"))
    point = ("wood", "steel", "copper")[level - 1]
    sides = ((22, 0, 0), (0, 22, 90), (-22, 0, 180), (0, -22, 270))
    for x, y, turn in sides:
        for s in (-12, 12):
            dx, dy = (0, s) if x else (s, 0)
            out += posed(piece("stake", point), rot_z(math.radians(turn)), x + dx, y + dy, foot + 6)
    out += stack("trunk_thin", 0, 0, foot + 8, 1, "timber", M)
    if level > 1:
        out += face_x("shield", 25, 0, foot + 2, "red")
    if level == 3:
        out += face_y("shield", 0, 25, foot + 2, "white") + put("skull_horned", 0, 0, foot + 34)
    return out


# Where the coals of a flame tower lie, whatever its level: the game lights them there (`PYRE_BOWL` in
# lib/src/effects/emitters.rs), and the crystal of a spire (`SPIRE_CRYSTAL`).
PYRE_Z = 72
SPIRE_Z = 68


# The four ways a fence joins its neighbours, a bit each, on the model's plane (engine +x is model -y, +y is -x):
# `JOINS` of iso::combat::fences lists the same sides as the engine sees them.
JOINS = ((1, 0), (0, 1), (-1, 0), (0, -1))


def fence_arm(level, dx, dy):
    """What a fence puts from its middle to the edge of its cell towards (dx, dy)."""
    turn = dy != 0
    if level == 2:
        out = []
        for z, name in ((0, "stone_block"), (M, "stone_half")):
            out += put(name, 26 * dx, 26 * dy, z, "grey" if z else "dark", turn=turn)
            out += put(name, 51 * dx, 51 * dy, z, "dark" if z else "grey", turn=turn)
        return out
    out = stack("trunk_thin", 42 * dx, 42 * dy, 0, 2, "timber", M)
    for at in (22, 44):
        for z in (8, 24, 40):
            out += put("branch_long", at * dx, at * dy, z, "brown", turn=turn)
    return out


def fence(level, joins=0):
    """fence_<level>, fence_<level>_<joins>: a post of the player's fence and an arm to each side it joins:
    rails between posts at level 1, a low stone wall at 2."""
    if level == 2:
        out = stack("stone_block", 0, 0, 0, 2, "dark", M) + put("stone_small", 0, 0, 2 * M, "grey")
    else:
        out = stack("trunk_thin", 0, 0, 0, 2, "timber", M) + put("post_tip", 0, 0, 2 * M - 1)
    for bit, (dx, dy) in enumerate(JOINS):
        if joins >> bit & 1:
            out += fence_arm(level, dx, dy)
    return out


def fence_gate(level, axis, open_=False):
    """gate_<level>_<axis>[_open]: the way through a fence that runs along `axis`: two tall posts under a
    beam and two leaves of rails, shut across the way or swung back beside it."""
    out = []
    for s in (-1, 1):
        if level == 2:
            out += stack("stone_block", 50 * s, 0, 0, 3, "dark", M)
        else:
            out += stack("trunk_thin", 50 * s, 0, 0, 3, "timber", M)
        for z in (8, 24, 40):
            if open_:
                out += put("branch_long", 40 * s, 20, z, "brown", turn=True)
            else:
                out += put("branch_long", 23 * s, 0, z, "brown")
        edge = (40 * s, 37) if open_ else (5 * s, 0)
        out += stack("trunk_thin", *edge, 4, 2, "brown", M - 4)
    for x in (-36, 0, 36):
        out += put("branch_long", x, 0, 3 * M, "timber")
    out += face_y("shield", 0, 5, 3 * M - 10, "red" if level == 1 else "white")
    return along(out, axis, 1)


def flame_tower(level, bare=False):
    """flame_tower_<level>: a bowl of coals held high. Level 1 on a tripod of posts; 2 on a pillar of stone
    with iron spouts; 3 on dark stone cut with red runes, copper spikes round its bowl."""
    out = []
    if level == 1:
        out += pyramid([2], 0, "grey", name="stone_half")
        for x, y in ((-14, -14), (14, -14), (-14, 14), (14, 14)):
            out += stack("trunk_thin", x, y, 14, 2, "timber", M)
        out += put("branch_long", 0, 14, 38, "timber") + put("branch_long", 14, 0, 38, "timber", turn=True)
    else:
        stone = "grey" if level == 2 else "dark"
        out += pyramid([2], 0, stone, name="stone_half")
        out += put("stone_block", 0, 0, 14, stone) + put("stone_block", 0, 0, 42, stone)
        for x, y in ((-20, -20), (20, -20), (-20, 20), (20, 20)):
            out += put("stone_small", x, y, 14, "dark")
    if level == 2:
        out += face_x("rune", 14, 0, 24, "red") + face_y("rune", 0, 14, 24, "red")
    if level == 3:
        out += face_x("rune", 14, 0, 20, "red") + face_y("rune", 0, 14, 20, "red")
        out += face_x("rune", 14, 0, 46, "red") + face_y("rune", 0, 14, 46, "red")
        for turn in (45, 135, 225, 315):
            reach = rot_z(math.radians(turn))
            out += posed(piece("stake", "copper"), reach, *(22 * reach[i][0] for i in (0, 1)), 46)
    out += put("ash", 30, 22, 0)
    return (out, (0, 0, PYRE_Z - 2)) if bare else out + put("fire_bowl", 0, 0, PYRE_Z - 2, METALS[level - 1])


def amber_spire(level, bare=False):
    """amber_spire_<level>: a pillar of dark stone with a cluster of amber held in iron claws. Each level cuts
    more runes on it and grows more amber round its foot; 3 has copper claws."""
    out = pyramid([2], 0, "grey", name="stone_half") + stack("stone_block", 0, 0, 14, 2, "dark", M)
    out += face_x("rune", 14, 0, 48, "cyan") + face_y("rune", 0, 14, 48, "cyan")
    if level > 1:
        out += face_x("rune", 14, 0, 20, "cyan") + face_y("rune", 0, 14, 20, "cyan")
    for x, y in ((24, 20), (-22, 24), (22, -24))[:level]:
        out += put("ore", x, y, 14, "amber")
    if level == 3:
        out += shard(22, -22, 13, 32, 11, AMBER, 12, -45) + shard(-22, 22, 13, 32, 11, AMBER, 12, 135)
    return (out, (0, 0, SPIRE_Z)) if bare else out + put("spire_head", 0, 0, SPIRE_Z, METALS[level - 1])


def mine(level):
    """mine_<level>: a horned shell lying on the ground, wedged with stones. Level 2 is of iron, with embers
    round it; 3 is of copper, with amber teeth between them."""
    out = put("mine_shell", 0, 0, 0, ("coconut", "iron", "copper")[level - 1])
    out += put("pebble_m", 30, -14, 0) + put("pebble_s", -16, 32, 0) + put("pebble_s", -34, -8, 0)
    if level > 1:
        for x, y in ((26, 12), (-8, 28), (-28, 8), (8, -28)):
            out += put("stone_small", x, y, 0, "dark") + [ball(x + 2, y + 2, 9, 9, 9, 6, FIRE)]
    if level == 3:
        for x, y, turn in ((22, 24, 45), (-24, 24, 135), (24, -24, -45)):
            out += shard(x, y, 0, 25, 9, AMBER, 24, turn)
    return out


def camp(level):
    """camp_<level>: the helpers' round hut, sand stone under a stepped thatch cap. Each level leaves outside
    the trade of who moves in: a basket of coconuts, a cauldron, an anvil; 3 has a tile cap and a flag."""
    cap = ("thatch", "turf", "tile")[level - 1]
    out = walls(2, 2, 0, 1, "sand", name="stone_block") + walls(2, 2, 28, 1, "sand", name="stone_half")
    out += pyramid([3, 3, 2, 2, 1], 38, cap) + put("stone_small", 0, 0, 98, "sand")
    out += face_x("door", side(2), 0, 0) + face_y("window", 0, side(2), 12, "lit")
    out += put("bucket", -14, 42, 0) + put("coconut", -17, 40, 11) + put("coconut", -11, 44, 11) + put("coconut", -14, 42, 16)
    if level > 1:
        out += put("cauldron", 46, 26, 0)
    if level > 2:
        out += put("anvil", 18, 44, 0) + stack("rod", 0, 0, 108, 2, "", 14) + put("flag", 2, 0, 118, "red")
    return out


def beacon():
    """beacon_1: the camp's light, an iron bowl of coals on a plinth cut with blue runes. The coals are
    where the brazier's are, so the game lights it alike."""
    out = pyramid([2], 0, "grey", name="stone_half")
    out += put("stone_block", -4, -4, 14, "sand")
    out += face_x("rune", 9, -4, 20, "cyan") + face_y("rune", -4, 9, 20, "cyan")
    for x, y in ((-20, -20), (18, -20), (-20, 18), (18, 18)):
        out += put("stone_small", x, y, 12, "dark")
    return out + put("bowl", -4, -4, 42)


# ------------------------------------------------------------- ruins and relics of the field

def burial_mound(axis):
    """burial_mound: a long grassy barrow closing in course by course, a runestone on its crown
    and a timber door between two stone posts in its lit end. Two tiles along `axis`."""
    out = []
    for k, (nu, nv) in enumerate(((7, 3), (5, 2), (3, 1), (1, 1))):
        for i, x in enumerate(cells(nu)):
            for j, y in enumerate(cells(nv)):
                out += put("turf_block", x, y, k * M, "moss" if (i + j + k) % 4 == 3 else "turf")
    out += put("standing_stone", 0, 0, 4 * M, "grey") + face_x("rune", 11, 0, 4 * M + 26, "red")
    out += face_x("door", side(7), 0, 0)
    for y in (-19, 19):
        out += stack("stone_small", 104, y, 0, 3, "grey", 14)
    out += put("stone_lying", 104, 0, 42, "grey", turn=True)
    out += put("flower_big", -56, 42, 0, "white") + put("flower_big", 30, 44, 0, "yellow")
    return along(out + put("grass_tuft", 70, 44, 0, "dry") + put("rock_s", -104, -30, 0), axis)


def collapsed_wall():
    """collapsed_wall: what is left of a stone wall, stepping down course by course, its fallen
    blocks lying in front of it and moss over the stones."""
    out = put("stone_block", -22, -28, 0, "grey") + put("stone_block", -22, 0, 0, "dark")
    out += put("stone_block", -22, 28, 0, "grey") + put("stone_block", -22, -28, M, "grey")
    out += put("stone_block", -22, 0, M, "grey") + put("stone_block", -22, -28, 2 * M, "dark")
    out += put("moss_patch", -22, -27, 3 * M - 2) + put("moss_patch", -21, 1, 2 * M) + put("moss_patch", -21, 29, M)
    out += put("stone_block", 16, 18, 0, "grey") + put("stone_half", 22, -20, 0, "dark")
    out += put("stone_small", 42, 2, 0, "grey") + put("stone_small", 4, 44, 0, "dark")
    return out + put("moss_patch", 16, 19, 26) + put("grass_tuft", -44, 44, 0, "green") + put("pebble_l", 40, 36, 0)


def old_well():
    """old_well: a round kerb of mossy stone, two courses set round the dark water, two posts
    carrying the winding beam with its rope, and the bucket left on the rim."""
    shade = lambda k: ("grey", "dark")[k % 2]
    out = stone_ring(31, 0, 12, shade) + stone_ring(31, 12, 12, lambda k: shade(k + 1), offset=0.5)
    out += disc(52, 4, WELL_WATER, "xy", z0=18)
    out += put("moss_patch", 24, 22, 24) + put("moss_patch", -26, 20, 24)
    for y in (-42, 42):
        out += stack("trunk_thin", 0, y, 0, 2, "timber", M)
    out += put("branch_long", 0, -22, 56, "timber", turn=True) + put("branch_long", 0, 22, 56, "timber", turn=True)
    out += put("rope_coil", 0, 0, 54) + put("bucket", 30, 28, 24)
    return out + put("grass_tuft", 44, -40, 0, "green") + put("grass_tuft", -44, 44, 0, "dry")


def shield_grave():
    """shield_grave: a warrior's grave: a cairn of stones, a spear stuck in the ground behind it
    and a red shield leant against its lit side, a white flower left in front."""
    out = [b for x, y, v in ((-18, -14, "grey"), (8, -14, "dark"), (-18, 12, "dark"), (8, 12, "grey"))
           for b in put("stone_half", x, y, 0, v)]
    out += put("stone_small", -12, -8, 12, "grey") + put("stone_small", 4, -6, 12, "dark")
    out += put("stone_small", -10, 8, 12, "dark") + put("stone_small", 2, 8, 12, "grey")
    out += put("stone_small", -4, 0, 26, "grey") + put("moss_patch", -4, 0, 40)
    out += face_x("shield", 22, 0, 12, "red") + put("spear", -34, -30, 0)
    out += put("wildflower", 34, 26, 0, "white") + put("grass_tuft", -38, 36, 0, "green")
    return out + put("grass_tuft", 38, -34, 0, "dry") + put("pebble_m", 16, 42, 0)


def abandoned_cart(axis):
    """abandoned_cart: a cart left in the field: a plank bed on one axle, the near wheel still on,
    the other lying in the grass, its shafts dropped to the ground and sacks and a barrel still
    aboard. Written along x and laid on two tiles along `axis`."""
    out = [box(0, y, 16, 110, 13.6, 11, PLANK, 3) for y in (-20.4, -6.8, 6.8, 20.4)]      # the bed's boards
    out += [box(x, 0, 8, 10, 56, 9, TIMBER, 3) for x in (-40, 40)]                       # the cross beams under it
    out += [rod(-14, 4, 9, 7, 64, TIMBER, 2.4, "y")]                                     # the axle, out to the wheel
    out += [b for x in cells(4) for y in (-25, 25) for b in put("branch", x, y, 26, "timber")]
    out += put("branch", -60, 0, 28, "timber", turn=True)
    out += put("wheel", -14, 38, 0) + put("stone_small", -14, -34, 0, "grey") + put("stone_small", 48, 0, 0, "grey")
    out += put("branch_long", 80, -18, 0, "timber") + put("branch_long", 80, 18, 0, "timber")
    out += put("sack", -32, 0, 28) + put("sack", -8, -10, 28) + put("barrel", 22, 8, 28)
    out += put("wheel_flat", -84, 40, 0) + put("crate", -106, -28, 0) + put("sack", 104, 40, 0)
    return along(out + put("grass_tuft", 104, -30, 0, "green") + put("grass_tuft", -104, 12, 0, "dry"), axis)


def buried_chest():
    """buried_chest: a chest half dug out of the ground, clods of earth round it, gold coins
    spilled on the lit side and the shovel left stuck in the spoil."""
    out = put("chest", -6, -6, 0)
    for x, y, v in ((15, -6, "earth"), (-27, -6, "dark"), (-6, 11, "earth"), (-6, -23, "dark"),
                    (12, 10, "dark"), (-24, 10, "earth"), (12, -22, "earth"), (-24, -22, "earth")):
        out += put("clod", x, y, 0, v)
    out += put("clod", -36, -34, 0, "earth") + put("clod", -26, -42, 0, "dark") + put("shovel", -36, -34, 7)
    out += put("coin", 26, 14, 0) + put("coin", 32, 4, 0) + put("coin", 16, 12, 7) + put("coin", 22, 26, 0)
    return out + put("grass_tuft", 34, -30, 0, "green") + put("pebble_l", -34, 26, 0)


def totem_stub():
    """totem_stub: a weathered totem pole: three carved faces stacked, wings jutting out under
    the top one and a dragon head crowning it, stones and grass at its foot."""
    out = put("totem", -6, -6, 0, "wood") + put("totem", -6, -6, M, "plank") + put("totem", -6, -6, 2 * M, "wood")
    out += put("branch", -6, -26, 70, "timber", turn=True) + put("branch", -6, 14, 70, "timber", turn=True)
    out += put("dragon", -6, -6, 3 * M, "timber") + put("moss_patch", -6, -6, 3 * M - 2)
    out += put("stone_small", 18, 18, 0, "grey") + put("rock_s", -30, 20, 0)
    return out + put("grass_tuft", 22, -24, 0, "dry") + put("grass_tuft", -28, -30, 0, "green")


# ---------------------------------------------------------- stones and relics of the bare ground

def ore_vein(variant):
    """ore_vein: a knot of bedrock breaking through the bare ground, streaks of ore (iron or amber)
    in its lit faces and a few loose nuggets broken off at its foot."""
    out = put("stone_block", -14, -14, 0, "grey") + put("stone_block", 14, -14, 0, "dark")
    out += put("stone_block", -14, 14, 0, "dark") + put("stone_half", 14, 14, 0, "grey")
    out += put("stone_block", -12, -12, M, "grey") + put("stone_small", 12, -14, M, "dark")
    out += face_x("vein", 27, -14, 5, variant) + face_x("vein", 3, -12, M + 5, variant)
    out += face_y("vein", -14, 27, 4, variant) + put("ore", 14, 14, 12, variant)
    out += put("ore", 38, 30, 0, variant) + put("ore", 30, 42, 0, variant) + put("pebble_l", 42, -28, 0)
    return out + put("rock_s", -38, 38, 0) + put("pebble_s", 38, 8, 0)


def cairn():
    """cairn: a waymark of flat stones stacked four high, each turned against the one under it,
    a rounded stone on top and pebbles round its foot."""
    out = put("flat_stone", -6, -6, 0, "grey") + put("flat_stone", -4, -8, 9, "dark", turn=True)
    out += put("flat_stone_small", -7, -5, 18, "grey") + put("flat_stone_small", -5, -7, 27, "sand", turn=True)
    out += put("stone_small", -6, -6, 36, "grey") + put("moss_patch", -9, -4, 9 + 8)
    out += put("pebble_l", 26, 18, 0) + put("pebble_m", 14, 30, 0) + put("pebble_s", 30, -14, 0)
    return out + put("rock_s", -32, 28, 0) + put("pebble_m", -34, -30, 0)


def menhir():
    """menhir: a lone standing stone of rough granite about two blocks high, lichen on its lit
    face and stones at its foot."""
    out = put("menhir", -6, -4, 0, "grey")
    out += put("moss_patch", 11, -6, 30) + put("moss_patch", 5, 7, 84)
    out += face_x("rune", 11, 2, 60, "dark")
    return out + put("rock_s", 26, 22, 0) + put("pebble_l", -30, 28, 0) + put("pebble_m", 30, -26, 0)


def barrow_entrance(axis):
    """barrow_entrance: a low earthen barrow with the stone doorway of its passage in the lit end:
    two posts, a lintel across them and the dark mouth between. Two tiles along `axis`."""
    out = []
    for k, (nu, nv) in enumerate(((7, 3), (5, 2), (3, 1))):
        for i, x in enumerate(cells(nu)):
            for j, y in enumerate(cells(nv)):
                if k == 0 and i == nu - 1:
                    continue
                out += put("turf_block", x, y, k * M, "moss" if (i + j + k) % 4 == 3 else "turf")
    for y in (-28, 28):
        out += stack("stone_block", 84, y, 0, 2, "dark", M)
    out += put("stone_lying", 84, 0, 2 * M, "grey", turn=True)
    out += put("mouth", 74, 0, 0) + put("pit", 92, 0, 0)
    out += put("moss_patch", 84, -28, 2 * M + 10) + face_x("rune", 97, 28, 22, "red")
    out += put("stone_small", 110, -40, 0, "grey") + put("pebble_l", 112, 30, 0)
    return along(out + put("rock_s", -100, 36, 0) + put("pebble_m", -60, -48, 0), axis)


def ruined_forge():
    """ruined_forge: a smithy's stone hearth fallen in: three blocks of its bed and a stub of the
    chimney still standing, cold ash and charcoal on it and spilled round, the fourth block and
    the anvil lying in the dirt."""
    out = put("stone_block", -20, -20, 0, "grey") + put("stone_block", 8, -20, 0, "dark")
    out += put("stone_block", -20, 8, 0, "dark") + put("stone_block", -20, -20, M, "grey")
    out += put("stone_small", -22, -22, 2 * M, "dark") + put("ash", -2, -4, M - 1)
    out += put("stone_half", 34, 26, 0, "grey") + put("anvil", 32, -30, 0)
    out += put("ash", 14, 20, 0) + put("ash", -26, 36, 0)
    out += put("branch_long", 4, 44, 0, "timber") + put("branch", 36, 6, 0, "timber", turn=True)
    return out + put("stone_small", 40, 0, 0, "dark") + put("pebble_m", -40, 30, 0)


def excavation_pit():
    """excavation_pit: a hole dug in the bare ground, its spoil heaped behind it, a pickaxe leant on
    the heap and a stone hauled out of it."""
    out = put("pit", 6, 6, 0)
    for x, y, z, v in ((-30, -24, 0, "earth"), (-30, -8, 0, "dark"), (-30, 8, 0, "earth"), (-24, 24, 0, "dark"),
                       (-14, -30, 0, "dark"), (2, -32, 0, "earth"), (18, -30, 0, "dark"),
                       (-34, -16, 6, "dark"), (-32, 2, 6, "earth"), (-20, -32, 6, "earth"),
                       (-38, -32, 0, "earth"), (-28, -28, 10, "dark")):
        out += put("clod", x, y, z, v)
    out += moved(spun(piece("pickaxe"), 2), -2, -26, 0)
    out += put("rock_s", 38, 34, 0) + put("clod", 36, 18, 0, "earth") + put("clod", 20, 38, 0, "dark")
    return out + put("pebble_m", 40, -12, 0)


def rusty_chain():
    """rusty_chain: a length of rusted chain lying in the dirt, flat and standing links in turn,
    one end still on the iron ring of a stake, the other broken off."""
    out = put("trunk_thin", -36, -36, 0, "timber") + put("link_up", -36, -28, 18, "rusted", turn=True)
    path = [(-36, -26 + 9 * k, "y") for k in range(1, 4)]
    path += [(-34 + 9 * k, 4, "x") for k in range(1, 6)]
    path += [(14, 4 + 9 * k, "y") for k in range(1, 4)]
    path += [(14 + 9 * k, 34, "x") for k in range(1, 3)]
    for n, (x, y, a) in enumerate(path):
        out += put("link" if n % 2 == 0 else "link_up", x, y, 0, "rusted", turn=a == "y")
    return out + put("rock_s", 34, -18, 0) + put("pebble_m", -12, 34, 0) + put("grass_tuft", 30, -40, 0, "dry")


def skull_helmet():
    """skull_helmet: a fallen warrior: a skull in the dirt with its iron helmet still on, a red
    shield lying face up behind it, a sword dropped beside them and a bone."""
    out = put("skull", 6, 2, 0) + put("helmet", 1, 2, 10, "iron")
    out += put("shield_flat", -22, 20, 0, "red") + put("sword", -2, -28, 0)
    out += put("bone", 28, 28, 0, turn=True) + put("bone", -32, -10, 0)
    return out + put("pebble_m", 36, -8, 0) + put("pebble_s", -10, 40, 0)


def rubble():
    """rubble: the tumbled stones of something long fallen: a block and its half, a lintel lying
    across the dirt, small stones spilled round them."""
    out = put("stone_half", -16, -14, 0, "grey") + put("stone_small", -14, -12, 12, "dark")
    out += put("stone_block", 14, -22, 0, "dark") + put("stone_lying", 4, 18, 0, "grey")
    out += put("flat_stone_small", -30, 22, 0, "sand") + put("stone_small", 30, 4, 0, "grey")
    out += put("moss_patch", 12, -24, 26) + put("pebble_l", 36, 34, 0) + put("pebble_m", -38, -36, 0)
    return out + put("pebble_s", -4, 40, 0) + put("rock_s", 40, -36, 0)


def battle_spears():
    """battle_spears: where a fight was lost: three spears still stuck in the dirt, a white shield
    face up, a rusted helmet and an old bone."""
    out = put("spear", -22, -18, 0) + put("spear", -4, -28, 0) + put("spear", -28, 4, 0)
    out += put("shield_flat", 16, 8, 0, "white") + put("helmet", 22, 34, 5, "rusted")
    out += put("bone", -24, 34, 0) + put("sword", 22, -30, 0)
    return out + put("pebble_m", 42, -8, 0) + put("pebble_s", -40, -36, 0)


def burrow():
    """burrow: a heap of dug earth over the dark mouth of an animal's den, loose clods spilled in
    front of it."""
    out = []
    for x, y, z, v in ((-22, -20, 0, "dark"), (-22, -4, 0, "earth"), (-22, 12, 0, "dark"), (-8, -24, 0, "earth"),
                       (8, -22, 0, "dark"), (-8, 16, 0, "earth"), (8, 16, 0, "dark"),
                       (-16, -12, 6, "earth"), (-16, 6, 6, "dark"), (0, -16, 6, "dark"), (0, 10, 6, "earth"),
                       (-10, -4, 12, "earth"), (2, -4, 12, "dark")):
        out += put("clod", x, y, z, v)
    out += moved(disc(16, 3, SOOT, "yz"), 12, -4, 0)
    out += put("clod", 28, -10, 0, "earth") + put("clod", 30, 8, 0, "dark") + put("clod", 40, -2, 0, "earth")
    return out + put("grass_tuft", -38, 34, 0, "dry") + put("pebble_m", 36, 36, 0)


def skull_pole():
    """skull_pole: a timber stake with a horned ox skull set on its head, a warning at the edge
    of the waste, wedged at its foot with stones, a bone dropped beside it."""
    out = stack("trunk_thin", -6, -6, 0, 3, "timber", M) + put("skull_horned", -4, -6, 3 * M)
    out += put("stone_small", 8, -8, 0, "grey") + put("stone_small", -18, 6, 0, "dark")
    out += put("bone", 22, 22, 0) + put("pebble_m", -32, -30, 0)
    return out + put("grass_tuft", 30, -32, 0, "dry") + put("rock_s", -34, 34, 0)


# ------------------------------------------------------------- animated entities (lib/assets/animated)
# The game animates these: flames, the lantern, flies, steam and leaves are drawn by
# src/effects/emitters.rs, so the models keep only what stands still. The anchors the game
# needs (the cup, the bowl, the hook, the wicks, the geyser's mouth) are written next to each
# model and mirrored in emitters.rs; move one and move the other.

def torch_post():
    """torch_post: a timber post with an iron fire cup on its head, wedged with stones at its
    foot. The cup's coals are at (−6, −6, 66)."""
    out = stack("trunk_thin", -6, -6, 0, 2, "timber", M) + put("torch_cup", -6, -6, 2 * M)
    out += put("stone_small", 8, -8, 0, "grey") + put("pebble_m", -18, 8, 0) + put("pebble_s", 6, 10, 0)
    return out + put("rock_s", 30, 26, 0) + put("grass_tuft", 30, -34, 0, "dry")


def brazier():
    """brazier: a wide iron bowl of coals on four iron legs, ash spilled under it. The coals are
    at (−4, −4, 57)."""
    out = []
    for x, y in ((-11, -11), (3, -11), (-11, 3), (3, 3)):        # under the bowl's foot
        out += stack("rod", x, y, 0, 2, "", 21)
    out += put("bowl", -4, -4, 42) + put("ash", 22, 20, 0) + put("ash", -24, 26, 0)
    return out + put("pebble_m", 34, -18, 0) + put("stone_small", -32, -30, 0, "dark")


def hanging_lantern():
    """hanging_lantern: a timber post with an arm reaching toward the viewer and an iron hook at
    its tip. The lantern hangs from the hook at (4, 0, 62); the game swings it."""
    out = stack("trunk_thin", -34, 0, 0, 3, "timber", M)
    out += put("branch_long", -14, 0, 70, "timber") + put("branch", -24, 0, 60, "timber")
    out += put("link_up", 4, 0, 62, "iron", turn=True)
    out += put("stone_small", -20, 12, 0, "grey") + put("stone_small", -46, -12, 0, "dark")
    return out + put("pebble_m", 30, 30, 0) + put("grass_tuft", -40, 30, 0, "green")


def fly_swarm():
    """fly_swarm: a stinking peat puddle with a gnawed bone in it; the game hovers the flies."""
    out = put("puddle", 0, 0, 0) + put("bone", 6, 4, 3) + put("bone", -14, -10, 0, turn=True)
    return out + put("pebble_s", 30, -20, 0) + put("grass_tuft", -32, 30, 0, "green")


def fly_swarm_bones():
    """fly_swarm_bones: the ribs of a carcass in the dirt under its horned skull; flies hover."""
    out = [b for y in (-18, -6, 6) for b in put("rib", -10, y, 0)]
    out += put("skull_horned", 18, 2, 0) + put("bone", -30, 22, 0) + put("ash", -32, -26, 0)
    return out + put("pebble_m", 30, -30, 0)


def fly_swarm_sand():
    """fly_swarm_sand: dead fish washed up by a bit of driftwood; flies hover."""
    out = put("fish_flat", 0, -4, 0) + put("fish_flat", -6, 12, 0, turn=True) + put("fish_flat", 16, 18, 0)
    out += put("driftwood", -28, -24, 0)
    return out + put("pebble_s", 32, -16, 0)


def geyser():
    """geyser: a low cone of pale sinter ledges round a hot turquoise pool, stained ochre where
    the water spills. The mouth is at (−4, −4, 18); the game blows the jet."""
    out = []
    for n, (x, y) in enumerate(((30, 0), (21, 21), (0, 30), (-21, 21), (-30, 0), (-21, -21), (0, -30), (21, -21))):
        out += put("sinter", x - 4, y - 4, 0, "grey" if n % 3 == 2 else "sinter", turn=n % 2 == 1)
    for n, (x, y) in enumerate(((15, 0), (8, 13), (-8, 13), (-15, 0), (-8, -13), (8, -13))):
        out += put("sinter_small", x - 4, y - 4, 8, "sinter", turn=n % 2 == 0)
    out += put("hot_pool", -4, -4, 15)
    out += put("ore", 30, 20, 0, "amber") + put("moss_patch", -36, 20, 0)
    return out + put("pebble_m", 40, -24, 0) + put("rock_s", -38, -38, 0)


def leaf_emitter():
    """leaf_emitter: fallen leaves under a tree, ochre and rust; the game drops more on them."""
    out = []
    for n, (x, y) in enumerate(((-24, -16), (-4, -30), (16, -8), (-10, 6), (26, 18), (-30, 22), (6, 30), (34, -26))):
        out += put("fallen_leaf", x, y, 0, "rust" if n % 3 == 1 else "ochre", turn=n % 2 == 0)
    return out + put("sprout", -26, -34, 0) + put("pebble_s", 38, 4, 0)


def ritual_candles():
    """ritual_candles: candles on a flat altar stone and two more on the ground before it, wax
    pooled round their feet and a red glyph on the stone. The wicks are written in WICKS."""
    out = put("flat_stone", -10, -10, 0, "dark") + put("rune_flat", -2, -18, 7, "red")
    for (x, y, z), (name, variant) in zip(WICKS, CANDLES):
        out += put(name, x, y, z, variant)
    out += put("wax", -16, -4, 8) + put("wax", 22, 22, 0)
    return out + put("pebble_m", 36, -26, 0) + put("moss_patch", -34, 28, 0)


# where each candle of ritual_candles stands (its foot), and which candle it is
WICKS = [(-20, -18, 8), (-2, -4, 8), (-20, 2, 8), (24, 14, 0), (12, 30, 0)]
CANDLES = [("candle_tall", "wax"), ("candle", "red"), ("candle_short", "wax"), ("candle", "wax"),
           ("candle_short", "wax")]


# name → (builder, tiles, the asset its render replaces, under lib/assets)
MODELS = {
    "garden_fence_x": (lambda: garden_fence("x"), (1, 1, 1), "house/block_garden_fence_x.png"),
    "garden_fence_y": (lambda: garden_fence("y"), (1, 1, 1), "house/block_garden_fence_y.png"),
    "runestone": (runestone, (1, 1, 1), "building/block_runestone.png"),
    "runestone_tall": (runestone_tall, (1, 1, 1), "building/block_runestone_tall.png"),
    "runestone_pair": (runestone_pair, (1, 1, 1), "building/block_runestone_pair.png"),
    "runestone_circle": (runestone_circle, (1, 1, 1), "building/block_runestone_circle.png"),
    "runestone_fallen": (runestone_fallen, (1, 1, 1), "building/block_runestone_fallen.png"),
    "hut_moss": (hut_moss, (1, 1, 2), "house/block_hut_moss.png"),
    "hut_thatch": (hut_thatch, (1, 1, 2), "house/block_hut_thatch.png"),
    "cottage_tile": (cottage_tile, (1, 1, 2), "house/block_cottage_tile.png"),
    "house_thatch": (house_thatch, (1, 1, 2), "house/block_house_thatch.png"),
    "house_stone": (house_stone, (1, 1, 2), "house/block_house_stone.png"),
    "house_annex": (house_annex, (1, 1, 2), "house/block_house_annex.png"),
    "house_twowood": (house_twowood, (1, 1, 2), "house/block_house_twowood.png"),
    "house_garden": (house_garden, (2, 2, 2), "house/block_house_garden.png"),
    "house_garden_stone": (house_garden_stone, (2, 2, 2), "house/block_house_garden_stone.png"),
    "house_garden_wood": (house_garden_wood, (2, 2, 2), "house/block_house_garden_wood.png"),
    "crashed_ship": (crashed_ship, (2, 2, 2), "building/block_crashed_ship.png"),
    "healer_hut": (healer_hut, (1, 1, 2), "building/block_healer_hut.png"),
    "smithy": (smithy, (1, 1, 2), "building/block_smithy.png"),
    "market_stall": (market_stall, (1, 1, 1), "building/block_market_stall.png"),
    "sawmill": (sawmill, (1, 1, 2), "building/block_sawmill.png"),
    "lumber_yard": (lumber_yard, (1, 1, 2), "building/block_lumber_yard.png"),
    "quarry_yard": (quarry_yard, (1, 1, 2), "building/block_quarry_yard.png"),
    "herbalist": (herbalist, (1, 1, 2), "building/block_herbalist.png"),
    "foundry": (foundry, (1, 1, 2), "building/block_foundry.png"),
    "net_loft": (net_loft, (1, 1, 2), "building/block_net_loft.png"),
    "stone_shrine": (stone_shrine, (1, 1, 2), "building/block_stone_shrine.png"),
    "watchtower": (watchtower, (1, 1, 3), "building/block_watchtower.png"),
    "stave_temple": (stave_temple, (1, 1, 3), "building/block_stave_temple.png"),
    "mead_hall_2x1": (lambda: mead_hall("x"), (2, 1, 2), "building/block_mead_hall_2x1.png"),
    "mead_hall_1x2": (lambda: mead_hall("y"), (1, 2, 2), "building/block_mead_hall_1x2.png"),
    "boathouse_2x1": (lambda: boathouse("x"), (2, 1, 2), "building/block_boathouse_2x1.png"),
    "boathouse_1x2": (lambda: boathouse("y"), (1, 2, 2), "building/block_boathouse_1x2.png"),
    "wreck_2x1": (lambda: wreck("x"), (2, 1, 1), "beach/block_wreck_2x1.png"),
    "wreck_1x2": (lambda: wreck("y"), (1, 2, 1), "beach/block_wreck_1x2.png"),
    "rowboat": (rowboat, (1, 1, 1), "beach/block_rowboat.png"),
    "anchor": (anchor_rest, (1, 1, 1), "beach/block_anchor.png"),
    "flag_post": (flag_post, (1, 1, 2), "beach/block_flag_post.png"),
    "fish_rack": (fish_rack, (1, 1, 1), "beach/block_fish_rack.png"),
    "signpost_px": (lambda: signpost("px"), (1, 1, 1), "field/block_signpost_px.png"),
    "signpost_mx": (lambda: signpost("mx"), (1, 1, 1), "field/block_signpost_mx.png"),
    "signpost_py": (lambda: signpost("py"), (1, 1, 1), "field/block_signpost_py.png"),
    "signpost_my": (lambda: signpost("my"), (1, 1, 1), "field/block_signpost_my.png"),
    "gull_post": (gull_post, (1, 1, 1), "beach/block_gull_post.png"),
    "ship_1": (lambda: mended_ship(1), (2, 2, 2), "building/block_ship_1.png"),
    "ship_2": (lambda: mended_ship(2), (2, 2, 2), "building/block_ship_2.png"),
    "ship_3": (lambda: mended_ship(3), (2, 2, 2), "building/block_ship_3.png"),
    "campfire": (campfire, (1, 1, 1), "building/block_campfire.png"),
    "burial_mound_2x1": (lambda: burial_mound("x"), (2, 1, 2), "field/block_burial_mound_2x1.png"),
    "burial_mound_1x2": (lambda: burial_mound("y"), (1, 2, 2), "field/block_burial_mound_1x2.png"),
    "collapsed_wall": (collapsed_wall, (1, 1, 1), "field/block_collapsed_wall.png"),
    "old_well": (old_well, (1, 1, 1), "field/block_old_well.png"),
    "shield_grave": (shield_grave, (1, 1, 1), "field/block_shield_grave.png"),
    "abandoned_cart_2x1": (lambda: abandoned_cart("x"), (2, 1, 1), "field/block_abandoned_cart_2x1.png"),
    "abandoned_cart_1x2": (lambda: abandoned_cart("y"), (1, 2, 1), "field/block_abandoned_cart_1x2.png"),
    "buried_chest": (buried_chest, (1, 1, 1), "field/block_buried_chest.png"),
    "totem_stub": (totem_stub, (1, 1, 2), "field/block_totem_stub.png"),
    "ore_vein": (lambda: ore_vein("iron"), (1, 1, 1), "barren/block_ore_vein.png"),
    "ore_vein_amber": (lambda: ore_vein("amber"), (1, 1, 1), "barren/block_ore_vein_amber.png"),
    "cairn": (cairn, (1, 1, 1), "barren/block_cairn.png"),
    "menhir": (menhir, (1, 1, 2), "barren/block_menhir.png"),
    "barrow_entrance_2x1": (lambda: barrow_entrance("x"), (2, 1, 1), "barren/block_barrow_entrance_2x1.png"),
    "barrow_entrance_1x2": (lambda: barrow_entrance("y"), (1, 2, 1), "barren/block_barrow_entrance_1x2.png"),
    "ruined_forge": (ruined_forge, (1, 1, 1), "barren/block_ruined_forge.png"),
    "excavation_pit": (excavation_pit, (1, 1, 1), "barren/block_excavation_pit.png"),
    "rusty_chain": (rusty_chain, (1, 1, 1), "barren/block_rusty_chain.png"),
    "skull_helmet": (skull_helmet, (1, 1, 1), "barren/block_skull_helmet.png"),
    "rubble": (rubble, (1, 1, 1), "barren/block_rubble.png"),
    "battle_spears": (battle_spears, (1, 1, 1), "barren/block_battle_spears.png"),
    "burrow": (burrow, (1, 1, 1), "barren/block_burrow.png"),
    "skull_pole": (skull_pole, (1, 1, 2), "barren/block_skull_pole.png"),
    "torch_post": (torch_post, (1, 1, 1), "animated/block_torch_post.png"),
    "brazier": (brazier, (1, 1, 1), "animated/block_brazier.png"),
    "hanging_lantern": (hanging_lantern, (1, 1, 1), "animated/block_hanging_lantern.png"),
    "fly_swarm": (fly_swarm, (1, 1, 1), "animated/block_fly_swarm.png"),
    "fly_swarm_bones": (fly_swarm_bones, (1, 1, 1), "animated/block_fly_swarm_bones.png"),
    "fly_swarm_sand": (fly_swarm_sand, (1, 1, 1), "animated/block_fly_swarm_sand.png"),
    "geyser": (geyser, (1, 1, 1), "animated/block_geyser.png"),
    "leaf_emitter": (leaf_emitter, (1, 1, 1), "animated/block_leaf_emitter.png"),
    "ritual_candles": (ritual_candles, (1, 1, 1), "animated/block_ritual_candles.png"),
    "dart_tower_1": (lambda: dart_tower(1), (1, 1, 2), "defence/block_dart_tower_1.png"),
    "dart_tower_2": (lambda: dart_tower(2), (1, 1, 2), "defence/block_dart_tower_2.png"),
    "dart_tower_3": (lambda: dart_tower(3), (1, 1, 2), "defence/block_dart_tower_3.png"),
    "boulder_tower_1": (lambda: boulder_tower(1), (1, 1, 2), "defence/block_boulder_tower_1.png"),
    "boulder_tower_2": (lambda: boulder_tower(2), (1, 1, 2), "defence/block_boulder_tower_2.png"),
    "boulder_tower_3": (lambda: boulder_tower(3), (1, 1, 2), "defence/block_boulder_tower_3.png"),
    "resin_totem_1": (lambda: resin_totem(1), (1, 1, 2), "defence/block_resin_totem_1.png"),
    "resin_totem_2": (lambda: resin_totem(2), (1, 1, 2), "defence/block_resin_totem_2.png"),
    "resin_totem_3": (lambda: resin_totem(3), (1, 1, 2), "defence/block_resin_totem_3.png"),
    "barricade_1": (lambda: barricade(1), (1, 1, 1), "defence/block_barricade_1.png"),
    "barricade_2": (lambda: barricade(2), (1, 1, 1), "defence/block_barricade_2.png"),
    "barricade_3": (lambda: barricade(3), (1, 1, 1), "defence/block_barricade_3.png"),
    "flame_tower_1": (lambda: flame_tower(1), (1, 1, 2), "defence/block_flame_tower_1.png"),
    "flame_tower_2": (lambda: flame_tower(2), (1, 1, 2), "defence/block_flame_tower_2.png"),
    "flame_tower_3": (lambda: flame_tower(3), (1, 1, 2), "defence/block_flame_tower_3.png"),
    "amber_spire_1": (lambda: amber_spire(1), (1, 1, 2), "defence/block_amber_spire_1.png"),
    "amber_spire_2": (lambda: amber_spire(2), (1, 1, 2), "defence/block_amber_spire_2.png"),
    "amber_spire_3": (lambda: amber_spire(3), (1, 1, 2), "defence/block_amber_spire_3.png"),
    "mine_1": (lambda: mine(1), (1, 1, 1), "defence/block_mine_1.png"),
    "mine_2": (lambda: mine(2), (1, 1, 1), "defence/block_mine_2.png"),
    "mine_3": (lambda: mine(3), (1, 1, 1), "defence/block_mine_3.png"),
    "camp_1": (lambda: camp(1), (1, 1, 2), "defence/block_camp_1.png"),
    "camp_2": (lambda: camp(2), (1, 1, 2), "defence/block_camp_2.png"),
    "camp_3": (lambda: camp(3), (1, 1, 2), "defence/block_camp_3.png"),
    "beacon_1": (beacon, (1, 1, 1), "defence/block_beacon_1.png"),
}
for _level in (1, 2):
    for _joins in range(16):
        _name = f"fence_{_level}" + (f"_{_joins}" if _joins else "")
        MODELS[_name] = (lambda n=_level, j=_joins: fence(n, j), (1, 1, 1), f"defence/block_{_name}.png")
    for _axis in "xy":
        for _open in (False, True):
            _name = f"gate_{_level}_{_axis}" + ("_open" if _open else "")
            MODELS[_name] = (lambda n=_level, a=_axis, o=_open: fence_gate(n, a, o), (1, 1, 2), f"defence/block_{_name}.png")

if __name__ == "__main__":
    run(MODELS, sys.argv[1:])
