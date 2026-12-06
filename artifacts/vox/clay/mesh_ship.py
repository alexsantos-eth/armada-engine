#!/usr/bin/env python3
# mesh_ship.py — the crashed ship of the player's spawn, built from its own pieces as Blender meshes
# (not voxels) and rendered onto its asset with the same camera, clay finish and normal map as
# vox_render.py.
#
#   python3 mesh_ship.py                       → lib/assets/building/block_crashed_ship/{sprite,normal}.png
#   python3 mesh_ship.py out.png [--samples N] [--parts]
#
# The reference is a toy ship of studless clay bricks, so every piece is a set of bevelled bricks
# on one grid (SHIP_U voxels), and what a voxel cannot do is done to the bricks themselves:
#   segmented(body, …)   bricks cut from a rounded solid: the outer face of each brick follows the
#                        solid's curve (the canopy's glass bubble, the rounded nose and hull)
#   sheared bricks       slanted ones (the swept wings, the fin leaning back)
#   tyre(…)              tread blocks revolved round the engine's axis, the glow sunk in its back
# The crater round it (slabs, earth, loose bricks) still comes from vox_buildings.py: that .vox is
# rendered in the same scene, and the asset's block.vox (a brick version of the ship) is what the
# shadow volume and parts.json are built from.
#
# Lengths are in voxels in the model's axes (vox_buildings.py): the anchor tile's foot at the
# origin, x down-right and y down-left on screen. Blender's y is the model's −y (vox_render.py).
import math
import os
import sys

import bpy
import bmesh  # noqa: E402  (only importable once bpy is)
from mathutils import Matrix, Vector

import vox_render as vr
from vox_buildings import crash_site_ground
from vox_prefabs import CREAM, FIRE, GLASS, GLOW, PALETTE, RED, SHIP_DARK, SHIP_U, tile_volume, write

U = SHIP_U
GAP = 0.5               # the seam between two bricks
BEVEL = 1.8             # how round a brick's edges are
HERE = os.path.dirname(os.path.abspath(__file__))
ASSET = os.path.join(HERE, "..", "..", "..", "lib", "assets", "building", "block_crashed_ship")


# --------------------------------------------------------------------------------- shapes

def rounded_box(half, r, n=6):
    """(vertices, quads) of a box with round edges, `n` quads along each face edge, centred."""
    inner = [max(h - r, 0.0) for h in half]
    verts, faces, index = [], [], {}

    def vert(p):
        key = tuple(round(c, 6) for c in p)
        if key not in index:
            q = [max(-inner[a], min(inner[a], p[a] * half[a])) for a in range(3)]
            d = Vector([p[a] * half[a] - q[a] for a in range(3)])
            d = d.normalized() * r if d.length > 1e-9 else d
            index[key] = len(verts)
            verts.append(Vector(q) + d)
        return index[key]

    for axis in range(3):
        for sign in (-1, 1):
            a, b = (axis + 1) % 3, (axis + 2) % 3
            for i in range(n):
                for j in range(n):
                    quad = []
                    for di, dj in ((0, 0), (1, 0), (1, 1), (0, 1)):
                        p = [0.0, 0.0, 0.0]
                        p[axis] = sign
                        p[a] = -1 + 2 * (i + di) / n
                        p[b] = -1 + 2 * (j + dj) / n
                        quad.append(vert(p))
                    faces.append(quad if sign > 0 else quad[::-1])
    return verts, faces


class Body:
    """A rounded solid: |dx/a|^e + |dy/b|^e + |dz/c|^e <= 1 round `centre`, its exponents per axis
    (and per side along x, so a nose can be rounder than a tail)."""

    def __init__(self, centre, half, ex=(6, 6), ey=6, ez=6):
        self.c, self.h, self.ex, self.ey, self.ez = Vector(centre), half, ex, ey, ez

    def f(self, p):
        d = p - self.c
        ex = self.ex[1] if d.x > 0 else self.ex[0]
        return (abs(d.x / self.h[0]) ** ex + abs(d.y / self.h[1]) ** self.ey + abs(d.z / self.h[2]) ** self.ez)

    def pull_in(self, p):
        """p if it lies inside, else the point of the surface on the way from the centre to it."""
        if self.f(p) <= 1:
            return p
        lo, hi = 0.0, 1.0
        for _ in range(24):
            mid = (lo + hi) / 2
            if self.f(self.c + (p - self.c) * mid) <= 1:
                lo = mid
            else:
                hi = mid
        return self.c + (p - self.c) * lo


