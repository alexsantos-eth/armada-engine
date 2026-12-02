# Space

Este dominio de cliente dibuja y maneja el minijuego de exploración espacial: la nave en tercera persona por los sistemas solares que genera `iso::space` (ver `docs/ESPACIO.md`). Toda la regla de juego —vuelo, meteoros, choques, aproximación, aterrizaje— vive en el dominio puro; aquí solo se carga, se dibuja y se lee la entrada.

La ruta `Route::Space` (`--space` en nativo, `/space` en web) corre `loops::run_space` antes que el juego: la sesión vuela hasta que llega `SpaceEvent::Land`, y `SpaceExit::Land { world_seed }` (con `world_seed_for(planeta, semilla del juego)`) hace que `app::run` cree el `Game` normal con esa semilla y la ruta `Plain`. Mientras dura el vuelo se amplía la capacidad de las llamadas de dibujo de Macroquad (las mallas llegan a 6 000 vértices y 36 000 índices) y se restaura al aterrizar.

Las mallas son las de `content/space/*.mesh` (nunca se editan a mano; las genera `artifacts/vox/space/space_mesh.py`). `mesh_asset` las parte en trozos de ≤ 3 000 vértices y ≤ 9 000 índices para que quepan en una llamada de dibujo. El modelo mira a +x (morro), +y arriba, +z el ala derecha; el dominio mira a +z con yaw 0, así que `view::pose_matrix` arma la matriz con las columnas (adelante, arriba, derecha) de `Pose::axes()`. La escala de cada cuerpo sale de la malla cargada (`radius`, `body_radius`) y no de `Planet::scale`: `PLANET_MESH_RADIUS` del dominio vale 10 y la malla real mide ~27.

Todo se dibuja con origen en la nave (restando su posición en la CPU) para que ninguna coordenada grande llegue a una matriz `f32`. La matriz del modelo es el uniforme `Model` de Macroquad (`push_model_matrix` por instancia); la luz va en uniformes propios (`SunDir` hacia la estrella desde cada objeto, `SunColor`, `AmbientTop`/`AmbientBottom`, `Rim`, `Tint`, `Emissive`). El sombreado es lambert envuelto, ambiente hemisférico y un borde suave, sin contraste extra. El framebuffer por defecto ya trae profundidad; `clear_background` la limpia cada fotograma. El material no hace nada con el grado del mundo.

El brillo aditivo (halo de la estrella, nebulosa, estrellas del cielo, chispas del propulsor) usa un segundo shader (`glow`) con prueba de profundidad pero sin escritura, así que un planeta tapa lo que tiene detrás. La cámara no tiembla nunca: el golpe de un meteoro solo hace temblar y alabear la nave (`view::Wobble`).

`SpaceSession::hud_state` es el enchufe del HUD clay de la fase siguiente (casco, aviso `Land`/`Jump`, nombre del sistema); de momento no se dibuja ningún texto. El toque de un segundo dedo con el stick activo hace de acción hasta que el HUD tenga su botón.

## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto al código porque no forman parte del contrato estable.

### `mod.rs`

#### Reexportaciones

- [`SpaceSession`](session.rs) — La sesión de vuelo.
  - Firma: `pub(crate) use session::{SpaceExit, SpaceSession};`
- [`SpaceExit`](session.rs) — Por qué termina una sesión.
  - Firma: `pub(crate) use session::{SpaceExit, SpaceSession};`

### `session.rs`

- [`SpaceSession::load`](session.rs) — Carga mallas y shaders y empieza en la aparición del sistema natal; la galaxia y los mundos salen de `game_seed`.
  - Firma: `pub(crate) async fn load(game_seed: u64) -> Result<Self, String> {`
- [`SpaceSession::update`](session.rs) — Un fotograma: lee la entrada, avanza `SpaceState`, actualiza la vista; `Some` cuando la nave aterriza.
  - Firma: `pub(crate) fn update(&mut self, frame_ms: f64) -> Option<SpaceExit> {`
- [`SpaceSession::draw`](session.rs) — Pinta el fotograma.
  - Firma: `pub(crate) fn draw(&self) {`
- [`SpaceSession::hud_state`](session.rs) — Lo que el HUD enseña: `SpaceHud { hull, max_hull, prompt: Option<Prompt::{Land, Jump}>, system_name }`.
  - Firma: `pub(crate) fn hud_state(&self) -> SpaceHud {`
