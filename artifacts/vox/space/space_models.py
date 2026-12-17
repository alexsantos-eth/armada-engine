#!/usr/bin/env python3
"""space_models.py — the models of the space minigame (lib/docs/ESPACIO.md 3.3), as clay meshes.

    python3 space_models.py [name ...]     → lib/assets/space/<name>/{data.json, parts.json}

Models: ship, meteor_a..meteor_d, planet_home, planet_clouds, star, gate. Each one is a
mesh_lib.Mesh (vertices, faces and a colour per face, in voxels) that space_mesh.py turns into the
game's .mesh: the ship is the spawn's red-and-cream ship, piece by piece from the kit
(vox_prefabs.ship), so its pieces stay apart for its debris; the gate's keystones and runes are
kit pieces on a stone ring; the planet, its clouds, the star and the meteors are round bodies
shaped and painted by noise. No voxels anywhere: one PALETTE (../clay/vox_prefabs.py).

Axes of the MODEL (kit axes, z up): +x = forward (the ship's nose, the gate's flight axis),
+z = up, +y = left. The engine mesh axes derive from these as (x, y, z)_engine = (x, z, −y).
"""
import json
import math
import os
import random
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "clay"))
import mesh_lib  # noqa: E402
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


# ------------------------------------------------------------------ round bodies

def icosphere(level):
    """(unit vertices, triangles) of a sphere: an icosahedron split `level` times."""
    t = (1 + math.sqrt(5)) / 2
    verts = [(-1, t, 0), (1, t, 0), (-1, -t, 0), (1, -t, 0), (0, -1, t), (0, 1, t), (0, -1, -t), (0, 1, -t),
             (t, 0, -1), (t, 0, 1), (-t, 0, -1), (-t, 0, 1)]
    verts = [unit(v) for v in verts]
    faces = [(0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 10), (0, 10, 11), (1, 5, 9), (5, 11, 4), (11, 10, 2),
             (10, 7, 6), (7, 1, 8), (3, 9, 4), (3, 4, 2), (3, 2, 6), (3, 6, 8), (3, 8, 9), (4, 9, 5), (2, 4, 11),
             (6, 2, 10), (8, 6, 7), (9, 8, 1)]
    for _ in range(level):
        middle, out = {}, []

        def mid(a, b):
            key = (min(a, b), max(a, b))
            if key not in middle:
                middle[key] = len(verts)
                verts.append(unit([(verts[a][k] + verts[b][k]) / 2 for k in range(3)]))
            return middle[key]
        for a, b, c in faces:
            ab, bc, ca = mid(a, b), mid(b, c), mid(c, a)
            out += [(a, ab, ca), (b, bc, ab), (c, ca, bc), (ab, bc, ca)]
        faces = out
    return verts, faces


def unit(v):
    m = math.sqrt(sum(c * c for c in v)) or 1e-9
    return [c / m for c in v]


def round_body(level, radius_of, colour_of, mesh=None):
    """A round body: every direction d of an icosphere pushed out to `radius_of(d)` (voxels, or a
    point for a body that is not round), each face painted `colour_of(direction of its middle)`."""
    mesh = mesh or mesh_lib.Mesh()
    dirs, faces = icosphere(level)
    points = []
    for d in dirs:
        r = radius_of(d)
        points.append(list(r) if isinstance(r, (list, tuple)) else [c * r for c in d])
    base = len(mesh.verts)
    mesh.verts += points
    for f in faces:
        mesh.faces.append([base + i for i in f])
        mesh.colours.append(colour_of(unit([sum(dirs[i][k] for i in f) for k in range(3)])))
    return mesh


def shapes(boxes, mesh=None):
    """Kit shapes as clay solids, added to `mesh`."""
    mesh = mesh or mesh_lib.Mesh()
    for b in boxes:
        mesh_lib.shape_mesh(b, mesh)
    return mesh


# ------------------------------------------------------------------ ship

SHIP_LENGTH = 42          # the hull the game scales (src/space/view.rs SHIP_SCALE): nose to engines


def build_ship():
    """The spawn's ship (vox_prefabs.ship), level, shrunk to the length the game flies."""
    boxes = kit.ship()
    mesh = shapes(boxes)
    xs = [v[0] for v in mesh.verts]
    k = SHIP_LENGTH / (max(xs) - min(xs))
    mesh.verts = [[c * k for c in v] for v in mesh.verts]
    return mesh, boxes


