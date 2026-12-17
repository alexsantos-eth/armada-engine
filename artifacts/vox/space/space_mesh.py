#!/usr/bin/env python3
"""space_mesh.py — the space minigame's models (space_models.py) → lib/content/space/<name>.mesh (+ manifest.json).

    python3 space_mesh.py [name ...] [--preview]

Per model: its clay mesh (faces painted in palette colours, 1 unit = 1 voxel) in Blender (bpy) →
triangulated → decimated to the tri budget → a vertex per corner colour, so the colours keep
crisp borders → centred on the bounding box → binary .mesh (format in README.md). It also writes
the model's data.json (and the ship's parts.json, its pieces) in lib/assets/space/<name>/.

--preview renders each written mesh (Workbench, 512 px) to /tmp/claude-0/space-previews/.

Axes. The models use the kit axes (+x forward, +z up, +y left). The .mesh uses engine axes: +x
forward, +y up, +z right (right-hand rule, so −z is left): (x, y, z)_mesh = (x, z, −y)_model.
"""
import json
import os
import struct
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "clay"))
sys.path.insert(0, HERE)
import bpy  # noqa: E402
import space_models  # noqa: E402

ROOT = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
OUT = os.path.join(ROOT, "lib", "content", "space")
PREVIEWS = "/tmp/claude-0/space-previews"

BUDGET = {"ship": 16000, "planet_home": 60000, "planet_clouds": 4000, "star": 4000,
          "meteor_a": 1500, "meteor_b": 1500, "meteor_c": 1500, "meteor_d": 1500, "gate": 5000}


def evaluated_copy(obj):
    return bpy.data.meshes.new_from_object(obj.evaluated_get(bpy.context.evaluated_depsgraph_get()))


def blender_mesh(model, budget):
    """The model's faces as one Blender mesh, a material slot per colour, triangulated and
    decimated to the budget."""
    data = bpy.data.meshes.new("model")
    data.from_pydata(model.verts, [], model.faces)
    colours = sorted(set(model.colours))
    for colour in colours:
        data.materials.append(bpy.data.materials.new(colour))
    slot = {c: n for n, c in enumerate(colours)}
    data.polygons.foreach_set("material_index", [slot[c] for c in model.colours])
    data.update()
    obj = bpy.data.objects.new("model", data)
    bpy.context.collection.objects.link(obj)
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
    return mesh, colours, tris


def bake(mesh, colours):
    """→ positions (model axes, centred), normals, rgba bytes and triangle indices: one vertex per
    corner of a different colour, so two colours meet on a clean edge."""
    mesh.calc_loop_triangles()
    n = len(mesh.vertices)
    pos = np.empty(n * 3, np.float32)
    nor = np.empty(n * 3, np.float32)
    mesh.vertices.foreach_get("co", pos)
    mesh.vertices.foreach_get("normal", nor)
    pos, nor = pos.reshape(-1, 3), nor.reshape(-1, 3)
    rgb = np.array([[int(c[k:k + 2], 16) for k in (1, 3, 5)] for c in colours], np.uint8)
    tri = np.empty(len(mesh.loop_triangles) * 3, np.int64)
    mesh.loop_triangles.foreach_get("vertices", tri)
    mat = np.empty(len(mesh.loop_triangles), np.int64)
    mesh.loop_triangles.foreach_get("material_index", mat)
    key = tri * len(colours) + np.repeat(mat, 3)
    unique, inverse = np.unique(key, return_inverse=True)
    vert, colour = unique // len(colours), unique % len(colours)
    pos, nor = pos[vert], nor[vert]
    rgba = np.concatenate([rgb[colour], np.full((len(vert), 1), 255, np.uint8)], axis=1)
    centre = (pos.min(axis=0) + pos.max(axis=0)) / 2
    return pos - centre, nor, rgba, inverse.reshape(-1)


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
    model = space_models.build(name)
    mesh, colours, before = blender_mesh(model, BUDGET[name])
    pos, nor, rgba, tri = bake(mesh, colours)
    pos, nor = to_engine(pos), to_engine(nor)
    os.makedirs(OUT, exist_ok=True)
    path = os.path.join(OUT, name + ".mesh")
    write_mesh(path, pos, nor, rgba, tri)
    info = dict(name=name, vertices=int(len(pos)), indices=int(len(tri)), triangles=int(len(tri) // 3),
                radius=round(float(np.linalg.norm(pos, axis=1).max()), 3),
                extent=[round(float(v), 2) for v in (pos.max(axis=0) - pos.min(axis=0))],
                bytes=os.path.getsize(path), skin_triangles=before)
    print(f"{name:14} {info['vertices']:6} verts {info['indices']:6} idx  {info['bytes'] / 1024:7.1f} KB"
          f"  radius {info['radius']:6.2f}  (made of {before} tris)")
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
                 "planet_home": [("a", (2.4, -1.8, 1.1)), ("b", (-2.4, 1.8, -0.6))],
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
    names = args or list(BUDGET)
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
