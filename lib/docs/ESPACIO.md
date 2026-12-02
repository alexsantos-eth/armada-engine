# Minijuego de exploración espacial

Plan de diseño e implementación (2026-12-02). La nave vuela en **tercera persona**, en 3D real,
por sistemas solares de una galaxia generada desde la semilla; esquiva meteoros y se acerca a
planetas para aterrizar. De momento **todo planeta lleva al mismo mundo** que ya genera el juego.
El plan de planetas distintos (`PLANETAS.md`, PR #115) queda para después y este minijuego le deja
el enchufe preparado (`PlanetId` → semilla del mundo).

## 0. Estado de v1

Implementado en esta rama (fases 1 a 5):

- **Dominio** `iso::space` completo (galaxia, sistemas, nave, meteoros, choques, aproximación, aterrizaje, salto), con tests.
- **Assets**: nave, 4 meteoros, planeta, nubes, estrella y portal como `.vox` en `lib/assets/space/` y mallas en `lib/content/space/`. Las nubes son pocas bolsas pequeñas para que el planeta se vea.
- **Render 3D** en Macroquad, cámara de persecución, cielo, llama del propulsor (columna continua desde las dos toberas) y nave a un cuarto del ancho de la pantalla.
- **Juego**: meteoros y choques (casco 5), aproximación, aterrizaje en el mundo y portal de salto al sistema siguiente; ruta `/space` y `--space`.
- **HUD clay** por el kit: casco (`hull_pip`), nombre «Sistema N», botón «Aterrizar»/«Saltar» (clic, toque o E/Espacio). Sin sonido todavía (3.5 sigue abierto).
- **Testbed**: cabecera `space` y pasos `fly` y `land` ([TESTBED.md](TESTBED.md)); escenas `pr-space-*.json`.
- Cambios sobre el plan: `Planet::scale` y `PLANET_MESH_RADIUS` se quitaron (el cliente escala por la malla real); `hud.rs` es `src/ui/space.rs` y `space_draw.rs`; la esfera de choque de la nave pasó de 2 a 3 unidades al hacerla más grande.

Queda para después lo de la sección 7.

## 1. Decisiones de fondo

| Decisión | Elección | Por qué |
| --- | --- | --- |
| Motor | Macroquad, `Camera3D` + `Mesh` + `Material` propio | Ya está en el proyecto, corre en WebGL; nada de wgpu (ver `armada-rendering`). |
| Vista | Cámara de persecución detrás y un poco encima de la nave, con muelle | Tercera persona pedida por Alex; el muelle da sensación de velocidad sin marear. |
| Estilo | Mallas **clay horneadas en Blender** desde `.vox` (Remesh VOXEL 0,8 + Smooth 8, igual que los sprites) y exportadas con color por vértice | Mismo acabado que el resto del juego, pero en 3D de verdad. |
| Luz | Un sol por sistema (lambert suave + ambiente hemisférico + borde) en el shader; sin sombras proyectadas | Barato en móvil; el clay ya trae su volumen en la malla. |
| Grado | Saturación ligera + viñeteado, como el mundo; **sin contraste extra** | Preferencia fija de Alex. |
| Ruta | `/space` en web y `--space` en nativo; `/` no cambia todavía | Se prueba aparte; Alex decide luego si el juego arranca en el espacio. |
| Aterrizar | Transición en el mismo proceso: velo de carga → `Game` normal | Sin recargar la página; reutiliza la pantalla de carga existente. |

## 2. Experiencia de juego

1. **Arranque**: la nave aparece en el borde del sistema natal, de cara a su estrella.
2. **Vuelo**: avance siempre adelante a velocidad de crucero; se gira (guiñada/cabeceo) y la nave
   se inclina al girar (alabeo visual). Impulso para acelerar.
3. **Sistema solar**: 1 estrella, 3–6 planetas en órbitas casi coplanares (giran despacio), 1–2
   cinturones de meteoros, polvo/estrellas de fondo.
4. **Meteoros**: rocas clay que giran y derivan. Los cinturones son densos; sueltos por el resto.
   Choque = empujón, sacudida de la nave (no de la cámara: Alex la rechazó en recolección),
   chispa de polvo clay y −1 de casco. Casco a 0 = la nave reaparece al inicio del sistema
   (sin pantalla de game over en v1).
5. **Planetas**: se ven redondos y vivos (rotan, nubes clay). Al entrar en su radio de
   aproximación sale el aviso **«Aterrizar»** (botón de acción del kit clay). Al pulsarlo: la nave
   se clava hacia el planeta, velo de carga, y se abre el mundo generado.
6. **Galaxia**: en v1, cada sistema tiene un **portal de salto** (anillo clay) que lleva al
   siguiente sistema de la semilla; el sistema actual se indica en el HUD. Un mapa galáctico
   navegable queda para v2.

### Controles

| Entrada | Escritorio | Táctil |
| --- | --- | --- |
| Girar | WASD / flechas (o ratón con clic derecho) | El stick flotante único (regla de Alex: una mano) |
| Impulso | Mayúsculas | Bloqueo de carrera: deslizar fuera del borde del stick, como al correr |
| Aterrizar / saltar | E o Espacio sobre el aviso | Botón de acción del HUD |

## 3. Arquitectura

### 3.1 Dominio puro: `lib/crates/iso/src/space/` (sin Macroquad)

Determinista, con tests en `.test.rs` separados y `mod.md` por carpeta (reglas del repo).

- `galaxy.rs` — `Galaxy::from_seed(seed)`; `SystemId(u32)`; `system(id) -> StarSystem`
  generado con `det_math` (mismo RNG que el mundo, sin `rand`).
- `system.rs` — `StarSystem { star: Star, planets: Vec<Planet>, belts: Vec<Belt>, gate: Gate,
  spawn: Pose }`; `Planet { id: PlanetId, orbit_radius, orbit_speed, phase, radius, palette:
  PlanetLook, approach_radius }`; posiciones en un instante `t`.
- `ship.rs` — `Ship { pose, velocity, hull, boost }`; `ShipInput { yaw, pitch, boost }`;
  `step(&mut self, input, dt)` con giro suavizado, alabeo, crucero/impulso y amortiguación.
- `meteors.rs` — campo de meteoros: siembra determinista por celdas 3D alrededor de la nave
  (aparecen/desaparecen como los chunks, con tope), rotación y deriva por meteoro.
- `collision.rs` — esfera‑esfera nave/meteoro y nave/planeta/estrella (rebote, no se puede
  atravesar un planeta); salida: `Impact { normal, strength }`.
- `approach.rs` — qué planeta está en rango y si el portal lo está; `SpaceEvent::{Approach,
  Leave, Land(PlanetId), Jump(SystemId), Hit, Respawn}`.
- `landing.rs` — `world_seed_for(PlanetId) -> u64`: **hoy devuelve la semilla del juego para
  todos**; es el punto donde enchufará `PLANETAS.md`.
- `math.rs` — `Vec3`/`Quat` mínimos propios (el crate no depende de Macroquad ni glam).

### 3.2 Cliente: `lib/src/space/`

- `mod.rs` (barrel) + `mod.md`.
- `mesh_asset.rs` — carga `content/space/<nombre>.mesh` (binario propio: cabecera, posiciones
  f32, normales i8, colores u8, índices u16) a `macroquad::models::Mesh`; parte en trozos si
  pasa de 65 535 vértices.
- `material.rs` — `Material` 3D con prueba y escritura de profundidad, uniformes `sun_dir`,
  `sun_color`, `ambient_top`, `ambient_bottom`, `rim`, `model`; GLSL ES 100 (WebGL1) — cuidado con
  palabras reservadas (`packed`).
- `camera.rs` — cámara de persecución con muelle crítico y FOV que se abre un poco con el impulso.
- `sky.rs` — fondo: degradado de nebulosa en un quad a pantalla completa + estrellas (puntos
  fijos en una esfera lejana, en un solo `Mesh`), parpadeo leve.
- `view.rs` — dibuja estrella (esfera emisiva + halo aditivo), planetas (rotación + capa de nubes),
  meteoros (pocas mallas distintas, transformaciones por instancia), portal y nave (con alabeo y
  llama del propulsor de partículas clay).
- `input.rs` — teclado y el stick flotante de `touch` → `ShipInput`.
- `session.rs` — `SpaceSession` dueño del estado; `update(frame_ms) -> Option<SpaceExit>`.
- El HUD clay del espacio vive en `src/ui/space.rs` y `space_draw.rs` (ver 3.4).

`app::run`: si la ruta es `Route::Space`, corre el bucle de `space` hasta `SpaceExit::Land`,
entonces construye `Game` con la semilla de `landing::world_seed_for` y entra al bucle de siempre
(con el velo de carga mientras el mundo se prepara).

`gui::route`: `Route::Space`, `/space` y `--space`; `scripts/build-web.sh` emite también
`space/index.html`; `web/adapter.js` no necesita cambios salvo si la ruta afecta a táctil.

### 3.3 Assets (ruta voxel oficial, skill `armada-voxel-assets`)

Fuentes en `lib/assets/space/<nombre>/` (`block.vox`, `parts.json`, `data.json`), salidas
empaquetadas en `lib/content/space/<nombre>.mesh`. Generadores en `artifacts/vox/space/`.

- **Nave** (`ship`): armada con piezas del kit de prefabs y piezas nuevas si hacen falta
  (fuselaje redondeado, cabina, alas cortas, dos toberas). Paleta del juego, colores nuevos al
  **final** de `PALETTE`. ~40×30×14 vóxeles.
- **Meteoros** (`meteor_a..d`): reutilizan rocas existentes de `lib/assets/rock/*/block.vox`
  (mismo look que en el mundo) con escalas y tonos más oscuros/grises.
- **Planeta** (`planet_home`): esfera de vóxeles de radio ~24 con superficie pintada por ruido:
  océano, arena, hierba y bosquetes (cubitos verdes), del mismo `PALETTE`. **Uno solo** por ahora,
  repetido con tinte/escala distintos por planeta para que el sistema no se vea clonado.
- **Nubes de planeta** (`planet_clouds`): cáscara de vóxeles blancos sueltos, rota aparte.
- **Estrella** (`star`): esfera clay emisiva (color por vértice cálido); el brillo lo pone el
  shader.
- **Portal** (`gate`): anillo de piedra con runas (reutiliza piezas de runestone del kit).

`artifacts/vox/space/space_mesh.py`: `.vox` → Blender (Remesh VOXEL 0,8 + Smooth 8, como
`vox_render.py`) → decimar a un presupuesto (nave 6k tris, planeta 12k, meteoro 1,5k) →
hornear color de vértice y oclusión ambiental → escribir `.mesh`. `content/` nunca se edita a
mano: se regenera con este script.

### 3.4 Interfaz (skill `armada-ui`)

Nada de formas o colores inventados en Rust. Se extiende el kit `lib/web/ui/`:

- Barra de casco (5 puntos clay `hull_pip` sobre una etiqueta `toast`), nombre del sistema (otra
  etiqueta `toast`), aviso «Aterrizar» / «Saltar» (reutiliza el botón de acción `action`, tocable en
  táctil). La retícula del plan no se hizo.
- `export-ui.cjs` → `lib/content/ui/`; se dibuja con `src/gui/clay/` / `ui::draw`.

### 3.5 Sonido (opcional en v1)

Zumbido del motor que sube con el impulso, golpe de meteoro, «whoosh» de salto. Receta de
`armada-sounds` (Strudel → WAV). Si no da tiempo, queda en `armada-open-items`.

## 4. Pruebas y capturas

- Tests de dominio: galaxia determinista por semilla, planetas sin solaparse con la estrella ni
  entre sí, cinturones fuera de las órbitas de aterrizaje, nave que no atraviesa planetas,
  meteoros sembrados igual dos veces, `world_seed_for` igual para todos.
- Testbed: campo `"space": { "system": 0, "ship": [x,y,z], "facing": [yaw, pitch], "t": 12.0,
  "approach": true }` en `scene.json` y pasos `fly` y `land` (formato en `TESTBED.md`) para encuadrar.
- Escenas `lib/scenes/pr-space-*.json`: crucero hacia un planeta, cinturón de meteoros, aviso de
  aterrizar, portal y la llegada al mundo tras aterrizar.

## 5. Fases de implementación

1. **Dominio** `iso::space` con tests (sin gráficos).
2. **Assets** y `space_mesh.py`; primeras mallas en `content/space/`.
3. **Render 3D**: carga de mallas, material, cámara, cielo; volar por un sistema con teclado.
4. **Juego**: meteoros, choques, aproximación, aterrizaje en el mundo, portal de salto, táctil.
5. **HUD clay** por el kit, testbed y escenas, docs (`mod.md`, `ARCHITECTURE.md`, `TESTBED.md`),
   versión de `lib/Cargo.toml`, PR contra `iso-rust`.

## 6. Riesgos

- **Rendimiento en móvil**: decenas de meteoros = decenas de llamadas de dibujo. Mitigación:
  pocas mallas y tope de meteoros visibles (≈60); si no basta, juntar meteoros de un cinturón en
  un `Mesh` reconstruido por lote.
- **Mallas en WebGL1**: índices u16 → trocear; sin `gl_FragDepth`; precisión `mediump`.
- **Escala**: coordenadas grandes en f32 tiemblan; el sistema se dibuja con origen en la nave
  (cámara relativa).
- **Tiempo de Blender**: decimar en el script y cachear; las mallas se generan una vez y se
  versionan en `content/space/`.

## 7. Fuera de v1

Planetas distintos (PLANETAS.md), mapa galáctico, volver al espacio desde el mundo (despegar),
combate, comercio entre sistemas, guardado de la posición en el espacio.