# ------------------------------------------------------------------ meteors

METEORS = {               # half sizes (voxels, model axes) and seed
    "meteor_a": ((16, 14, 10), 11),
    "meteor_b": ((28, 21, 15), 23),
    "meteor_c": ((27, 20, 13), 37),
    "meteor_d": ((19, 17, 11.5), 51),
}
ROCK_TONES = [kit.ROCK_DARK, kit.ASH, kit.FLINT, kit.IRON, kit.SOOT]


def build_meteor(name):
    """A lump of dark rock: an ellipsoid warped by noise and pressed with a few craters, painted
    with the dark rock tones of the palette."""
    (ax, ay, az), seed = METEORS[name]
    rnd = random.Random(seed)
    craters = []
    for _ in range(4):
        c = unit([rnd.gauss(0, 1) for _ in range(3)])
        craters.append((c, rnd.uniform(.28, .42)))

    def radius_of(d):
        wob = 0.86 + 0.3 * fbm(d[0] * 2.2, d[1] * 2.2, d[2] * 2.2, seed, 3)
        for c, size in craters:          # a bowl pressed in round each crater's middle
            gap = math.sqrt(sum((d[k] - c[k]) ** 2 for k in range(3)))
            if gap < size:
                wob -= 0.16 * (1 - (gap / size) ** 2)
        return [d[0] * ax * wob, d[1] * ay * wob, d[2] * az * wob]

    def colour_of(d):
        t = fbm(d[0] * 3.1, d[1] * 3.1, d[2] * 3.1, seed + 5, 3)
        return ROCK_TONES[min(len(ROCK_TONES) - 1, int(t * t * 1.9 * len(ROCK_TONES) * .6))]

    return round_body(4, radius_of, colour_of)


# ------------------------------------------------------------------ planets

def _mesh(x, y, z):
    """The model direction that the game's mesh shows as (x, y, z): +y up (the planet's axis), +z
    towards the camera (see `space_mesh.py`: mesh = (x, z, -y) of the model)."""
    return (x, -z, y)


def _facing(x, y, back=False):
    """The direction under the point (x, y) of the planet's disc as the game sees it facing the
    camera (or after half a turn)."""
    z = math.sqrt(max(0.0, 1 - x * x - y * y))
    return _mesh(-x, y, -z) if back else _mesh(x, y, z)


# The home planet's land, after Alex's reference: (direction, size, weight) blobs that melt into
# one shape where they touch. On the +z face, one big continent wrapped round a bay that opens to
# the east, a middling island to its north-east and smaller ones round the rim; the far face has
# a second, smaller layout so the turning planet never shows open sea alone.
PLANET_LANDS = [
    # the big continent: west body, south foot, north lobe and the east cape past the bay
    (_facing(-0.5, 0.0), 0.52, 1.0), (_facing(-0.25, -0.45), 0.45, 1.0),
    (_facing(-0.15, 0.36), 0.28, 1.0), (_facing(0.22, -0.15), 0.3, 1.0),
    (_facing(0.08, -0.6), 0.3, 1.0),
    # the north-east island, long east to west
    (_facing(0.24, 0.64), 0.24, 1.0), (_facing(0.48, 0.55), 0.2, 1.0),
    # small islands round the rim
    (_facing(-0.35, 0.9), 0.17, 1.0), (_facing(0.95, 0.1), 0.2, 1.0),
    (_facing(0.58, -0.72), 0.22, 1.0), (_facing(-0.98, 0.0), 0.12, 1.0),
    # the far face: a continent in two lobes and three islands
    (_facing(-0.25, 0.15, True), 0.45, 1.0), (_facing(0.2, -0.3, True), 0.4, 1.0),
    (_facing(0.55, 0.45, True), 0.24, 1.0), (_facing(-0.55, -0.55, True), 0.22, 1.0),
    (_facing(0.0, 0.75, True), 0.2, 1.0),
    # the two flanks the turn shows between the faces: a middling continent each
    (_mesh(0.8, 0.1, -0.55), 0.42, 1.0), (_mesh(0.85, -0.45, -0.25), 0.24, 1.0),
    (_mesh(-0.82, -0.2, -0.5), 0.4, 1.0), (_mesh(-0.7, 0.55, -0.45), 0.22, 1.0),
]
PLANET_WARP = 0.16          # how far the noise bends the coasts off the blobs' circles
PLANET_LAND_RISE = 0.9      # voxels the land stands over the sea
PLANET_BEVEL = 0.2          # mask units the rounded rim of a continent takes
PLANET_SHORE = 0.14         # mask units of smooth sea along the coast, where the dents fade out
# The sea's tones, lightest to darkest, and where the noise steps from one to the next: each
# step is cut along its own smooth curve, like the coast.
PLANET_SEA_TONES = [kit.PLANET_SEA_LIGHT, kit.PLANET_SEA, kit.PLANET_SEA_DEEP]
PLANET_TONE_STEPS = [0.38, 0.62]   # most of the sea is the middle tone: a few wide patches
PLANET_SMOOTH = 0.14        # how softly two continents melt together (smooth max)


