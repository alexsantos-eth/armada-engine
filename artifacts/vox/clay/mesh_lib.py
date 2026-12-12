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
# its columns the shape's own axes), `shear` (3 x 3, applied in the shape's own axes before `rot`:
# what slants a brick) and `body` (a rounded solid, see Body, in the shape's own frame: what it
# keeps of the brick, so a brick cut from a canopy or a nose follows its curve). Lengths below are in voxels; Blender gets the model's (x, −y, z), as
# vox_render.py's scene has it (x down-right on screen, y down-left).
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


def _crisp_steps(half, r, middle):
    """Where a crisp box's faces are cut along one axis (from -1 to 1): three cuts across each
    rounded edge and `middle` across the flat between, so its edges stay round and its faces flat."""
    t = min(r / half, 1.0)
    edge = [-1 + t * k / 3 for k in range(4)]
    flat = [edge[-1] + (2 - 2 * t) * k / middle for k in range(1, middle)]
    return edge + flat + [-x for x in reversed(edge)]


def rounded_box(half, r, n=None, crisp=0):
    """(vertices, quads) of a box with round edges, centred: a cube's faces cut into n x n quads,
    each point pushed onto the box shrunk by r and then r out again. With `crisp` the cuts follow
    the round edges instead (crisp quads across the flat of each face), so the faces stay flat
    under smooth shading: the ship's bricks."""
    r = max(min(r, *half), 1e-3)
    n = n or max(3, min(8, round(max(half) / 2.5)))
    steps = [_crisp_steps(h, r, crisp) if crisp else [-1 + 2 * k / n for k in range(n + 1)] for h in half]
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
            for i in range(len(steps[a]) - 1):
                for j in range(len(steps[b]) - 1):
                    quad = []
                    for di, dj in ((0, 0), (1, 0), (1, 1), (0, 1)):
                        p = [0.0, 0.0, 0.0]
                        p[axis] = sign
                        p[a] = steps[a][i + di]
                        p[b] = steps[b][j + dj]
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


def shape_mesh(b, mesh=None, sharp=False):
    """The mesh of one shape of the kit (see the header), added to `mesh` (a new one if none).
    `sharp` keeps a box's edges hard (the bare cell under a terrain block)."""
    mesh = mesh or Mesh()
    half = [v / SCALE for v in b["h"]]
    centre = [v / SCALE for v in b["c"]]
    r = b.get("r", 0) / SCALE
    least = 1e-3 if sharp else MIN_EDGE
    kind = b.get("kind")
    if kind == "ell":
        verts, faces = ellipsoid(half)
    elif kind == "cyl":
        verts, faces = cylinder(half, max(r, least))
    else:
        crisp = ((10 if b["body"].get("plane") else 6) if b.get("body") else 1) if b.get("crisp") else 0
        verts, faces = rounded_box(half, max(r, least), 1 if sharp else None, crisp)
    shear, rot, body = b.get("shear"), b.get("rot"), b.get("body")
    if body:            # a brick cut from a rounded solid: its outside follows the solid's curve
        body = Body([v / SCALE for v in body["c"]], [v / SCALE for v in body["h"]], tuple(body["ex"]),
                    body["ey"], body["ez"])
        body.plane = b["body"].get("plane")     # pulled in only along these axes: seams keep their line
        if b["body"].get("keep"):       # pulled toward its own nearest point, so it never crosses a neighbour
            anchor = [min(max(body.c[a], -half[a]), half[a]) for a in range(3)]
            body.anchor = anchor if body.f(anchor) < 1 else None
    out = []
    for p in verts:
        if body:
            p = body.pull_in(p)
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
        self.anchor = None
        self.plane = None

    def f(self, p):
        d = [p[a] - self.c[a] for a in range(3)]
        ex = self.ex[1] if d[0] > 0 else self.ex[0]
        return abs(d[0] / self.h[0]) ** ex + abs(d[1] / self.h[1]) ** self.ey + abs(d[2] / self.h[2]) ** self.ez

    def pull_in(self, p):
        if self.f(p) <= 1:
            return p
        c = self.anchor or self.c
        axes = self.plane or range(3)
        lo, hi = 0.0, 1.0
        for _ in range(24):
            mid = (lo + hi) / 2
            if self.f([c[a] + (p[a] - c[a]) * mid if a in axes else p[a] for a in range(3)]) <= 1:
                lo = mid
            else:
                hi = mid
        return [c[a] + (p[a] - c[a]) * lo if a in axes else p[a] for a in range(3)]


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


