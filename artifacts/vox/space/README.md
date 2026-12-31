# 3D assets of the space minigame

The project's clay route, without voxels (see `lib/docs/ESPACIO.md` 3.3 and the `armada-voxel-assets` skill).

## Scripts

- `space_models.py` — builds each model from the kit's shapes (rounded boxes, ellipsoids,
  cylinders, `vox_prefabs`, the single `PALETTE`) and writes `data.json` (and `parts.json` for `ship` and
  `gate`, their pieces) in `lib/assets/space/<name>/`. Models: `ship` (the same
  `vox_prefabs.ship()` as the crashed ship at the spawn, scaled to a length of 42), `meteor_a..d`
  (rounded rocks in dark greys), `planet_home` (a smooth plasticine sphere: polished blue sea and a few
  round green continents (taken from Alex's drawing `planet_home_map.png`, an equirectangular map: white is land, black is sea), slightly raised and with a rounded edge; the coast is cut along the
  contour line, `contour_cut`, which also separates the three tones of the sea, so there are no saw teeth), `star` and `gate` (a stone ring with runes).
- `space_mesh.py` — shapes → meshes from `../clay/mesh_lib.py` in Blender (`bpy`), one material per
  colour → triangulated and decimated to the budget → one vertex per corner and colour (sharp colour
  edges) → centred on its box → `lib/content/space/<name>.mesh` and `manifest.json`.
  Budgets (triangles): ship 16000, planet 60000 (not decimated: decimation broke the coast), clouds 4000, star 4000, meteor 1500,
  gate 5000.

`lib/content/space/` is regenerable output: it is not edited by hand.

## Regenerate

```
pip install bpy numpy                     # once
python3 artifacts/vox/space/space_mesh.py [name ...]       # meshes (.mesh + manifest.json) and data.json
python3 artifacts/vox/space/space_mesh.py --preview        # also PNGs in /tmp/claude-0/space-previews/
```

## Axes

- Model (the kit's axes): +x forward (the ship's nose, the gate's flight axis), +z up,
  +y left.
- Mesh (`.mesh`, the engine's axes): **+x forward, +y up, +z right** (right-hand
  rule: x × y = z, so −z is left). It equals `(x, y, z)_mesh = (x, z, −y)_model`.
- 1 unit = 1 voxel of the kit (4 template units). Each mesh is centred on the origin (its
  bounding box). The ship faces +x; the gate's ring lies in the y-z plane (you fly through it along +x).

## `.mesh` format (little-endian)

```
magic  "AMSH" (4 bytes)
u32    version = 1
u32    vertex_count
u32    index_count
f32 x3 × vertex_count     positions
i8  x4 × vertex_count     normals (nx, ny, nz, pad), scaled by 127
u8  x4 × vertex_count     RGBA colour (AO already multiplied in; sRGB)
u16    × index_count      indices, triangles
```

More than 65535 vertices makes the script fail. `manifest.json` lists the vertices, indices,
size and bounding radius of each mesh.