class Ship:
    """The meshes as they are made: vertices, faces and a colour per face, in model axes."""

    def __init__(self):
        self.verts, self.faces, self.colours = [], [], []

    def add(self, verts, faces, colour):
        base = len(self.verts)
        self.verts += verts
        self.faces += [[base + i for i in f] for f in faces]
        self.colours += [colour] * len(faces)

    def brick(self, centre, half, colour, r=BEVEL, body=None, shear=None, n=6):
        """One bevelled brick; `body` pulls the part of it outside that solid onto its surface, `shear`
        (a 3 x 3 Matrix about the brick's centre) slants it."""
        verts, faces = rounded_box([h - GAP / 2 for h in half], r, n)
        centre = Vector(centre)
        out = []
        for v in verts:
            p = (shear @ v if shear else v) + centre
            out.append(body.pull_in(p) if body else p)
        self.add(out, faces, colour)


# --------------------------------------------------------------------------------- pieces

TONES = dict(C=CREAM, R=RED, G=GLASS, D=SHIP_DARK)


def cell(u, v, w):
    """Centre of brick (u, v, w) of the hull's grid: u along the ship (0 the tail), v across."""
    return Vector((64 + (u - 4) * U, 64 + v * U, (w + 0.5) * U))


def hull(ship):
    """The body: 9 bricks long, 5 across, 3 tall, its bricks cut from a solid that is boxy at the tail
    and rounds off into the nose, with a narrow deck on its back."""
    body = Body((64 + 0.5 * U, 64, 1.5 * U), (4.55 * U, 2.55 * U, 1.6 * U), ex=(9, 2.8), ey=5, ez=5)
    layers = [
        [".RRR.", "CCCCC", "CCCCC", "CCCCC", "CCCCC", "CCCCC", "CCCCC", "RCCCR", ".RRR."],
        [".RRR.", "CCCCC", "CCCCC", "RCCCR", "CCCCC", "CCCCC", "CCCCC", "RCCCR", ".RRR."],
        [".RRR.", "CCCCC", "CCCCC", "RRRRR", "CCCCC", "CCCCC", "CCCCC", "RRRRR", ".CCC."],
    ]
    for w, rows in enumerate(layers):
        for u, row in enumerate(rows):
            for i, ch in enumerate(row):
                if ch != ".":
                    ship.brick(cell(u, i - 2, w), (U / 2,) * 3, TONES[ch], body=body)
    deck = Body((64 - 3 * U, 64, 3.1 * U), (1.7 * U, 1.6 * U, 1.0 * U), ex=(6, 6), ey=4, ez=4)
    for u, row in enumerate([".RRR.", ".CRC.", "RRRRR"]):
        for i, ch in enumerate(row):
            if ch != ".":
                ship.brick(cell(u, i - 2, 3), (U / 2,) * 3, TONES[ch], body=deck if i in (1, 3) or u == 0 else None)


def canopy(ship):
    """The glass bubble over the front half: bricks cut from a rounded dome, so its panes curve."""
    base = 3 * U
    dome = Body((64 + 1.1 * U, 64, base), (2.3 * U, 2.35 * U, 1.75 * U), ex=(2.6, 2.4), ey=2.6, ez=2.2)
    for u in range(-2, 4):
        for v in range(-2, 3):
            for w in range(2):
                c = Vector((64 + 1.1 * U + (u - 0.5) * U, 64 + v * U, base + (w + 0.5) * U))
                if dome.f(c) < 1.15:
                    ship.brick(c, (U / 2 + 0.2,) * 3, GLASS, r=BEVEL * 0.9, body=dome, n=8)


def fin(ship):
    """The tail fin on the deck, a brick thick, leaning back: cream below, red above."""
    lean = Matrix(((1, 0, -0.35), (0, 1, 0), (0, 0, 1)))
    z0 = 4 * U
    for (u, w, ch) in ((0, 0, "C"), (1, 0, "C"), (2, 0, "R"), (-0.35, 1, "R"), (0.65, 1, "R")):
        c = Vector((64 + (u - 4) * U, 64, z0 + (w + 0.5) * U))
        ship.brick(c, (U / 2, U * 0.42, U / 2), TONES[ch], shear=lean)