def clip(verts, faces, planes):
    """Cuts a convex solid (vertices, faces) by `planes`, each (axis, at, sign), keeping the side
    where sign · (p[axis] − at) ≤ 0, and closes every cut with a flat cap: what a terrain block
    keeps of the shapes that run on into its neighbours. Returns ([], []) if nothing is left."""
    for axis, at, sign in planes:
        d = [sign * (v[axis] - at) for v in verts]
        if max(d) <= 1e-9:
            continue
        if min(d) >= -1e-9:
            return [], []
        verts, cuts, out = list(verts), {}, []

        def cut(i, j):
            key = (min(i, j), max(i, j))
            if key not in cuts:
                t = d[i] / (d[i] - d[j])
                cuts[key] = len(verts)
                verts.append([verts[i][k] + (verts[j][k] - verts[i][k]) * t for k in range(3)])
            return cuts[key]

        on = set()
        for face in faces:
            kept = []
            for k, i in enumerate(face):
                j = face[(k + 1) % len(face)]
                if d[i] <= 1e-9:
                    kept.append(i)
                    if d[i] >= -1e-9:
                        on.add(i)
                if (d[i] < -1e-9 and d[j] > 1e-9) or (d[i] > 1e-9 and d[j] < -1e-9):
                    kept.append(cut(i, j))
            if len(kept) >= 3:
                out.append(kept)
        ring = list(on | set(cuts.values()))
        if len(ring) >= 3:
            a, b = (axis + 1) % 3, (axis + 2) % 3
            ca = sum(verts[i][a] for i in ring) / len(ring)
            cb = sum(verts[i][b] for i in ring) / len(ring)
            ring.sort(key=lambda i: math.atan2(verts[i][b] - cb, verts[i][a] - ca))
            out.append(ring if sign > 0 else ring[::-1])
        used = sorted({i for face in out for i in face})
        index = {i: n for n, i in enumerate(used)}
        verts, faces = [verts[i] for i in used], [[index[i] for i in face] for face in out]
    return verts, faces


def solid(boxes, planes=(), sharp=False, own=None):
    """The mesh of the shapes, each cut by `planes` (see clip) and by the planes `own(shape)`
    gives it, in voxels."""
    mesh = Mesh()
    for b in boxes:
        part = shape_mesh(b, sharp=sharp)
        verts, faces = clip(part.verts, part.faces, list(planes) + list(own(b) if own else ()))
        if faces:
            mesh.add(verts, faces, b["color"])
    return mesh


def prism(outline, z0, z1, colour, mesh=None):
    """An upright prism over a closed outline [(x, y), …] in voxels, from z0 to z1: a patch of
    the ground (a path's bed, a puddle) as a solid, or the cutter that sinks one."""
    mesh = mesh or Mesh()
    n = len(outline)
    verts = [[x, y, z0] for x, y in outline] + [[x, y, z1] for x, y in outline]
    faces = [list(range(n))[::-1], list(range(n, 2 * n))]
    faces += [[k, (k + 1) % n, n + (k + 1) % n, n + k] for k in range(n)]
    mesh.add(verts, faces, colour)
    return mesh


