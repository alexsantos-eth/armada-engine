# Activos 3D del minijuego espacial

Ruta voxel clay del proyecto (ver `lib/docs/ESPACIO.md` 3.3 y la skill `armada-voxel-assets`).

## Scripts

- `space_models.py` — construye los modelos de vóxeles y escribe las **fuentes** en
  `lib/assets/space/<nombre>/` (`block.vox`, `data.json`, y `parts.json` en `ship` y `gate`, que
  salen de piezas del kit). Usa el único `PALETTE` de `../clay/vox_prefabs.py` (los colores
  nuevos `WATER`, `WATER_DEEP` y `GLASS` están al final). Modelos: `ship`, `meteor_a..d`
  (rocas de `lib/assets/rock/*/block.vox`, rellenadas, redondeadas y recoloreadas con tonos
  grises oscuros), `planet_home`, `planet_clouds`, `star`, `gate`.
- `space_mesh.py` — `block.vox` → Blender (`bpy`) → receta clay de `vox_render.py` (Remesh VOXEL 0,8
  + Smooth 8) → decimado al presupuesto → color de vértice del vóxel más cercano con oclusión
  ambiental suave → `lib/content/space/<nombre>.mesh` y `manifest.json`.
  Presupuestos (triángulos): nave 6000, planeta 12000, nubes 4000, estrella 4000, meteoro 1500,
  portal 5000.

`lib/content/space/` es salida regenerable: no se edita a mano.

## Regenerar

```
pip install bpy numpy                     # una vez
python3 artifacts/vox/space/space_models.py [nombre ...]   # fuentes (.vox)
python3 artifacts/vox/space/space_mesh.py [nombre ...]     # mallas (.mesh + manifest.json)
python3 artifacts/vox/space/space_mesh.py --preview        # además PNG en /tmp/claude-0/space-previews/
```

## Ejes

- Modelo (`.vox`, ejes del kit): +x adelante (morro de la nave, eje de vuelo del portal),
  +z arriba, +y izquierda. `write_vox` guarda y invertida; `space_mesh.py` la deshace al leer.
- Malla (`.mesh`, ejes del motor): **+x adelante, +y arriba, +z derecha** (regla de la mano
  derecha: x × y = z, así −z es la izquierda). Equivale a `(x, y, z)_malla = (x, z, −y)_modelo`.
- 1 unidad = 1 vóxel. Cada malla va centrada en el origen (caja envolvente). La nave mira a +x;
  el anillo del portal está en el plano y-z (se cruza volando por +x).

## Formato `.mesh` (little-endian)

```
magic  "AMSH" (4 bytes)
u32    version = 1
u32    vertex_count
u32    index_count
f32 x3 × vertex_count     posiciones
i8  x4 × vertex_count     normales (nx, ny, nz, pad), escaladas por 127
u8  x4 × vertex_count     color RGBA (la AO ya está multiplicada; sRGB)
u16    × index_count      índices, triángulos
```

Más de 65535 vértices hace fallar el script. `manifest.json` lista por malla vértices,
índices, tamaño y radio envolvente.
