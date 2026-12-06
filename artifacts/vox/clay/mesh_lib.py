#!/usr/bin/env python3
# mesh_lib.py — the shapes of the kit (vox_prefabs.py) as clay meshes, made straight in Blender
# instead of going through voxels: every box, ellipsoid and cylinder of a piece becomes a smooth
# solid with round edges, turned and slanted as the piece says, so curved and non-rectangular
# pieces keep their true shape.
#
#   import mesh_lib                       (needs the `bpy` pip module, or Blender's Python)
#   mesh_lib.model_object(boxes, tiles)   one Blender object of a model, in vox_render.py's scene axes
#   mesh_lib.render(boxes, tiles, sprite) the sprite and its normal map, as vox_render.py makes them
#
# The geometry half (Mesh, shape_mesh, rounded_box, Body) has no Blender in it, so the generators
# can build and check meshes without it.
#
# A shape is a dict as vox_prefabs.box / shape make it: centre `c`, half sizes `h` and edge radius
# `r` in skill units (SCALE per voxel), `color`, and optionally `kind` ("ell" or "cyl"), `rot` (3 x 3,
# its columns the shape's own axes) and `shear` (3 x 3, applied in the shape's own axes before `rot`:
# what slants a brick). Lengths below are in voxels; Blender gets the model's (x, −y, z), as
# vox_render.py lays out a .vox (x down-right on screen, y down-left).
import math
import os

SCALE = 4                    # skill units per voxel (vox_prefabs.SCALE)
MIN_EDGE = 0.7               # voxels: even a sharp box is pressed clay, its edges a little round
WOBBLE = 0.35                # voxels: the hand-pressed unevenness of the surface


def _v(a):
    return [float(x) for x in a]


def _mul(m, v):
    return [sum(m[i][j] * v[j] for j in range(3)) for i in range(3)]


def _norm(v):
    m = math.sqrt(sum(x * x for x in v)) or 1e-12
    return [x / m for x in v]


class Mesh:
    """Vertices, faces and a colour per face, in the model's axes (voxels)."""

    def __init__(self):
        self.verts, self.faces, self.colours = [], [], []

    def add(self, verts, faces, colour):
        base = len(self.verts)
        self.verts += [_v(p) for p in verts]
        self.faces += [[base + i for i in f] for f in faces]
        self.colours += [colour] * len(faces)

    def extend(self, other):
        base = len(self.verts)
        self.verts += other.verts
        self.faces += [[base + i for i in f] for f in other.faces]
        self.colours += other.colours


def rounded_box(half, r, n=None):
    """(vertices, quads) of a box with round edges, centred: a cube's faces cut into n x n quads,
    each point pushed onto the box shrunk by r and then r out again."""
    r = max(min(r, *half), 1e-3)
    n = n or max(3, min(8, round(max(half) / 2.5)))
    inner = [max(h - r, 0.0) for h in half]
    verts, faces, index = [], [], {}

    def vert(p):
        key = tuple(round(c, 6) for c in p)
        if key not in index:
            point = [p[a] * half[a] for a in range(3)]
            q = [max(-inner[a], min(inner[a], point[a])) for a in range(3)]
            d = [point[a] - q[a] for a in range(3)]
            m = math.sqrt(sum(x * x for x in d))
            d = [x / m * r for x in d] if m > 1e-9 else d
            index[key] = len(verts)
            verts.append([q[a] + d[a] for a in range(3)])
        return index[key]

    for axis in range(3):
        a, b = (axis + 1) % 3, (axis + 2) % 3
        for sign in (-1, 1):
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


def ellipsoid(half, rings=12, segments=20):
    """(vertices, faces) of an ellipsoid with half-axes `half`, centred."""
    verts, faces = [[0, 0, -half[2]]], []
    for i in range(1, rings):
        t = -math.pi / 2 + math.pi * i / rings
        for k in range(segments):
            a = 2 * math.pi * k / segments
            verts.append([half[0] * math.cos(t) * math.cos(a), half[1] * math.cos(t) * math.sin(a), half[2] * math.sin(t)])
    verts.append([0, 0, half[2]])
    top = len(verts) - 1
    for k in range(segments):
        faces.append([0, 1 + (k + 1) % segments, 1 + k])
    for i in range(rings - 2):
        for k in range(segments):
            a, b = 1 + i * segments + k, 1 + i * segments + (k + 1) % segments
            faces.append([a, b, b + segments, a + segments])
    last = 1 + (rings - 2) * segments
    for k in range(segments):
        faces.append([last + k, last + (k + 1) % segments, top])
    return verts, faces