def _smoothstep(t):
    t = min(1.0, max(0.0, t))
    return t * t * (3 - 2 * t)


def planet_mask(d, seed=7):
    """Above 0 on land, below on the sea: round continents, their coasts gently warped, two that
    touch melting into one curve instead of a crease."""
    warp = [d[k] + PLANET_WARP * (fbm(d[0] * 1.7 + k * 9, d[1] * 1.7, d[2] * 1.7, seed + 4 + k, 3) - 0.5)
            for k in range(3)]
    total = 0.0
    for c, size, weight in PLANET_LANDS:
        c = unit(c)
        gap = math.sqrt(sum((warp[k] - c[k]) ** 2 for k in range(3)))
        total += math.exp((1 - gap / size) * weight / PLANET_SMOOTH)
    return PLANET_SMOOTH * math.log(total)


def contour_cut(dirs, faces, field, steps=8, snap=0.25):
    """Splits every triangle the contour field = 0 (the coast, or a step between two tones)
    crosses along it, so the boundary is a smooth line instead of the triangles' zigzag. A corner that the coast passes
    close by is moved onto it instead of cut off, so no thin sliver (with its dark, bent normal)
    is left along the shore. Returns (dirs, faces, sides): the side of each face is True on land."""
    dirs = [list(d) for d in dirs]
    values = [field(d) for d in dirs]

    def sign(i):
        return 0 if values[i] == 0 else (1 if values[i] > 0 else -1)

    def crossing_at(a, b):
        """The point where the coast crosses edge a-b, and how far along it from a (0..1)."""
        lo, hi = (a, b) if values[a] < 0 else (b, a)
        t0, t1 = 0.0, 1.0
        for _ in range(steps):              # bisection on the true field, from sea to land
            t = (t0 + t1) / 2
            d = unit([dirs[lo][k] + (dirs[hi][k] - dirs[lo][k]) * t for k in range(3)])
            if field(d) < 0:
                t0 = t
            else:
                t1 = t
        t = (t0 + t1) / 2
        d = unit([dirs[lo][k] + (dirs[hi][k] - dirs[lo][k]) * t for k in range(3)])
        return d, (t if lo == a else 1 - t)

    edges = set()
    for face in faces:
        for n in range(3):
            a, b = face[n], face[(n + 1) % 3]
            edges.add((min(a, b), max(a, b)))
    for a, b in sorted(edges):              # snap the corners the coast nearly touches
        if sign(a) * sign(b) < 0:
            d, t = crossing_at(a, b)
            if t < snap:
                dirs[a], values[a] = d, 0.0
            elif t > 1 - snap:
                dirs[b], values[b] = d, 0.0

    crossing = {}

    def point(a, b):
        key = (min(a, b), max(a, b))
        if key not in crossing:
            crossing[key] = len(dirs)
            dirs.append(crossing_at(a, b)[0])
            values.append(0.0)
        return crossing[key]

    out, sides = [], []
    for face in faces:
        signs = [sign(i) for i in face]
        if not (1 in signs and -1 in signs):
            out.append(list(face))
            sides.append(1 in signs or -1 not in signs)
            continue
        if 0 in signs:                      # one corner on the coast: cut the opposite edge
            n = signs.index(0)
            z, b, c = face[n], face[(n + 1) % 3], face[(n + 2) % 3]
            x = point(b, c)
            out += [[z, b, x], [z, x, c]]
            sides += [sign(b) > 0, sign(c) > 0]
            continue
        for turn in range(3):               # the corner alone on its side comes first
            if signs[turn] != signs[(turn + 1) % 3] and signs[turn] != signs[(turn + 2) % 3]:
                break
        a, b, c = face[turn], face[(turn + 1) % 3], face[(turn + 2) % 3]
        ab, ac = point(a, b), point(a, c)
        alone = signs[turn] > 0
        out += [[a, ab, ac], [ab, b, c], [ab, c, ac]]
        sides += [alone, not alone, not alone]
    return dirs, out, sides


