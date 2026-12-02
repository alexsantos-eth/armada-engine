#!/usr/bin/env python3
"""space_models.py — voxel sources of the space minigame (lib/docs/ESPACIO.md 3.3).

    python3 space_models.py [name ...]     → lib/assets/space/<name>/{block.vox, parts.json, data.json}

Models: ship, meteor_a..meteor_d, planet_home, planet_clouds, star, gate.
Everything is made with the voxel clay route: the prefab kit boxes of ../clay/vox_prefabs.py
(one PALETTE; the three space colours WATER, WATER_DEEP and GLASS sit at its end) or voxels
painted directly, then written with vox_lib.write_vox. space_mesh.py turns them into meshes.

Axis convention of the MODEL (kit axes, z up, as every other .vox of the project):
  +x = forward (the ship's nose, the gate's flight axis), +z = up, +y = left.
write_vox flips y (world +y → .vox −y), so space_mesh.py inverts it when reading.
The engine mesh axes derive from these as (x, y, z)_engine = (x, z, −y): +x forward, +y up,
+z right (right-hand rule: x × y = z).

Every model is written centred on its own origin (x, y, z cells around 0) and solid, so the
Blender step can rebuild a closed skin.
"""
import json
import math
import os
import random
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "clay"))
import vox_lib  # noqa: E402
import vox_prefabs as kit  # noqa: E402

ASSETS = os.path.normpath(os.path.join(HERE, "..", "..", "..", "lib", "assets"))
OUT = os.path.join(ASSETS, "space")


# ------------------------------------------------------------------ helpers

def _hash(i, j, k, seed):
    h = (i * 374761393 + j * 668265263 + k * 2147483647 + seed * 1274126177) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 1274126177) & 0xFFFFFFFF
    return ((h ^ (h >> 16)) & 0xFFFF) / 65535.0


def _smooth(t):
    return t * t * (3 - 2 * t)


def value_noise(x, y, z, seed=0):
    """Smooth 3D value noise in [0, 1]."""
    i, j, k = math.floor(x), math.floor(y), math.floor(z)
    fx, fy, fz = _smooth(x - i), _smooth(y - j), _smooth(z - k)
    out = 0.0
    for a in (0, 1):
        for b in (0, 1):
            for c in (0, 1):
                w = (fx if a else 1 - fx) * (fy if b else 1 - fy) * (fz if c else 1 - fz)
                out += w * _hash(i + a, j + b, k + c, seed)
    return out


def fbm(x, y, z, seed=0, octaves=4):
    total, amp, norm = 0.0, 1.0, 0.0
    for o in range(octaves):
        total += amp * value_noise(x, y, z, seed + o * 17)
        norm += amp
        x, y, z, amp = x * 2.03, y * 2.03, z * 2.03, amp * 0.5
        x, y, z = x + 11.3, y + 5.7, z + 2.9
    return total / norm


def grid(radius):
    r = math.ceil(radius)
    return ((i, j, k) for i in range(-r, r + 1) for j in range(-r, r + 1) for k in range(-r, r + 1))


def sphere_cells(radius, colour):
    return {(i, j, k): colour for i, j, k in grid(radius + 1)
            if (i * i + j * j + k * k) <= radius * radius}


def blob(cells, centre, radius, colour):
    cx, cy, cz = centre
    r = math.ceil(radius)
    for i in range(round(cx) - r, round(cx) + r + 1):
        for j in range(round(cy) - r, round(cy) + r + 1):
            for k in range(round(cz) - r, round(cz) + r + 1):
                if (i - cx) ** 2 + (j - cy) ** 2 + (k - cz) ** 2 <= radius * radius:
                    cells[(i, j, k)] = colour