def cylinder(half, r, segments=24, profile=6):
    """(vertices, faces) of a cylinder along x: half-length half[0], radii half[1] and half[2]
    (an elliptic one if they differ), its rims rounded by r."""
    r = max(min(r, half[0], half[1], half[2]), 1e-3)
    ring = []                                    # (axial, radial scale) round the rounded rim
    for side in (-1, 1):
        for q in range(profile + 1):
            t = math.pi / 2 * q / profile
            if side < 0:
                ax, rad = -(half[0] - r) - r * math.cos(t), r * math.sin(t)
            else:
                ax, rad = (half[0] - r) + r * math.sin(t), r * math.cos(t)
            ring.append((ax, rad))
    ring = [(-half[0], 0.0)] + [(ax, (1.0, rad)) for ax, rad in ring] + [(half[0], 0.0)]
    verts, faces = [[-half[0], 0, 0]], []
    for ax, (one, rad) in ring[1:-1]:
        for k in range(segments):
            a = 2 * math.pi * k / segments
            ry, rz = half[1] - r + rad, half[2] - r + rad
            verts.append([ax, ry * math.cos(a), rz * math.sin(a)])
    verts.append([half[0], 0, 0])
    rows, top = len(ring) - 2, len(verts) - 1
    for k in range(segments):
        faces.append([0, 1 + k, 1 + (k + 1) % segments])
    for i in range(rows - 1):
        for k in range(segments):
            a, b = 1 + i * segments + k, 1 + i * segments + (k + 1) % segments
            faces.append([a, a + segments, b + segments, b])
    last = 1 + (rows - 1) * segments
    for k in range(segments):
        faces.append([last + k, top, last + (k + 1) % segments])
    return verts, faces


def shape_mesh(b, mesh=None):
    """The mesh of one shape of the kit (see the header), added to `mesh` (a new one if none)."""
    mesh = mesh or Mesh()
    half = [v / SCALE for v in b["h"]]
    centre = [v / SCALE for v in b["c"]]
    r = b.get("r", 0) / SCALE
    kind = b.get("kind")
    if kind == "ell":
        verts, faces = ellipsoid(half)
    elif kind == "cyl":
        verts, faces = cylinder(half, max(r, MIN_EDGE))
    else:
        verts, faces = rounded_box(half, max(r, MIN_EDGE))
    shear, rot = b.get("shear"), b.get("rot")
    out = []
    for p in verts:
        if shear:
            p = _mul(shear, p)
        if rot:
            p = _mul(rot, p)
        out.append([p[a] + centre[a] for a in range(3)])
    mesh.add(out, faces, b["color"])
    return mesh


class Body:
    """A rounded solid, |dx/a|^e + |dy/b|^e + |dz/c|^e <= 1 round `centre` (voxels), with an exponent
    per axis (and per side along x, so a nose can be rounder than a tail). `pull_in` moves a point
    outside it onto its surface: bricks cut from a body follow its curve (the ship's canopy)."""

    def __init__(self, centre, half, ex=(6, 6), ey=6, ez=6):
        self.c, self.h, self.ex, self.ey, self.ez = _v(centre), half, ex, ey, ez

    def f(self, p):
        d = [p[a] - self.c[a] for a in range(3)]
        ex = self.ex[1] if d[0] > 0 else self.ex[0]
        return abs(d[0] / self.h[0]) ** ex + abs(d[1] / self.h[1]) ** self.ey + abs(d[2] / self.h[2]) ** self.ez

    def pull_in(self, p):
        if self.f(p) <= 1:
            return p
        lo, hi = 0.0, 1.0
        for _ in range(24):
            mid = (lo + hi) / 2
            if self.f([self.c[a] + (p[a] - self.c[a]) * mid for a in range(3)]) <= 1:
                lo = mid
            else:
                hi = mid
        return [self.c[a] + (p[a] - self.c[a]) * lo for a in range(3)]


def upside_down(b, blocks):
    """The shape turned over on the model's footing, z → height − z (what the water reflects)."""
    flip = ((1, 0, 0), (0, 1, 0), (0, 0, -1))
    top = 85 * blocks * SCALE
    out = dict(b, c=(b["c"][0], b["c"][1], top - b["c"][2]))
    rot = b.get("rot") or ((1, 0, 0), (0, 1, 0), (0, 0, 1))
    out["rot"] = [[sum(flip[i][k] * rot[k][j] for k in range(3)) for j in range(3)] for i in range(3)]
    return out


def mesh_of(boxes):
    mesh = Mesh()
    for b in boxes:
        shape_mesh(b, mesh)
    return mesh


# ------------------------------------------------------------------------------ Blender