def outlines(inside, lo, hi, step=1.0, blur=1.2):
    """The closed outlines, in voxels, of the region where `inside(x, y)` holds over the square
    lo..hi: the region sampled every `step`, softened by a blur of `blur` voxels and traced at
    the half way mark (marching squares), so its rim is a smooth curve, not a staircase. The
    square's border counts as outside, so every outline closes."""
    import numpy as np
    n = int(round((hi - lo) / step)) + 1
    xs = [lo + i * step for i in range(n)]
    field = np.zeros((n + 2, n + 2))
    for i, x in enumerate(xs):
        for j, y in enumerate(xs):
            field[i + 1, j + 1] = 1.0 if inside(x, y) else 0.0
    if blur:
        radius = max(1, int(math.ceil(blur * 2 / step)))
        kernel = np.exp(-0.5 * (np.arange(-radius, radius + 1) * step / blur) ** 2)
        kernel /= kernel.sum()
        for axis in (0, 1):
            field = np.apply_along_axis(lambda row: np.convolve(row, kernel, mode="same"), axis, field)
        field[0, :] = field[-1, :] = field[:, 0] = field[:, -1] = 0
    at = lambda i, j: (lo + (i - 1) * step, lo + (j - 1) * step)       # noqa: E731
    segments = {}

    def point(a, b):
        (i0, j0), (i1, j1) = a, b
        v0, v1 = field[i0, j0], field[i1, j1]
        t = (0.5 - v0) / (v1 - v0)
        p0, p1 = at(i0, j0), at(i1, j1)
        return (round(float(p0[0] + (p1[0] - p0[0]) * t), 6), round(float(p0[1] + (p1[1] - p0[1]) * t), 6))

    for i in range(n + 1):
        for j in range(n + 1):
            corners = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
            bits = [field[c] > 0.5 for c in corners]
            if all(bits) or not any(bits):
                continue
            # the edges of the square the outline crosses, walked with the inside on the left
            crossings = []
            for k in range(4):
                a, b = corners[k], corners[(k + 1) % 4]
                if bits[k] != bits[(k + 1) % 4]:
                    crossings.append((k, point(a, b)))
            if len(crossings) == 2:
                pairs = [(crossings[0], crossings[1])]
            else:                                     # a saddle: keep the inside joined
                pairs = [(crossings[0], crossings[1]), (crossings[2], crossings[3])] if bits[0] \
                    else [(crossings[1], crossings[2]), (crossings[3], crossings[0])]
            for (ka, pa), (kb, pb) in pairs:
                # going from the edge where inside turns outside to the one where it comes back
                if bits[ka]:
                    segments[pb] = pa
                else:
                    segments[pa] = pb
    loops = []
    while segments:
        start, nxt = segments.popitem()
        loop = [start, nxt]
        while nxt in segments:
            nxt = segments.pop(nxt)
            loop.append(nxt)
        if loop[-1] == loop[0]:
            loop.pop()
        if len(loop) >= 3:
            loops.append(loop)
    return loops


# ------------------------------------------------------------------------------ Blender

def _linear(c):
    c /= 255
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def material(colour, glow=0.0, hard=False):
    """The clay of a colour; `hard` is flat matte paint, no sheen and no grain (a bare cell)."""
    import bpy
    import vox_render as vr
    r, g, b = (int(colour[k:k + 2], 16) for k in (1, 3, 5))
    rgba = (_linear(r), _linear(g), _linear(b), 1)
    mat = bpy.data.materials.new(colour)
    mat.use_nodes = True
    shader = mat.node_tree.nodes["Principled BSDF"]
    shader.inputs["Base Color"].default_value = rgba
    import vox_prefabs
    glass = colour.lower() == vox_prefabs.GLASS.lower() and not hard      # the ship's canopy: glossy
    shader.inputs["Roughness"].default_value = 1 if hard else 0.25 if glass else vr.CLAY_ROUGHNESS
    for name in ("Specular IOR Level", "Specular"):
        if name in shader.inputs:
            shader.inputs[name].default_value = 0 if hard else 0.5 if glass else vr.CLAY_SHEEN
    if not hard:
        vr.clay_surface(mat, shader, rgba)
    if glow:
        shader.inputs["Emission Color"].default_value = rgba
        shader.inputs["Emission Strength"].default_value = glow
    return mat