def wings(ship):
    """A wing each side: four slanted bricks out from the hull, swept back and tipped up a little,
    striped cream, red, cream, red, the last one rounded off."""
    for side in (-1, 1):
        sweep = Matrix(((1, -0.45 * side, 0), (0, 1, 0), (0, 0.1 * side, 1)))
        for k, ch in enumerate("CRCR"):
            for j in range(2):
                y = 64 + side * (2.5 + k + 0.5) * U
                out = (k + 0.5) * U
                c = Vector((64 + (3.5 - j - 4) * U - 0.45 * out, y, 1.65 * U + 0.1 * out))
                tip = k == 3
                ship.brick(c, (U / 2, U / 2, U * 0.34), TONES[ch], r=BEVEL * (1.8 if tip else 1), shear=sweep)


def tyre(ship, centre):
    """An engine: a fat tyre of tread blocks round the ship's axis (x), a dark hub and the glow sunk
    in its back (−x)."""
    cx, cy, cz = centre
    blocks, r0, r1, half, round_ = 10, 9.0, 16.0, 11.0, 3.0
    for k in range(blocks):
        a0, a1 = 2 * math.pi * (k + 0.06) / blocks, 2 * math.pi * (k + 0.94) / blocks
        # a rounded-square profile (radius, axial) revolved from a0 to a1
        profile = []
        for q in range(16):
            t = 2 * math.pi * q / 16
            pr = (r1 - r0) / 2 * math.copysign(abs(math.cos(t)) ** 0.35, math.cos(t))
            pa = half * math.copysign(abs(math.sin(t)) ** 0.35, math.sin(t))
            profile.append(((r0 + r1) / 2 + pr, pa))
        steps, verts, faces = 6, [], []
        for s in range(steps + 1):
            a = a0 + (a1 - a0) * s / steps
            for rr, ax in profile:
                verts.append(Vector((cx + ax, cy + rr * math.cos(a), cz + rr * math.sin(a))))
        for s in range(steps):
            for q in range(16):
                i0, i1 = s * 16 + q, s * 16 + (q + 1) % 16
                faces.append([i0, i1, i1 + 16, i0 + 16])
        cap0 = [q for q in range(16)]
        cap1 = [steps * 16 + q for q in range(16)][::-1]
        faces += [cap0[::-1], cap1[::-1]]
        ship.add(verts, faces, SHIP_DARK)
    ship.brick((cx + 1, cy, cz), (half - 1, r0 + 0.5, r0 + 0.5), SHIP_DARK, r=4)
    for depth, rad, colour in ((2.5, 8.0, FIRE), (2.0, 5.0, GLOW)):
        verts, faces = disc(cx - half + 1.4 - (2.5 - depth), cy, cz, rad, depth)
        ship.add(verts, faces, colour)


def disc(x, y, z, rad, depth, n=24):
    """A short cylinder along x, its back face at x − depth."""
    verts, faces = [], []
    for s in (0, 1):
        for k in range(n):
            a = 2 * math.pi * k / n
            verts.append(Vector((x - depth * s, y + rad * math.cos(a), z + rad * math.sin(a))))
    for k in range(n):
        faces.append([k, (k + 1) % n, n + (k + 1) % n, n + k])
    faces += [list(range(n))[::-1], list(range(n, 2 * n))]
    return verts, faces


def trim(ship):
    """The bar along each flank, red at both ends, and a red hatch at the front."""
    for side in (-1, 1):
        y = 64 + side * (2.5 * U + 2.5)
        ship.brick((64 + 1.6 * U, y, 0.95 * U), (1.2 * U, 3.5, 3.5), CREAM, r=3)
        for end in (-1, 1):
            ship.brick((64 + 1.6 * U + end * 1.45 * U, y, 0.95 * U), (4, 4, 4), RED, r=3)


def build():
    ship = Ship()
    hull(ship)
    canopy(ship)
    fin(ship)
    wings(ship)
    for side in (-1, 1):
        tyre(ship, (64 - 4.1 * U, 64 + side * 3.3 * U, 1.7 * U))
    trim(ship)
    return ship


# --------------------------------------------------------------------------------- render

