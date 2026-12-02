#!/usr/bin/env python3
"""space_mesh.py — lib/assets/space/<name>/block.vox → lib/content/space/<name>.mesh (+ manifest.json).

    python3 space_mesh.py [name ...] [--preview]

Per model: voxel skin in Blender (bpy) → the SAME clay recipe as ../clay/vox_render.py (Remesh
VOXEL 0.8 + Smooth 8, constants imported from it) → triangulate → decimate to the tri budget →
per-vertex colour of the nearest voxel with a subtle ambient occlusion multiplied in →
centred on the bounding box, 1 unit = 1 voxel → binary .mesh (format in README.md).

--preview renders each written mesh (Workbench, 512 px) to /tmp/claude-0/space-previews/.

Axes. The .vox model uses the kit axes (+x forward, +z up, +y left; write_vox stores −y, undone
when reading). The .mesh uses engine axes: +x forward, +y up, +z right (right-hand rule, so −z
is left): (x, y, z)_mesh = (x, z, −y)_model.
"""
import json
import os
import struct
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "clay"))
import bpy  # noqa: E402
import bmesh  # noqa: E402
import vox_render  # noqa: E402  (CLAY_SKIN, CLAY_SMOOTH, read_vox: the project's clay recipe)

ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
SRC = os.path.join(ROOT, "lib", "assets", "space")
OUT = os.path.join(ROOT, "lib", "content", "space")
PREVIEWS = "/tmp/claude-0/space-previews"

BUDGET = {"ship": 6000, "planet_home": 12000, "planet_clouds": 4000, "star": 4000,
          "meteor_a": 1500, "meteor_b": 1500, "meteor_c": 1500, "meteor_d": 1500, "gate": 5000}
AO_WINDOW = 5            # voxels: size of the box over which occupancy is averaged
AO_STRENGTH = 0.8        # how fast the shade grows over the flat-surface occupancy
AO_FLAT = 0.34           # occupancy of an open flat surface (no shade at or below it)
AO_MAX = 0.2             # most light the AO may take away: subtle


def load_voxels(path):
    """→ (dict {(x, y, z): (r, g, b)}) in model axes, y un-flipped."""
    size, voxels, palette, _ = vox_render.read_vox(path)
    return {(x, size[1] - 1 - y, z): tuple(palette[i - 1][:3]) for x, y, z, i in voxels}


SIDES = vox_render.SIDES


def voxel_skin(cells):
    """One mesh of the exposed voxel sides (like vox_render.build_mesh, no materials)."""
    verts, index, faces = [], {}, []
    for (x, y, z) in cells:
        for (dx, dy, dz), corners in SIDES:
            if (x + dx, y + dy, z + dz) in cells:
                continue
            face = []
            for cx, cy, cz in corners:
                v = (x + cx, y + cy, z + cz)
                if v not in index:
                    index[v] = len(verts)
                    verts.append(v)
                face.append(index[v])
            faces.append(face)
    mesh = bpy.data.meshes.new("skin")
    mesh.from_pydata(verts, [], faces)
    mesh.update()
    return mesh


def evaluated_copy(obj):
    return bpy.data.meshes.new_from_object(obj.evaluated_get(bpy.context.evaluated_depsgraph_get()))


def clay_mesh(cells, budget):
    """Voxel skin → remesh + smooth (vox_render recipe) → triangles → decimated to the budget."""
    obj = bpy.data.objects.new("model", voxel_skin(cells))
    bpy.context.collection.objects.link(obj)
    remesh = obj.modifiers.new("skin", "REMESH")
    remesh.mode, remesh.voxel_size, remesh.adaptivity = "VOXEL", vox_render.CLAY_SKIN, 0
    smooth = obj.modifiers.new("smooth", "SMOOTH")
    smooth.factor, smooth.iterations = 0.5, vox_render.CLAY_SMOOTH
    tri = obj.modifiers.new("tri", "TRIANGULATE")
    tri.quad_method = "BEAUTY"
    mesh = evaluated_copy(obj)
    obj.modifiers.clear()
    obj.data = mesh
    tris = len(mesh.polygons)
    if tris > budget:
        dec = obj.modifiers.new("decimate", "DECIMATE")
        dec.decimate_type, dec.ratio, dec.use_collapse_triangulate = "COLLAPSE", budget / tris, True
        mesh = evaluated_copy(obj)
    return mesh, tris


