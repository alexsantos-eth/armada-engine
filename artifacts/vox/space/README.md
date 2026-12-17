# Activos 3D del minijuego espacial

Ruta clay del proyecto, sin vóxeles (ver `lib/docs/ESPACIO.md` 3.3 y la skill `armada-voxel-assets`).

## Scripts

- `space_models.py` — arma cada modelo con formas del kit (cajas redondeadas, elipsoides,
  cilindros, `vox_prefabs`, único `PALETTE`) y escribe `data.json` (y `parts.json` en `ship` y
  `gate`, sus piezas) en `lib/assets/space/<nombre>/`. Modelos: `ship` (la misma
  `vox_prefabs.ship()` que la nave estrellada del spawn, escalada a 42 de largo), `meteor_a..d`
  (rocas redondeadas en grises oscuros), `planet_home` (esfera lisa de plastilina: mar azul pulido y pocos
  continentes verdes redondos (formas de la referencia de Alex: un continente grande con una bahía, una isla mediana y varias chicas en el borde), poco elevados y de borde redondeado; la costa se corta por la línea
  del contorno, `contour_cut`, que también separa los tres tonos del mar, para que no salgan dientes de sierra), `planet_clouds` (bolsas sueltas), `star` y `gate` (anillo de piedra con runas).
- `space_mesh.py` — formas → mallas de `../clay/mesh_lib.py` en Blender (`bpy`), un material por
  color → triangulado y decimado al presupuesto → un vértice por esquina y color (bordes de color
  nítidos) → centrado en la caja → `lib/content/space/<nombre>.mesh` y `manifest.json`.
  Presupuestos (triángulos): nave 16000, planeta 60000 (sin decimar: el decimado rompía la costa), nubes 4000, estrella 4000, meteoro 1500,
  portal 5000.

`lib/content/space/` es salida regenerable: no se edita a mano.

## Regenerar

```
pip install bpy numpy                     # una vez
python3 artifacts/vox/space/space_mesh.py [nombre ...]     # mallas (.mesh + manifest.json) y data.json
python3 artifacts/vox/space/space_mesh.py --preview        # además PNG en /tmp/claude-0/space-previews/
```

## Ejes

- Modelo (ejes del kit): +x adelante (morro de la nave, eje de vuelo del portal), +z arriba,
  +y izquierda.
- Malla (`.mesh`, ejes del motor): **+x adelante, +y arriba, +z derecha** (regla de la mano
  derecha: x × y = z, así −z es la izquierda). Equivale a `(x, y, z)_malla = (x, z, −y)_modelo`.
- 1 unidad = 1 vóxel del kit (4 unidades de plantilla). Cada malla va centrada en el origen (caja
  envolvente). La nave mira a +x; el anillo del portal está en el plano y-z (se cruza volando por +x).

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