def _linear(c):
    c /= 255
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def material(colour, glow=0.0):
    import bpy
    import vox_render as vr
    r, g, b = (int(colour[k:k + 2], 16) for k in (1, 3, 5))
    rgba = (_linear(r), _linear(g), _linear(b), 1)
    mat = bpy.data.materials.new(colour)
    mat.use_nodes = True
    shader = mat.node_tree.nodes["Principled BSDF"]
    shader.inputs["Base Color"].default_value = rgba
    shader.inputs["Roughness"].default_value = vr.CLAY_ROUGHNESS
    for name in ("Specular IOR Level", "Specular"):
        if name in shader.inputs:
            shader.inputs[name].default_value = vr.CLAY_SHEEN
    vr.clay_surface(mat, shader, rgba)
    if glow:
        shader.inputs["Emission Color"].default_value = rgba
        shader.inputs["Emission Strength"].default_value = glow
    return mat


def blender_object(mesh, name="model", cut=True, glow=None, materials=None):
    """One Blender object of `mesh`, cut at the ground (z = 0) when `cut`, in the scene's axes and
    squeezed in height like vox_render.py's models, with the clay finish. `glow` maps a colour to
    its emission strength; `materials` maps a colour to a ready material."""
    import bmesh
    import bpy
    import vox_render as vr
    glow, materials = glow or {}, materials or {}
    data = bpy.data.meshes.new(name)
    data.from_pydata([(v[0], -v[1], v[2]) for v in mesh.verts], [], mesh.faces)
    slots = {}
    for colour in mesh.colours:
        if colour not in slots:
            slots[colour] = len(slots)
            data.materials.append(materials.get(colour) or material(colour, glow.get(colour.lower(), 0.0)))
    data.polygons.foreach_set("material_index", [slots[c] for c in mesh.colours])
    bm = bmesh.new()
    bm.from_mesh(data)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    if cut:
        geom = bm.verts[:] + bm.edges[:] + bm.faces[:]
        bmesh.ops.bisect_plane(bm, geom=geom, plane_co=(0, 0, 0), plane_no=(0, 0, 1), clear_inner=True)
    bm.to_mesh(data)
    bm.free()
    data.polygons.foreach_set("use_smooth", [True] * len(data.polygons))
    data.update()
    obj = bpy.data.objects.new(name, data)
    bpy.context.collection.objects.link(obj)
    clouds = bpy.data.textures.new(name + "_wobble", "CLOUDS")
    clouds.noise_scale = vr.CLAY_WOBBLE_SIZE
    wobble = obj.modifiers.new("wobble", "DISPLACE")
    wobble.texture, wobble.texture_coords = clouds, "GLOBAL"
    wobble.strength, wobble.mid_level = WOBBLE, 0.5
    obj.scale = (1, 1, vr.Z_SQUEEZE)
    return obj


def glows():
    """The palette's glowing colours (vox_prefabs.GLOWING) and their strength."""
    import vox_prefabs
    return {c.lower(): s for c, s in getattr(vox_prefabs, "GLOWING", {}).items()}


def render(boxes, tiles, sprite, samples=96, extra=()):
    """Renders the boxes onto the template canvas of `tiles` as `sprite`, and beside it its normal
    map, exactly as vox_render.py renders a .vox. `extra` are more ready objects for the scene."""
    import bpy
    import vox_render as vr
    bpy.ops.wm.read_factory_settings(use_empty=True)
    objects = [blender_object(mesh_of(boxes), glow=glows())] if boxes else []
    objects += [make() for make in extra]
    vr.setup_scene(*tiles, samples, lit=False)
    bpy.context.scene.render.filepath = sprite
    bpy.ops.render.render(write_still=True)
    for obj in objects:
        vr.show_normals(obj)
    bpy.context.scene.render.filepath = vr.normal_path(sprite)
    bpy.ops.render.render(write_still=True)


def export_pieces(pieces, folder):
    """Writes each mesh of `pieces` ({file stem: Mesh}) as `<folder>/<stem>.glb`, in the model's own
    axes turned into glTF's (y up): the kit's pieces as clay meshes, to look at or build with in
    Blender. Lengths stay in voxels."""
    import bpy
    os.makedirs(folder, exist_ok=True)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    materials = {}
    for stem, mesh in pieces.items():
        for colour in set(mesh.colours):
            materials.setdefault(colour, material(colour))
        obj = blender_object(mesh, name=stem, cut=False, materials=materials)
        obj.scale = (1, 1, 1)
        obj.modifiers.clear()
        bpy.ops.object.select_all(action="DESELECT")
        obj.select_set(True)
        bpy.context.view_layer.objects.active = obj
        bpy.ops.export_scene.gltf(filepath=os.path.join(folder, stem + ".glb"), use_selection=True,
                                  export_format="GLB", export_apply=True)
        data = obj.data
        bpy.data.objects.remove(obj)
        bpy.data.meshes.remove(data)