def blender_object(mesh, name="model", cut=True, glow=None, materials=None, hard=False, wobble=True):
    """One Blender object of `mesh`, cut at the ground (z = 0) when `cut`, in the scene's axes and
    squeezed in height like vox_render.py's models, with the clay finish. `glow` maps a colour to
    its emission strength; `materials` maps a colour to a ready material. `hard` is the bare cell
    under a terrain block: flat paint, flat faces, no unevenness. Without `wobble` the clay's
    unevenness is left to add_wobble (after boolean has cut the object)."""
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
            data.materials.append(materials.get(colour) or material(colour, glow.get(colour.lower(), 0.0), hard))
    data.polygons.foreach_set("material_index", [slots[c] for c in mesh.colours])
    bm = bmesh.new()
    bm.from_mesh(data)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    if cut:
        geom = bm.verts[:] + bm.edges[:] + bm.faces[:]
        bmesh.ops.bisect_plane(bm, geom=geom, plane_co=(0, 0, 0), plane_no=(0, 0, 1), clear_inner=True)
    bm.to_mesh(data)
    bm.free()
    data.polygons.foreach_set("use_smooth", [not hard] * len(data.polygons))
    data.update()
    obj = bpy.data.objects.new(name, data)
    bpy.context.collection.objects.link(obj)
    if wobble and not hard:
        add_wobble(obj)
    obj.scale = (1, 1, 1 if os.environ.get("VOX_VIEW") == "front" else vr.Z_SQUEEZE)   # the HUD icons are seen level: no squash
    return obj


def add_wobble(obj):
    """The hand-pressed unevenness of clay, as a modifier over the object's surface."""
    import bpy
    import vox_render as vr
    clouds = bpy.data.textures.new(obj.name + "_wobble", "CLOUDS")
    clouds.noise_scale = vr.CLAY_WOBBLE_SIZE
    wobble = obj.modifiers.new("wobble", "DISPLACE")
    wobble.texture, wobble.texture_coords = clouds, "GLOBAL"
    wobble.strength, wobble.mid_level = WOBBLE, 0.5