- [`exit_for`](session.rs) — La salida que piden los eventos de un paso: `Land(planeta)` abre el mundo de `world_seed_for`.
  - Firma: `pub(crate) fn exit_for(events: &[SpaceEvent], game_seed: u64) -> Option<SpaceExit> {`
- [`system_name`](session.rs) — Nombre provisional de un sistema: «Sistema N».
  - Firma: `pub(crate) fn system_name(id: SystemId) -> String {`

### `mesh_asset.rs`

- [`parse`](mesh_asset.rs) — Lee los bytes de un `.mesh` (cabecera `AMSH`, versión 1) y valida tamaños e índices.
  - Firma: `pub(crate) fn parse(bytes: &[u8]) -> Result<MeshData, String> {`
- [`chunks`](mesh_asset.rs) — Parte la malla en `Mesh` de Macroquad que caben en una llamada de dibujo; la normal va en `Vertex::normal`.
  - Firma: `pub(crate) fn chunks(data: &MeshData) -> Vec<Mesh> {`
- [`load`](mesh_asset.rs) — Descarga y construye `content/space/<nombre>.mesh` (ruta de assets nativa o `./content/…` en WASM).
  - Firma: `pub(crate) async fn load(name: &str) -> Result<SpaceMesh, String> {`

### `material.rs`

- [`SpaceMaterial`](material.rs) — El shader 3D (GLSL ES 100) con profundidad, caras traseras descartadas y la luz de la estrella.
  - Firma: `pub(crate) struct SpaceMaterial { .. }`
- [`Lighting::for_star`](material.rs) — La luz de una estrella de ese color.
  - Firma: `pub(crate) fn for_star(color: [u8; 3]) -> Self {`
- [`sun_direction`](material.rs) — Dirección unitaria desde un objeto hacia la estrella, con origen de dibujo en la nave.
  - Firma: `pub(crate) fn sun_direction(at: Vec3, origin: Vec3) -> Vec3 {`

### `glow.rs`

- [`billboard`](glow.rs) — Un quad de brillo aditivo orientado a la cámara; el parpadeo viaja en la normal.
  - Firma: `pub(crate) fn billboard(center: Vec3, right: Vec3, up: Vec3, half: f32, color: [u8; 4], twinkle: Twinkle) -> [Vertex; 4] {`
- [`GlowMaterial`](glow.rs) — El shader aditivo con falloff radial.
  - Firma: `pub(crate) struct GlowMaterial { .. }`

### `camera.rs`

- [`ChaseCamera`](camera.rs) — Cámara de persecución: muelles críticamente amortiguados para rumbo, distancia y FOV (se abre con el impulso); todo relativo a la nave.
  - Firma: `pub(crate) struct ChaseCamera { .. }`
- [`spring`](camera.rs) — Un paso de muelle críticamente amortiguado.
  - Firma: `pub(crate) fn spring(value: f32, velocity: f32, target: f32, omega: f32, dt: f32) -> (f32, f32) {`

### `sky.rs`

- [`Sky`](sky.rs) — Nebulosa y estrellas fijas sobre una esfera lejana alrededor de la cámara, más el degradado de fondo (`draw_backdrop`).
  - Firma: `pub(crate) struct Sky { .. }`

### `thrusters.rs`

- [`Thrusters`](thrusters.rs) — Las chispas naranja arcilla del propulsor, más y más calientes con el impulso.
  - Firma: `pub(crate) struct Thrusters { .. }`

### `view.rs`

- [`SpaceView`](view.rs) — Todo lo que dibuja la escena: estrella (emisiva + halo), planetas con capa de nubes, meteoros, portal, nave.
  - Firma: `pub(crate) struct SpaceView { .. }`
- [`pose_matrix`](view.rs) — Matriz de una malla con +x de morro a partir de una `Pose` del dominio.
  - Firma: `pub(crate) fn pose_matrix(pose: &Pose, at: Vec3, scale: f32) -> Mat4 {`
- [`Wobble`](view.rs) — El temblor de la nave tras un golpe (alabeo y sacudida que se apagan en 0,7 s); nunca de la cámara.
  - Firma: `pub(crate) struct Wobble { .. }`

### `input.rs`

- [`SpaceInput::poll`](input.rs) — Teclado (WASD/flechas, Mayúsculas impulso, E/Espacio acción) y el stick flotante de `touch` (x guiñada, y cabeceo, borde = impulso) como `Controls`.
  - Firma: `pub(crate) fn poll(&mut self) -> Controls {`
