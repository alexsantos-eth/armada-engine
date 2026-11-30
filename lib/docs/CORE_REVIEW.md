# CORE_REVIEW.md — deuda abierta del core del motor

Backlog vivo de la skill `armada-core-review`. Solo lista lo que sigue abierto: cada fila lleva fecha de detección, nivel (Bloqueante / Alta / Media / Baja), archivo, impacto en la visión del juego (RPG isométrico procedural de supervivencia: mundo por semilla, simulación persistente, guardado completo, contenido en datos) y el plan. Un hallazgo corregido sale de la tabla en el mismo cambio que lo corrige; el historial de cada corrección está en git y el diseño vigente, en [ARCHITECTURE.md](ARCHITECTURE.md) y en los `mod.md` de cada dominio.

## Abiertos

| Fecha | Hallazgo | Nivel | Archivo | Plan |
| ----- | -------- | ----- | ------- | ---- |
| 2026-11-10 | El reloj del mundo (`WorldClock`) no se persiste: al reabrir una partida el mundo vuelve a las 08:00 y la fase de sombras se reinicia. Bloquea la simulación persistente (día/noche, clima, estaciones) | Media | src/game/state.rs, src/game/frame.rs, src/save/ | Guardar el reloj junto al resto de objetos de estado (`player`, `systems`) y versionar el formato; se resuelve con el diseño de persistencia |
| 2026-11-12 | Lo que construye el editor no se guarda: el chunk editado y su vestido por casilla viven solo en memoria (`SavedChunk.changes` existe pero `save_chunk` lo escribe vacío, y el vestido no tiene sitio en el formato) | Media | crates/iso/src/world/save.rs, crates/iso/src/maker/dressing.rs, src/game/frame.rs | Persistir el chunk editado y su vestido y poder exportarlo como contenido; toca el formato de guardado, igual que el reloj |
| 2026-11-12 | El historial del editor copia el chunk entero y todo el vestido antes de cada trazo (40 pasos × 1024 columnas); con más de un chunk editable el coste crece con el mundo editado y no con el trazo | Media | crates/iso/src/maker/history.rs | Si el editor pasa de un chunk, guardar el delta del trazo en lugar del chunk; medir antes con `src/perf` |
| 2026-11-16 | La cola de unos 1.000 draws se ordena entera cada frame (0,62 ms); `sort_unstable_by` no sirve porque las copias de reflexión empatan y dependen del orden de inserción | Baja | src/assets/sprites.rs | Fusión por rangos de chunk o ordenación por cubos estable |
| 2026-11-30 | Los generadores de hojas del jugador (`player_walk.py`, `player_idle.py`, `player_jump.py`, `player_climb.py`, `player_flip.py`) y `iso_lib.py` aún escriben SVG al ejecutarse como programa, aunque `player_model.py` y `player_render.py` solo los usan como biblioteca de poses | Baja | artifacts/vox/player/ | Quitar la salida SVG de cada `main` y dejar la biblioteca de poses; requiere Blender para comprobar las hojas |

## Reglas que cumple el core

La revisión comprueba cada punto con archivo y línea antes de cerrarlo:

- **Fronteras.** `iso` no importa nada gráfico (`cargo build -p iso` compila sin Macroquad); el cliente `iso-core` solo lee el estado del dominio y nunca es su fuente de verdad. La escena no ramifica por tipo de entidad: todo sale del catálogo.
- **Determinismo.** Ningún `rand` global en dominio ni generación: las corrientes se derivan con `derive_seed` y el ruido se parametriza por semilla y coordenadas absolutas, de modo que un chunk sale igual en cualquier orden de descubrimiento.
- **Simulación.** Paso fijo con acumulador (`iso::simulation`) y reloj propio, independiente del framerate.
- **Datos.** Entidades, biomas, ítems, economía, poblados y WFC son contenido validado al cargar, con errores que dicen qué se encontró. Añadir contenido no toca escena ni render.
- **Persistencia.** Se guarda semilla más deltas (chunks descubiertos, entidades con estado, jugador, inventario); lo derivable (texturas, sombras, sprites) se reconstruye.
- **Render.** Macroquad ya agrupa en lotes: la escena se ordena por clave de profundidad estable (`iso::scene_order`) y se descartan las columnas fuera de cuadro antes de proyectarlas. No se adopta wgpu (medido: la escena cabe en 1 a 3 lotes).
- **Código y docs.** El código describe el estado actual con comentarios mínimos (`///` donde la API no se explica sola); lo que explica el porqué, las cifras y los contratos vive en `docs/` y en los `mod.md`.

## Revisión 2026-11-30 — limpieza de legado

Alcance: todo `lib/` (dominio `iso` y cliente `iso-core`) y sus documentos.

- **Corregido, Media.** `iso::assets::ink` conservaba el medidor de arte vectorial (`asset_ink`, `data_tiles`, `visible_elements`, `attribute`, `points`) sin ningún llamador de producción, solo tests, además de constantes `SVG_*` y nombres `svg_root` en las herramientas de atlas. Se elimina el parser, las constantes pasan a `TEMPLATE_*`, `raster_ink` se llama `measure_ink` y las herramientas hablan de `asset_root`. Cubierto por los tests de `ink.test.rs` y `layout.test.rs`, que ahora miden desde píxeles.
- **Corregido, Baja.** 219 comentarios de documentación terminaban a media frase. Se restauraron completos y se retiró de ellos toda referencia a implementaciones anteriores (cliente TypeScript y Pixi, cifras de versiones previas, el generador SVG, rutas `web/public`, fechas y nombres propios en tests).
- **Corregido, Baja.** Se quita el flag `--plain` (no hacía nada que no hiciera ya una ejecución nativa sin argumentos) y la raíz por defecto `public` de `remeasure_atlas` (hoy `.`, como documenta el README).
- **Corregido, Baja.** Los `mod.md` enlazaban a líneas concretas del código (`#L123`) que se desactualizaban con cada cambio; ahora enlazan al archivo. Se cerraron las 99 descripciones de los catálogos que terminaban a media frase y se retiraron las entradas de funciones ya inexistentes.
- **Docs reescritos en presente.** `WFC-PLACEMENT.md` y `SETTLEMENT-ZONES.md` eran planes por fases con historial; ahora describen el diseño vigente. `ASSET-PIPELINE.md`, `ARCHITECTURE.md` y el `README.md` pierden las fechas de migración y las comparaciones con el generador anterior. Este archivo deja de ser una crónica de revisiones.
- **Sin cambios en `armada-engine-dev` ni en la geometría de assets.** `iso-asset-generator` ya no existe; el lienzo de plantilla y el formato del manifiesto no cambian.