def nearest_colour(point, grid, lo):
    """Colour of the voxel nearest to each point (searching within 3 voxels outwards)."""
    cell = np.floor(point).astype(int) - lo
    out = np.full((len(point), 3), -1, np.int16)
    todo = np.ones(len(point), bool)
    offs = sorted(((dx, dy, dz) for dx in range(-3, 4) for dy in range(-3, 4) for dz in range(-3, 4)),
                  key=lambda d: d[0] ** 2 + d[1] ** 2 + d[2] ** 2)
    shape = np.array(grid.shape[:3])
    for d in offs:
        if not todo.any():
            break
        c = cell[todo] + d
        ok = np.all((c >= 0) & (c < shape), axis=1)
        idx = np.where(todo)[0][ok]
        cc = c[ok]
        vals = grid[cc[:, 0], cc[:, 1], cc[:, 2]]
        hit = vals[:, 0] >= 0
        out[idx[hit]] = vals[hit]
        todo[idx[hit]] = False
    out[todo] = 128
    return out


def window_mean(occ, w):
    """Mean of `occ` over a w³ box around every cell (separable cumulative sums)."""
    out = occ.astype(np.float32)
    pad = w // 2
    for axis in range(3):
        padded = np.pad(out, [(pad + 1, pad) if a == axis else (0, 0) for a in range(3)])
        cs = np.cumsum(padded, axis=axis, dtype=np.float64)
        n = out.shape[axis]
        hi = np.take(cs, range(w, w + n), axis=axis)
        lo = np.take(cs, range(0, n), axis=axis)
        out = ((hi - lo) / w).astype(np.float32)
    return out


def bake(mesh, cells):
    """→ positions (model axes, centred), normals, rgba bytes with AO."""
    n = len(mesh.vertices)
    pos = np.empty(n * 3, np.float32)
    nor = np.empty(n * 3, np.float32)
    mesh.vertices.foreach_get("co", pos)
    mesh.vertices.foreach_get("normal", nor)
    pos, nor = pos.reshape(-1, 3), nor.reshape(-1, 3)

    keys = np.array(list(cells.keys()), int)
    pad = 6
    lo = keys.min(axis=0) - pad
    shape = tuple(keys.max(axis=0) - lo + 1 + pad)
    grid = np.full(shape + (3,), -1, np.int16)
    occ = np.zeros(shape, np.float32)
    k = keys - lo
    grid[k[:, 0], k[:, 1], k[:, 2]] = np.array(list(cells.values()), np.int16)
    occ[k[:, 0], k[:, 1], k[:, 2]] = 1
    # the colour lives on the surface the voxels make: sample a little inside it
    rgb = nearest_colour(pos - nor * 0.6, grid, lo)
    dens = window_mean(occ, AO_WINDOW)
    q = np.floor(pos + nor * 1.2).astype(int) - lo
    q = np.clip(q, 0, np.array(shape) - 1)
    d = dens[q[:, 0], q[:, 1], q[:, 2]]
    ao = 1.0 - np.clip((d - AO_FLAT) * AO_STRENGTH, 0, AO_MAX)
    col = np.clip(rgb.astype(np.float32) * ao[:, None], 0, 255).round().astype(np.uint8)
    rgba = np.concatenate([col, np.full((n, 1), 255, np.uint8)], axis=1)

    centre = (pos.min(axis=0) + pos.max(axis=0)) / 2
    return pos - centre, nor, rgba


def to_engine(v):
    """model (x fwd, y left, z up) → engine (x fwd, y up, z right)."""
    return np.stack([v[:, 0], v[:, 2], -v[:, 1]], axis=1)


def write_mesh(path, pos, nor, rgba, indices):
    nv, ni = len(pos), len(indices)
    if nv > 65535:
        raise SystemExit(f"{path}: {nv} vertices do not fit u16 indices")
    n8 = np.clip(np.round(nor * 127), -127, 127).astype(np.int8)
    n8 = np.concatenate([n8, np.zeros((nv, 1), np.int8)], axis=1)
    with open(path, "wb") as f:
        f.write(b"AMSH" + struct.pack("<III", 1, nv, ni))
        f.write(pos.astype("<f4").tobytes())
        f.write(n8.tobytes())
        f.write(rgba.astype(np.uint8).tobytes())
        f.write(indices.astype("<u2").tobytes())