def to_blender(ship, tilt):
    """One object of the ship, nose dipped by `tilt` about the middle of its plot and cut at the
    ground, in Blender's axes, a material per colour with the clay finish of vox_render.py."""
    pivot = Vector((64, 64, 0))
    turn = Matrix.Rotation(tilt[0], 3, "Y") @ Matrix.Rotation(tilt[1], 3, "X")
    verts = [turn @ (v - pivot) + pivot + Vector((0, 0, tilt[2])) for v in ship.verts]
    mesh = bpy.data.meshes.new("ship")
    mesh.from_pydata([(v.x, -v.y, v.z) for v in verts], [], ship.faces)
    slots = {}
    for colour in ship.colours:
        if colour not in slots:
            slots[colour] = len(slots)
            mesh.materials.append(material(colour))
    mesh.polygons.foreach_set("material_index", [slots[c] for c in ship.colours])
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    geom = bm.verts[:] + bm.edges[:] + bm.faces[:]
    bmesh.ops.bisect_plane(bm, geom=geom, plane_co=(0, 0, 0), plane_no=(0, 0, 1), clear_inner=True)
    bm.to_mesh(mesh)
    bm.free()
    mesh.polygons.foreach_set("use_smooth", [True] * len(mesh.polygons))
    mesh.update()
    obj = bpy.data.objects.new("ship", mesh)
    bpy.context.collection.objects.link(obj)
    clouds = bpy.data.textures.new("ship_wobble", "CLOUDS")
    clouds.noise_scale = vr.CLAY_WOBBLE_SIZE
    wobble = obj.modifiers.new("wobble", "DISPLACE")
    wobble.texture, wobble.texture_coords = clouds, "GLOBAL"
    wobble.strength, wobble.mid_level = vr.CLAY_WOBBLE * 0.5, 0.5
    obj.scale = (1, 1, vr.Z_SQUEEZE)
    return obj


def material(colour):
    r, g, b = (int(colour[k:k + 2], 16) for k in (1, 3, 5))
    rgba = (vr.linear(r), vr.linear(g), vr.linear(b), 1)
    mat = bpy.data.materials.new(colour)
    mat.use_nodes = True
    shader = mat.node_tree.nodes["Principled BSDF"]
    shader.inputs["Base Color"].default_value = rgba
    glass = colour == GLASS
    shader.inputs["Roughness"].default_value = 0.25 if glass else vr.CLAY_ROUGHNESS
    for name in ("Specular IOR Level", "Specular"):
        if name in shader.inputs:
            shader.inputs[name].default_value = 0.5 if glass else vr.CLAY_SHEEN
    vr.clay_surface(mat, shader, rgba)
    if colour in (FIRE, GLOW):
        shader.inputs["Emission Color"].default_value = rgba
        shader.inputs["Emission Strength"].default_value = 3.0 if colour == GLOW else 1.5
    return mat


def ground_model():
    """The crater round the ship, from vox_buildings.py, as vox_render.py would build it."""
    path = "/tmp/crash_site_ground.vox"
    write(path, crash_site_ground(), bounds=tile_volume((2, 2, 2)))
    size, voxels, palette, glow = vr.read_vox(path)
    nx, ny, nz = vr.tiles_of(size)
    model, _, _ = vr.build_mesh(size, voxels, palette, glow, ny, True)
    return model


def main():
    args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else sys.argv[1:]
    samples = int(os.environ.get("VOX_SAMPLES", "96"))
    if "--samples" in args:
        at = args.index("--samples")
        samples = int(args[at + 1])
        del args[at:at + 2]
    parts = "--parts" in args
    if parts:
        args.remove("--parts")
    target = args[0] if args else os.path.join(ASSET, "sprite.png")
    bpy.ops.wm.read_factory_settings(use_empty=True)
    models = [to_blender(build(), (0.0, 0.0, 0.0) if parts else (0.08, 0.04, -3.0))]
    if not parts:
        models.append(ground_model())
    vr.setup_scene(2, 2, 2, samples, lit=False)
    bpy.context.scene.render.filepath = target
    bpy.ops.render.render(write_still=True)
    for model in models:
        vr.show_normals(model)
    bpy.context.scene.render.filepath = vr.normal_path(target)
    bpy.ops.render.render(write_still=True)
    print(f"ok {target}")


if __name__ == "__main__":
    main()