def centred(cells):
    """Shift so the bounding box is centred on the origin (whole voxels)."""
    lo = [min(p[a] for p in cells) for a in range(3)]
    hi = [max(p[a] for p in cells) for a in range(3)]
    mid = [(lo[a] + hi[a]) // 2 for a in range(3)]
    return {(p[0] - mid[0], p[1] - mid[1], p[2] - mid[2]): c for p, c in cells.items()}


# ------------------------------------------------------------------ ship

def ship_boxes():
    """Chunky clay ship seen from behind: rounded white fuselage, glass bubble, short red wings,
    a tail fin and two thrusters. 40 long (x) × 30 wide (y) × 14 tall (z)."""
    B, W, R = kit.box, kit.WHITE, kit.RED
    boxes = [
        B(-2, 0, 1, 26, 13, 9, W, 4.5),            # main fuselage
        B(12, 0, 2, 16, 10, 7, W, 3.5),            # tapering nose
        B(18, 0, 3, 6, 6, 5, R, 2.4),              # red nose cone
        B(-11, 0, 1, 14, 12, 9, W, 4.4),           # tail
        B(0, 0, 8, 18, 4, 2, R, 1),                # racing stripe on the back
        B(5, 0, 7, 12, 9, 7, kit.GLASS, 3.3),      # cockpit bubble (top = 14)
        B(7, 0, 8, 5, 5, 4, kit.WHITE, 2),         # glint on the glass
        # short swept wings
        B(-4, 10, 3, 15, 11, 3, R, 1.4), B(-4, -10, 3, 15, 11, 3, R, 1.4),
        B(-6, 13, 3, 9, 4, 3, kit.WHITE, 1.4), B(-6, -13, 3, 9, 4, 3, kit.WHITE, 1.4),
        B(-8, 14.5, 2, 6, 2, 8, kit.YELLOW, 1), B(-8, -14.5, 2, 6, 2, 8, kit.YELLOW, 1),
        # tail fin
        B(-14, 0, 8, 10, 2, 6, R, 1),
        # thrusters: housing, nozzle ring and a glowing core
        B(-14, 4.6, 1, 10, 6, 6, kit.STEEL, 2.8), B(-14, -4.6, 1, 10, 6, 6, kit.STEEL, 2.8),
        B(-19, 4.6, 1, 4, 7, 7, kit.IRON, 3), B(-19, -4.6, 1, 4, 7, 7, kit.IRON, 3),
        B(-20, 4.6, 2, 2, 4, 4, kit.FIRE, 1.5), B(-20, -4.6, 2, 2, 4, 4, kit.FIRE, 1.5),
        B(-20, 4.6, 3, 1, 2, 2, kit.GLOW, 0.8), B(-20, -4.6, 3, 1, 2, 2, kit.GLOW, 0.8),
    ]
    return boxes


def build_ship():
    boxes = ship_boxes()
    return vox_lib.voxelise(boxes, kit.SCALE, bake=False), boxes


# ------------------------------------------------------------------ meteors

METEOR_SOURCES = {          # (rock folders merged, scale, seed): sizes 30-60 voxels
    "meteor_a": (("block_4",), 1, 11),
    "meteor_b": (("block_9", "block_3"), 1, 23),
    "meteor_c": (("block_5", "block_2"), 1, 37),
    "meteor_d": (("block_2",), 1, 51),
}
ROCK_TONES = [kit.ROCK_DARK, kit.ASH, kit.FLINT, kit.IRON, kit.SOOT]


def read_vox(path):
    """{(x, y, z): '#rrggbb'} of the first model; y is inverted back (see write_vox)."""
    data = open(path, "rb").read()
    at, size, vox, pal = 20, None, [], None
    while at < len(data):
        tag = data[at:at + 4]
        n, m = struct.unpack("<ii", data[at + 4:at + 12])
        body = data[at + 12:at + 12 + n]
        at += 12 + n + m
        if tag == b"SIZE":
            size = struct.unpack("<3i", body)
        elif tag == b"XYZI" and not vox:
            cnt = struct.unpack("<i", body[:4])[0]
            vox = [struct.unpack("<4B", body[4 + 4 * i:8 + 4 * i]) for i in range(cnt)]
        elif tag == b"RGBA":
            pal = ["#" + body[4 * i:4 * i + 3].hex() for i in range(256)]
    return {(x, size[1] - 1 - y, z): pal[i - 1] for x, y, z, i in vox}


def rock_cells(name, factor):
    cells = read_vox(os.path.join(ASSETS, "rock", name, "block.vox"))
    out = {}
    for (x, y, z), c in cells.items():
        for a in range(factor):
            for b in range(factor):
                for d in range(factor):
                    out[(x * factor + a, y * factor + b, z * factor + d)] = c
    return centred(out)


def lumpy(cells, seed):
    """Roundish and lumpy: keep what lies inside a noise-warped ellipsoid, pressed with craters,
    and recolour by noise with the dark rock tones of the palette."""
    rnd = random.Random(seed)
    xs = [p[0] for p in cells]; ys = [p[1] for p in cells]; zs = [p[2] for p in cells]
    ax, ay, az = [max(abs(min(v)), abs(max(v))) + 1 for v in (xs, ys, zs)]
    az = max(az, 0.72 * min(ax, ay))             # never a flat slab: meteors are lumps
    # fill the ellipsoid so the rock is a solid lump, not a hollow shell of the source
    out = {}
    for i in range(-math.ceil(ax), math.ceil(ax) + 1):
        for j in range(-math.ceil(ay), math.ceil(ay) + 1):
            for k in range(-math.ceil(az), math.ceil(az) + 1):
                d = (i / ax) ** 2 + (j / ay) ** 2 + (k / az) ** 2
                wob = 0.82 + 0.34 * fbm(i * .17, j * .17, k * .17, seed, 3)
                near = any((i + a, j + b, k + c) in cells for a in (-2, 0, 2) for b in (-2, 0, 2) for c in (-2, 0, 2))
                if (d <= (wob * .9) ** 2) or (near and d <= wob * wob):
                    out[(i, j, k)] = None
    radius = max(ax, ay, az)
    for _ in range(4):                            # craters
        v = [rnd.gauss(0, 1) for _ in range(3)]
        n = math.sqrt(sum(c * c for c in v)) or 1
        c = (v[0] / n * ax * .95, v[1] / n * ay * .95, v[2] / n * az * .95)
        rr = radius * rnd.uniform(.14, .22)
        for p in list(out):
            if (p[0] - c[0]) ** 2 + (p[1] - c[1]) ** 2 + (p[2] - c[2]) ** 2 < rr * rr:
                del out[p]
    for (i, j, k) in out:
        t = fbm(i * .21, j * .21, k * .21, seed + 5, 3)
        out[(i, j, k)] = ROCK_TONES[min(len(ROCK_TONES) - 1, int(t * t * 1.9 * len(ROCK_TONES) * .6))]
    return out


def build_meteor(name):
    folders, factor, seed = METEOR_SOURCES[name]
    cells = {}
    for n, f in enumerate(folders):
        part = rock_cells(f, factor)
        sx = 0 if n == 0 else int(10 * factor)
        for (x, y, z), c in part.items():
            cells[(x + (sx if n % 2 else -sx), y, z + (n * 2))] = c
    return centred(lumpy(centred(cells), seed))


# ------------------------------------------------------------------ planets

def planet_surface(d, seed):
    """Terrain class of a unit direction d=(x,y,z): returns (height, kind)."""
    h = fbm(d[0] * 2.3 + 5, d[1] * 2.3, d[2] * 2.3 - 3, seed, 4)
    return h


def build_planet(radius=24, seed=7):
    cells = {}
    rnd = random.Random(seed)
    sea, beach, forest_cut = 0.47, 0.50, 0.58
    lumps = {}
    for i, j, k in grid(radius + 3):
        dist = math.sqrt(i * i + j * j + k * k)
        if dist > radius + 3 or dist == 0:
            continue
        d = (i / dist, j / dist, k / dist)
        h = fbm(d[0] * 2.3 + 5, d[1] * 2.3, d[2] * 2.3 - 3, seed, 4)
        land = max(0.0, h - sea)
        top = radius - 1 + min(land * 9, 3)      # land rises a little over the sea
        if dist > top + 0.5:
            continue
        if abs(d[2]) > 0.9 + 0.04 * fbm(i * .3, j * .3, 0, seed + 3, 2):   # polar caps
            col = kit.WHITE if dist > top - 1.5 else kit.PLASTER
        elif h < sea - 0.07:
            col = kit.WATER_DEEP
        elif h < sea:
            col = kit.WATER
        elif h < beach:
            col = kit.SAND_TOP if dist > top - 1.2 else kit.SAND_BODY
        else:
            n2 = fbm(i * .25, j * .25, k * .25, seed + 9, 2)
            col = kit.GRASS_DEEP if n2 > 0.58 else kit.GRASS_TOP
            if h > forest_cut + 0.06 and n2 < 0.4:
                col = kit.SOIL
        cells[(i, j, k)] = col
        lumps[(i, j, k)] = (d, h, top)
    # tree clumps on the grass: a dark cluster and a lighter crown
    placed = []
    for _ in range(2500):
        v = [rnd.gauss(0, 1) for _ in range(3)]
        n = math.sqrt(sum(c * c for c in v))
        d = [c / n for c in v]
        h = fbm(d[0] * 2.3 + 5, d[1] * 2.3, d[2] * 2.3 - 3, seed, 4)
        if h < beach + 0.03 or abs(d[2]) > 0.85:
            continue
        if any(sum((a - b) ** 2 for a, b in zip(d, p)) < 0.045 for p in placed):
            continue
        # (a forest density mask so they cluster)
        if fbm(d[0] * 5, d[1] * 5, d[2] * 5, seed + 21, 2) < 0.45:
            continue
        placed.append(d)
        top = radius - 1 + min(max(0.0, h - sea) * 9, 3)
        for dx, dy, dz, rr, col in ((0, 0, 0, 1.9, kit.LEAF_DARK), (0.4, 0.3, 1.2, 1.3, kit.LEAF_DARK),
                                    (-1.7, 0.9, -0.3, 1.4, kit.LEAF_DARK)):
            r0 = top + 0.5 + dz * 0.7
            blob(cells, ((d[0] * r0) + dx, (d[1] * r0) + dy, (d[2] * r0)), rr, col)
        if len(placed) > 80:
            break
    return cells


def build_clouds(radius=27, seed=3):
    rnd = random.Random(seed)
    cells = {}
    n_blobs = 15
    for n in range(n_blobs):                 # fibonacci sphere → spread, then jitter
        z = 1 - 2 * (n + .5) / n_blobs
        a = n * math.pi * (3 - math.sqrt(5)) + rnd.uniform(-.4, .4)
        r = math.sqrt(1 - z * z)
        c = (r * math.cos(a), r * math.sin(a), z)
        for _ in range(rnd.choice((2, 3, 3, 4))):          # puffs of one cloud
            v = [rnd.gauss(0, 1) for _ in range(3)]
            d = [c[i] + v[i] * .13 for i in range(3)]
            m = math.sqrt(sum(q * q for q in d))
            nrm = [q / m for q in d]
            rt, rr = rnd.uniform(3.2, 5.2), rnd.uniform(1.7, 2.4)
            span = math.ceil(rt) + 3
            cx, cy, cz = [q * radius for q in nrm]
            for i in range(round(cx) - span, round(cx) + span + 1):
                for j in range(round(cy) - span, round(cy) + span + 1):
                    for k in range(round(cz) - span, round(cz) + span + 1):
                        off = (i - cx, j - cy, k - cz)
                        rad = sum(off[q] * nrm[q] for q in range(3))
                        tan2 = sum(o * o for o in off) - rad * rad
                        if tan2 / (rt * rt) + (rad / rr) ** 2 <= 1:
                            cells[(i, j, k)] = kit.WHITE if rad > -.3 else kit.PLASTER
    return cells


def build_star(radius=20, seed=5):
    cells = {}
    for i, j, k in grid(radius + 1):
        if i * i + j * j + k * k > radius * radius:
            continue
        n = fbm(i * .16, j * .16, k * .16, seed, 4)
        spot = fbm(i * .35, j * .35, k * .35, seed + 7, 2)
        if n > 0.62:
            col = kit.FIRE
        elif n > 0.5:
            col = kit.AMBER
        elif spot > 0.64:
            col = kit.GLOW
        else:
            col = kit.YELLOW
        cells[(i, j, k)] = col
    return cells


# ------------------------------------------------------------------ gate

def build_gate(radius=18, tube=2.6, keystones=8):
    """Stone ring standing across the flight axis (x): torus in the y-z plane."""
    cells = {}
    r = math.ceil(radius + tube + 6)
    for i in range(-6, 7):
        for j in range(-r, r + 1):
            for k in range(-r, r + 1):
                ring = math.hypot(j, k)
                d = math.hypot(ring - radius, i * .85)
                wob = 0.25 * (fbm(i * .3, j * .3, k * .3, 4, 2) - .5)
                if d <= tube + wob:
                    t = fbm(j * .22, k * .22, i * .22, 9, 2)
                    cells[(i, j, k)] = kit.ROCK if t > .45 else kit.ROCK_DARK
    # keystones: fat blocks round the ring, each with a carved rune pair
    stones = []
    for n in range(keystones):
        a = n * 2 * math.pi / keystones
        cy, cz = radius * math.cos(a), radius * math.sin(a)
        stones.append((cy, cz))
        for i in range(-4, 5):
            for j in range(-6, 7):
                for k in range(-6, 7):
                    # rounded block, 7 along the ring, 4.5 across, 4 thick in x
                    ty, tz = -math.sin(a), math.cos(a)
                    y, z = j + round(cy) - cy, k + round(cz) - cz
                    tang = y * ty + z * tz
                    rad = y * math.cos(a) + z * math.sin(a)
                    q = (abs(tang) / 4.4) ** 4 + (abs(rad) / 4.6) ** 4 + (abs(i) / 3.6) ** 4
                    if q <= 1:
                        cells[(i, j + round(cy), k + round(cz))] = kit.ROCK_DARK if n % 2 else kit.STONE_SAND
    for n, (cy, cz) in enumerate(stones):
        colour = (kit.RUNE_BLUE, kit.RUNE_CYAN)[n % 2]
        for side in (1, -1):                    # rune on both faces of the ring
            glyph = kit.moved(kit.piece("rune", {kit.RUNE_BLUE: "blue", kit.RUNE_CYAN: "cyan"}[colour]),
                              0, 0, 0)
            for b in glyph:                      # glyph pivot lies on the face plane: place it
                b["c"] = (b["c"][0] * side + side * 3 * 4,
                          b["c"][1] + round(cy) * 4, b["c"][2] + round(cz) * 4 - 6 * 4)
            cells.update(vox_lib.voxelise(glyph, kit.SCALE, bake=False))
    return cells


# ------------------------------------------------------------------ writing

def write_model(name, display, cells, boxes=None):
    cells = centred(cells)
    folder = os.path.join(OUT, name)
    os.makedirs(folder, exist_ok=True)
    size, count, _ = vox_lib.write_vox(os.path.join(folder, "block.vox"), cells, palette=kit.PALETTE)
    with open(os.path.join(folder, "data.json"), "w") as f:
        json.dump({"id": "space_" + name, "name": display, "kind": "mesh"}, f, indent=2)
        f.write("\n")
    if boxes:
        with open(os.path.join(folder, "parts.json"), "w") as f:
            json.dump({"model": "space_" + name, "asset": "space/" + name, "kind": "mesh",
                       "voxels": {"per_tile": 128, "per_block": 85}, "parts": kit.parts_of(boxes)},
                      f, separators=(",", ":"))
    print(f"{name:14} {size[0]:3} x {size[1]:3} x {size[2]:3}  {count:6} voxels")


def main():
    want = set(sys.argv[1:])

    def on(n):
        return not want or n in want
    if on("ship"):
        cells, boxes = build_ship()
        write_model("ship", "Ship", cells, boxes)
    for n in METEOR_SOURCES:
        if on(n):
            write_model(n, "Meteor " + n[-1].upper(), build_meteor(n))
    if on("planet_home"):
        write_model("planet_home", "Home planet", build_planet())
    if on("planet_clouds"):
        write_model("planet_clouds", "Planet clouds", build_clouds())
    if on("star"):
        write_model("star", "Star", build_star())
    if on("gate"):
        write_model("gate", "Gate", build_gate())


if __name__ == "__main__":
    main()