def build(name):
    cells = load_voxels(os.path.join(SRC, name, "block.vox"))
    mesh, before = clay_mesh(cells, BUDGET[name])
    mesh.calc_loop_triangles()
    tri = np.empty(len(mesh.loop_triangles) * 3, np.int32)
    mesh.loop_triangles.foreach_get("vertices", tri)
    pos, nor, rgba = bake(mesh, cells)
    # drop vertices no triangle uses, then renumber
    used = np.unique(tri)
    remap = np.zeros(len(pos), np.int64)
    remap[used] = np.arange(len(used))
    pos, nor, rgba, tri = pos[used], nor[used], rgba[used], remap[tri]
    pos, nor = to_engine(pos), to_engine(nor)
    os.makedirs(OUT, exist_ok=True)
    path = os.path.join(OUT, name + ".mesh")
    write_mesh(path, pos, nor, rgba, tri)
    info = dict(name=name, vertices=int(len(pos)), indices=int(len(tri)), triangles=int(len(tri) // 3),
                radius=round(float(np.linalg.norm(pos, axis=1).max()), 3),
                extent=[round(float(v), 2) for v in (pos.max(axis=0) - pos.min(axis=0))],
                bytes=os.path.getsize(path), skin_triangles=before)
    print(f"{name:14} {info['vertices']:6} verts {info['indices']:6} idx  {info['bytes'] / 1024:7.1f} KB"
          f"  radius {info['radius']:6.2f}  (skin {before} tris)")
    return info


# ------------------------------------------------------------------ preview

def read_mesh(path):
    d = open(path, "rb").read()
    assert d[:4] == b"AMSH"
    _, nv, ni = struct.unpack("<III", d[4:16])
    at = 16
    pos = np.frombuffer(d, "<f4", nv * 3, at).reshape(-1, 3); at += nv * 12
    nor = np.frombuffer(d, np.int8, nv * 4, at).reshape(-1, 4); at += nv * 4
    col = np.frombuffer(d, np.uint8, nv * 4, at).reshape(-1, 4); at += nv * 4
    idx = np.frombuffer(d, "<u2", ni, at)
    return pos, nor, col, idx


def preview(names, size=512):
    from mathutils import Vector
    os.makedirs(PREVIEWS, exist_ok=True)
    for name in names:
        bpy.ops.wm.read_factory_settings(use_empty=True)
        pos, nor, col, idx = read_mesh(os.path.join(OUT, name + ".mesh"))
        # engine → Blender: x fwd, y left (= −z_engine), z up (= y_engine)
        bv = np.stack([pos[:, 0], -pos[:, 2], pos[:, 1]], axis=1)
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(bv.tolist(), [], idx.reshape(-1, 3).tolist())
        mesh.update()
        mesh.polygons.foreach_set("use_smooth", [True] * len(mesh.polygons))
        attr = mesh.color_attributes.new("col", "BYTE_COLOR", "POINT")
        lin = np.where(col[:, :3] / 255 <= .04045, col[:, :3] / 255 / 12.92, ((col[:, :3] / 255 + .055) / 1.055) ** 2.4)
        attr.data.foreach_set("color", np.concatenate([lin, np.ones((len(col), 1))], axis=1).ravel())
        obj = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(obj)
        scene = bpy.context.scene
        scene.render.engine = "BLENDER_WORKBENCH"
        sh = scene.display.shading
        sh.light, sh.color_type = "STUDIO", "VERTEX"
        sh.show_cavity = False
        sh.show_object_outline = False
        scene.render.resolution_x = scene.render.resolution_y = size
        scene.render.film_transparent = False
        world = bpy.data.worlds.new("w"); world.color = (0.02, 0.025, 0.06)
        scene.world = world
        sh.background_type = "WORLD"
        radius = float(np.linalg.norm(pos, axis=1).max())
        views = {"ship": [("back", (-2.7, 0.0, 0.95)), ("front", (2.3, -1.6, 1.0))],
                 "gate": [("front", (2.8, 0.0, 0.4)), ("side", (1.9, -2.0, 0.7))]}.get(
            name, [("view", (-2.4, -1.8, 1.1))])
        cam_data = bpy.data.cameras.new("cam")
        cam_data.lens = 70
        cam = bpy.data.objects.new("cam", cam_data)
        bpy.context.collection.objects.link(cam)
        scene.camera = cam
        for label, d in views:
            cam.location = Vector(d) * radius * 1.35
            cam.rotation_euler = (-cam.location).to_track_quat("-Z", "Y").to_euler()
            scene.render.filepath = os.path.join(PREVIEWS, f"{name}_{label}.png")
            bpy.ops.render.render(write_still=True)
            print("preview", scene.render.filepath)


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    names = args or [n for n in BUDGET if os.path.exists(os.path.join(SRC, n, "block.vox"))]
    infos = []
    for n in names:
        bpy.ops.wm.read_factory_settings(use_empty=True)
        infos.append(build(n))
    manifest_path = os.path.join(OUT, "manifest.json")
    old = {}
    if args and os.path.exists(manifest_path):
        old = {m["name"]: m for m in json.load(open(manifest_path))["meshes"]}
    old.update({i["name"]: i for i in infos})
    with open(manifest_path, "w") as f:
        json.dump({"format": "AMSH", "version": 1, "axes": "x forward, y up, z right",
                   "meshes": [old[k] for k in BUDGET if k in old]}, f, indent=2)
        f.write("\n")
    if "--preview" in sys.argv:
        preview(names)


if __name__ == "__main__":
    main()
