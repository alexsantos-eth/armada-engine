---
name: armada-shaders
description: Úsala al tocar shaders GLSL de Armada Engine (iluminación, agua, post-proceso): cómo traer técnicas de la librería shader-skills (gokayfem/shader-skills) al shader de escena de Macroquad sin romper sus reglas.
---

# Shaders en Armada con shader-skills

Fuente de técnicas: <https://github.com/gokayfem/shader-skills> (`skills/shader-art-coding/glsl/*.glsl`:
`shading`, `color`, `tonemap`, `post`, `noise`, `water`…). Se **adapta**, no se pega: ignorar WebGPU,
Shadertoy (`mainImage`), raymarching y el bundler; aquí solo sirven las funciones 2D/de color.

## Dónde vive el shader
- Escena: `lib/src/rendering/scene_material.rs` (`FRAGMENT`; `light_by` es la iluminación de todo
  sprite). Un único material, GLSL ES `#version 100`, sin `in/out`, sin `texture()`.
- Grado de fase (tinte, saturación, `lift`, sol, relieve): `rendering/grade.rs`. El tinte vive en el
  material de escena, las luces de fuego se suman después del tinte.
- Sombras horneadas en CPU (`iso::lighting`); no se tocan desde el shader.

## Traducir una función de shader-skills
1. Pasar a GLSL ES 1.00: `float`/`vec3` sin `in`, bucles con límite constante, sin `inout` exótico.
2. Las normales ya vienen del atlas (`Normals`), en ejes del modelo (z arriba); `Sun.xyz` va hacia el sol.
3. Cuidado con palabras reservadas de GLSL ES (`packed`, `sample`, `input`…): el shader falla en silencio
   con un `warning:` en stderr.
4. Presupuesto: el shader corre por fragmento en móviles/iOS; sin bucles nuevos ni texturas extra.
5. Color: el sprite está codificado (sRGB aprox.); la luz suma en lineal y se devuelve con `pow(1/2.2)`.

## Mapa de técnicas ya aplicadas
| shader-skills | Armada |
| --- | --- |
| `hemisphereLight` | ambiente cielo frío / suelo cálido según `n.z` (`SKY`, `GROUND`) |
| `wrapDiffuse` | `WRAP` suaviza el terminador del sol |
| sol cálido vs sombra fría | `SUN_TINT` |
| `fresnelSchlick` | `water_sheen` en `scene_material.rs`: destello blanco del sol en el agua profunda según la inclinación del oleaje (`WATER_TILT`); el reflejo de cielo en manchas se probó y Alex lo rechazó |
| `tonemapNeutral` (sin el offset de negros) | `roll_off` en `rendering/grade.rs`: solo comprime picos > 0,88 (fuego), sin contraste |

Pendientes que encajan: `blackbody` para el color de las luces de fuego.

## Cómo comprobar
Escena `lib/scenes/pr-shader-lighting.json` (día, atardecer, noche; `--scene`, ver skill
`armada-visual-check`). Capturar antes y después del cambio con el mismo JSON.
No proponer sacudida de cámara, flash blanco ni hitstop (rechazados por Alex).