def _bake(obj):
    """Applies the object's modifiers to its mesh for good."""
    import bpy
    baked = bpy.data.meshes.new_from_object(obj.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    obj.modifiers.clear()
    old = obj.data
    obj.data = baked
    bpy.data.meshes.remove(old)
    baked.polygons.foreach_set("use_smooth", [True] * len(baked.polygons))


def fuse(obj):
    """Melts the object's overlapping and touching shapes into one solid (an exact boolean union
    of the object with itself), so two boxes side by side read as one block, not two with a
    groove between them. Every face keeps its shape's colour."""
    boolean = obj.modifiers.new("fuse", "BOOLEAN")
    boolean.operation, boolean.solver, boolean.operand_type = "UNION", "EXACT", "COLLECTION"
    boolean.use_self = True
    _bake(obj)


def paint(obj, boxes=(), extra=None, only=None):
    """Gives each face of the object the colour of what lies just under it: `extra(point)` first
    (a colour or None), then the last of the axis-aligned `boxes` (kit shapes) that holds the
    point, as the voxel route let a later shape paint over an earlier one; failing both, the
    colour it has. `only(poly)` limits it to some faces. Points are in voxels, model axes."""
    import numpy as np
    data = obj.data
    slots = {m.name.split(".")[0].lower(): n for n, m in enumerate(data.materials)}

    def slot(colour):
        key = colour.lower()
        if key not in slots:
            data.materials.append(material(colour))
            slots[key] = len(data.materials) - 1
        return slots[key]

    polys = [p for p in data.polygons if not only or only(p)]
    if not polys:
        return
    points = np.array([[(p.center - p.normal * 0.6)[k] for k in range(3)] for p in polys])
    points[:, 1] *= -1                                       # the scene's y is the model's −y
    index = np.array([p.material_index for p in polys])
    for b in boxes:                                          # a box with its edges rounded by r
        centre, half = np.array(b["c"]) / SCALE, np.array(b["h"]) / SCALE
        r = min(b.get("r", 0) / SCALE, *half)
        q = np.maximum(np.abs(points - centre) - (half - r), 0)
        inside = np.sqrt((q * q).sum(axis=1)) <= r + 0.05
        index[inside] = slot(b["color"])
    if extra:
        for n, point in enumerate(points):
            colour = extra(point)
            if colour:
                index[n] = slot(colour)
    every = [p.material_index for p in data.polygons]
    for p, i in zip(polys, index):
        every[p.index] = int(i)
    data.polygons.foreach_set("material_index", every)
    data.update()


def melt(obj):
    """The clay finish of a mass of hard shapes (a terrain block, a flight of stairs): the shapes
    are rebuilt as one closed skin and smoothed, as wet clay pressed together, so boxes side by
    side read as one block with soft edges instead of shapes with a groove between them. Every
    face of the skin takes the colour of the shape surface nearest to it (paint can do better
    for boxes)."""
    from mathutils.bvhtree import BVHTree
    import vox_render as vr
    source = BVHTree.FromPolygons([v.co[:] for v in obj.data.vertices], [p.vertices[:] for p in obj.data.polygons])
    colours = [p.material_index for p in obj.data.polygons]
    remesh = obj.modifiers.new("skin", "REMESH")
    remesh.mode, remesh.voxel_size, remesh.adaptivity = "VOXEL", vr.CLAY_SKIN, 0
    smooth = obj.modifiers.new("smooth", "SMOOTH")
    smooth.factor, smooth.iterations = 0.5, vr.CLAY_SMOOTH
    _bake(obj)
    index = []
    for poly in obj.data.polygons:
        hit = source.find_nearest(poly.center - poly.normal * 0.3)
        index.append(colours[hit[2]] if hit[2] is not None else 0)
    obj.data.polygons.foreach_set("material_index", index)
    obj.data.update()


def boolean(obj, other, operation="DIFFERENCE"):
    """Cuts the solid `other` (a Mesh) out of `obj` for good, or with "INTERSECT" keeps only what
    lies inside it: the walls a cut opens take `other`'s colours (a path's bed sunk into the lawn)."""
    import bpy
    tool = blender_object(other, name=obj.name + "_tool", cut=False, wobble=False)
    tool.hide_render = True
    mod = obj.modifiers.new("cut", "BOOLEAN")
    mod.operation, mod.object, mod.solver = operation, tool, "EXACT"
    mod.use_self = True
    mod.material_mode = "TRANSFER"
    _bake(obj)
    data = tool.data
    bpy.data.objects.remove(tool)
    bpy.data.meshes.remove(data)


def join(obj, mesh):
    """Adds the faces of `mesh` (a Mesh) to the object, in its colours."""
    import bpy
    other = blender_object(mesh, name=obj.name + "_more", cut=False, wobble=False)
    with bpy.context.temp_override(active_object=obj, selected_editable_objects=[obj, other],
                                   object=obj, selected_objects=[obj, other]):
        bpy.ops.object.join()


def box_mesh(lo, hi):
    """A plain box from corner `lo` to corner `hi` (voxels, model axes), as a Mesh."""
    return prism([(lo[0], lo[1]), (hi[0], lo[1]), (hi[0], hi[1]), (lo[0], hi[1])], lo[2], hi[2], "#ffffff")


def glows():
    """The palette's glowing colours (vox_prefabs.GLOWING) and their strength."""
    import vox_prefabs
    return {c.lower(): s for c, s in getattr(vox_prefabs, "GLOWING", {}).items()}


def render(boxes, tiles, sprite, samples=96, extra=()):
    """Renders the boxes onto the template canvas of `tiles` as `sprite`, and beside it its normal
    map, in vox_render.py's scene. `extra` are more ready objects for the scene."""
    import bpy
    bpy.ops.wm.read_factory_settings(use_empty=True)
    objects = [blender_object(mesh_of(boxes), glow=glows())] if boxes else []
    objects += [make() for make in extra]
    shoot(objects, tiles, sprite, samples)


def shoot(objects, tiles, sprite, samples=96):
    """Renders the scene's `objects` onto the template canvas of `tiles` as `sprite`, then turns
    them into their normal map and renders that beside it."""
    import bpy
    import vox_render as vr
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