def build_planet(radius=24, seed=7):
    """The home planet, a ball of plasticine: a blue sea and a few round green
    continents that stand a little over it with a soft rounded rim, the coast a clean curve; the sea
    keeps the small dents of pressed clay."""
    def top(d):
        m = planet_mask(d, seed)
        rise = PLANET_LAND_RISE * _smoothstep(m / PLANET_BEVEL)
        swell = fbm(d[0] * 3, d[1] * 3, d[2] * 3, seed + 8, 2) - 0.5
        pit = fbm(d[0] * 22, d[1] * 22, d[2] * 22, seed + 2, 2) - 0.5
        if m > 0:                              # the clay of the land, pressed lightly
            return radius + rise + swell * 0.3 + pit * 0.16 * _smoothstep(m / PLANET_BEVEL)
        dent = fbm(d[0] * 9, d[1] * 9, d[2] * 9, seed + 11, 2) - 0.5
        calm = _smoothstep(-m / PLANET_SHORE)  # the dents fade out towards the coast
        return radius + swell * 0.18 + (pit * 0.34 + dent * 0.22) * calm   # the sea: pressed clay

    def tone(d):
        return fbm(d[0] * 1.8, d[1] * 1.8, d[2] * 1.8, seed + 6, 2)

    dirs, faces = icosphere(5)
    for step in PLANET_TONE_STEPS:           # the tones first, the coast last (it stays exact)
        dirs, faces, _ = contour_cut(dirs, faces, lambda d, step=step: tone(d) - step)
    dirs, faces, sides = contour_cut(dirs, faces, lambda d: planet_mask(d, seed))

    def sea(face):
        middle = unit([sum(dirs[i][k] for i in face) for k in range(3)])
        return PLANET_SEA_TONES[sum(tone(middle) > step for step in PLANET_TONE_STEPS)]

    mesh = mesh_lib.Mesh()
    mesh.verts = [[c * top(d) for c in d] for d in dirs]
    mesh.faces = faces
    mesh.colours = [kit.PLANET_LAND if land else sea(face) for face, land in zip(faces, sides)]
    return mesh


def build_clouds(radius=28, seed=3):
    """The planet's clouds: flat puffs round a shell over it, white on top and greyer below."""
    rnd = random.Random(seed)
    mesh = mesh_lib.Mesh()
    n_blobs = 9
    for n in range(n_blobs):                 # fibonacci sphere → spread, then jitter
        z = 1 - 2 * (n + .5) / n_blobs
        a = n * math.pi * (3 - math.sqrt(5)) + rnd.uniform(-.4, .4)
        r = math.sqrt(1 - z * z)
        c = (r * math.cos(a), r * math.sin(a), z)
        for _ in range(rnd.choice((1, 2, 2, 3))):          # puffs of one cloud
            v = [rnd.gauss(0, 1) for _ in range(3)]
            nrm = unit([c[i] + v[i] * .13 for i in range(3)])
            rt, rr = rnd.uniform(2.2, 3.6) * 1.8, rnd.uniform(1.2, 1.7) * 1.5
            turn = kit.frame(nrm, (0, 0, 1) if abs(nrm[2]) < 0.9 else (1, 0, 0))
            s = kit.SCALE
            puff = mesh_lib.shape_mesh(dict(kind="ell", c=[q * radius * s for q in nrm], h=(rt * s, rt * s, rr * s),
                                            r=0, color=kit.WHITE, rot=turn))
            for n_face, face in enumerate(puff.faces):     # the underside in shade
                mid = [sum(puff.verts[i][k] for i in face) / len(face) - nrm[k] * radius for k in range(3)]
                if sum(mid[k] * nrm[k] for k in range(3)) < -0.3:
                    puff.colours[n_face] = kit.PLASTER
            mesh.extend(puff)
    return mesh


def build_star(radius=20, seed=5):
    """The star: a glowing ball, yellow with patches of amber, fire and pale glow."""
    def colour_of(d):
        p = [c * radius for c in d]
        n = fbm(p[0] * .16, p[1] * .16, p[2] * .16, seed, 4)
        spot = fbm(p[0] * .35, p[1] * .35, p[2] * .35, seed + 7, 2)
        if n > 0.62:
            return kit.FIRE
        if n > 0.5:
            return kit.AMBER
        if spot > 0.64:
            return kit.GLOW
        return kit.YELLOW

    return round_body(4, lambda d: radius, colour_of)


# ------------------------------------------------------------------ gate

def build_gate(radius=18, tube=2.6, keystones=8):
    """The stone ring standing across the flight axis (x): a torus in the y-z plane, its stone
    mottled, with fat keystones round it and a rune on both faces of each."""
    mesh = mesh_lib.Mesh()
    rings, segments = 96, 14
    for i in range(rings):
        for j in range(segments):
            quad = []
            for di, dj in ((0, 0), (1, 0), (1, 1), (0, 1)):
                a, b = 2 * math.pi * (i + di) / rings, 2 * math.pi * (j + dj) / segments
                wob = tube + 0.5 * (fbm(math.cos(a) * 3, math.sin(a) * 3, b, 4, 2) - .5)
                ring = radius + wob * math.cos(b)
                quad.append([wob * math.sin(b) / .85, ring * math.cos(a), ring * math.sin(a)])
            a = 2 * math.pi * (i + .5) / rings
            t = fbm(math.cos(a) * 4, math.sin(a) * 4, j * .4, 9, 2)
            mesh.add(quad, [[0, 1, 2, 3]], kit.ROCK if t > .45 else kit.ROCK_DARK)
    boxes = []
    for n in range(keystones):
        a = n * 2 * math.pi / keystones
        turn = ((1, 0, 0), (0, math.cos(a), -math.sin(a)), (0, math.sin(a), math.cos(a)))
        stone = [dict(kit.box(0, 0, -4.6, 7.2, 8.8, 9.2, kit.ROCK_DARK if n % 2 else kit.STONE_SAND, 3.2))]
        boxes += kit.posed(stone, turn, 0, 0, 0)
        boxes[-1]["c"] = (0, radius * math.cos(a) * kit.SCALE, radius * math.sin(a) * kit.SCALE)
        colour = (kit.RUNE_BLUE, kit.RUNE_CYAN)[n % 2]
        for side in (1, -1):                    # a round rune set in both faces of the stone
            boxes.append(kit.shape("cyl", side * 3.7, radius * math.cos(a), radius * math.sin(a), 1.4, 4.4, 4.4, colour, 0.5))
    shapes(boxes, mesh)
    return mesh, None


# ------------------------------------------------------------------ writing

def write_model(name, display, boxes=None):
    folder = os.path.join(OUT, name)
    os.makedirs(folder, exist_ok=True)
    with open(os.path.join(folder, "data.json"), "w") as f:
        json.dump({"id": "space_" + name, "name": display, "kind": "mesh"}, f, indent=2)
        f.write("\n")
    if boxes:
        with open(os.path.join(folder, "parts.json"), "w") as f:
            json.dump({"model": "space_" + name, "asset": "space/" + name, "kind": "mesh",
                       "voxels": {"per_tile": 128, "per_block": 85}, "parts": kit.parts_of(boxes)},
                      f, separators=(",", ":"))


def models():
    """name → (display name, builder → Mesh or (Mesh, pieces))."""
    out = {"ship": ("Ship", build_ship)}
    for n in METEORS:
        out[n] = ("Meteor " + n[-1].upper(), lambda n=n: build_meteor(n))
    out.update(planet_home=("Home planet", build_planet), planet_clouds=("Planet clouds", build_clouds),
               star=("Star", build_star), gate=("Gate", build_gate))
    return out


def build(name):
    """The Mesh of a model, its source files written beside its sprite folder."""
    display, builder = models()[name]
    made = builder()
    mesh, boxes = made if isinstance(made, tuple) else (made, None)
    write_model(name, display, boxes)
    return mesh


def main():
    for name in sys.argv[1:] or models():
        mesh = build(name)
        print(f"{name:14} {len(mesh.faces):6} faces")


if __name__ == "__main__":
    main()
