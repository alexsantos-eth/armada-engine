# Space

Este dominio de cliente dibuja y maneja el minijuego de exploración espacial: la nave en tercera persona por los sistemas solares que genera `iso::space` (ver `docs/ESPACIO.md`). Toda la regla de juego —vuelo, meteoros, choques, aproximación, aterrizaje— vive en el dominio puro; aquí solo se carga, se dibuja y se lee la entrada.

La ruta `Route::Space` (`--space` en nativo, `/space` en web) corre `loops::run_space` antes que el juego: la sesión vuela hasta que llega `SpaceEvent::Land`, y `SpaceExit::Land { world_seed }` (con `world_seed_for(planeta, semilla del juego)`) hace que `app::run` cree el `Game` normal con esa semilla y la ruta `Plain`. Mientras dura el vuelo se amplía la capacidad de las llamadas de dibujo de Macroquad (las mallas llegan a 6 000 vértices y 36 000 índices) y se restaura al aterrizar.

Las mallas son las de `content/space/*.mesh` (nunca se editan a mano; las genera `artifacts/vox/space/space_mesh.py`). `mesh_asset` las parte en trozos de ≤ 3 000 vértices y ≤ 9 000 índices para que quepan en una llamada de dibujo. El modelo mira a +x (morro), +y arriba, +z el ala derecha; el dominio mira a +z con yaw 0, así que `view::pose_matrix` arma la matriz con las columnas (adelante, arriba, derecha) de `Pose::axes()`. La escala de cada cuerpo sale de la malla cargada (`radius`, `body_radius`) (el dominio no guarda escala de malla).

Todo se dibuja con origen en la nave (restando su posición en la CPU) para que ninguna coordenada grande llegue a una matriz `f32`. La matriz del modelo es el uniforme `Model` de Macroquad (`push_model_matrix` por instancia); la luz va en uniformes propios (`SunDir` hacia la estrella desde cada objeto, `SunColor`, `AmbientTop`/`AmbientBottom`, `Rim`, `Tint`, `Emissive`). El sombreado es lambert envuelto, ambiente hemisférico y un borde suave, sin contraste extra. El framebuffer por defecto ya trae profundidad; `clear_background` la limpia cada fotograma. El material no hace nada con el grado del mundo.

El brillo aditivo (halo de la estrella, nebulosa, estrellas del cielo, chispas del propulsor) usa un segundo shader (`glow`) con prueba de profundidad pero sin escritura, así que un planeta tapa lo que tiene detrás. La cámara no tiembla nunca: el golpe de un meteoro solo hace temblar y alabear la nave (`view::Wobble`).

El HUD es del kit clay y vive en [`src/ui/`](../ui/mod.md) (`space.rs`, `space_draw.rs`): `SpaceSession::hud_state` da casco, aviso `Land`/`Jump` y nombre del sistema; la sesión lo convierte en un `UiSpace` y lo dibuja con las piezas del kit (etiquetas `toast` con los puntos de casco `hull_pip`/`hull_pip_empty` y el nombre «Sistema N», y el botón redondo `action` con el verbo «Aterrizar» o «Saltar»; con el kit sin cargar no hay HUD). La acción es también ese botón, con ratón o con el dedo (`SpaceInput::poll` recibe su `SpaceLayout`): un toque sobre él nunca coloca el stick, y se mantiene E y Espacio. En táctil el botón es más grande y no lleva la tecla; el stick se dibuja con las piezas `stick_*` (`draw_clay_stick`).

La nave se dibuja a `SHIP_SCALE` 0,184 (un cuarto del ancho de la pantalla desde la cámara; su esfera de choque sube a 3 unidades para que los meteoros no atraviesen las alas) y la cámara apunta algo por debajo de la línea de vuelo (`LOOK_DROP`) para que la nave quede en el tercio inferior con su llama a la vista. La llama (`thrusters.rs`) sale de las dos toberas medidas en la malla (`NOZZLES`, −21 en x, ±5,15 en z): cientos de brillos suaves por segundo que nacen a mitad de fotograma y heredan la velocidad de la nave, así que se solapan en una columna continua que se encoge y se enfría con la edad (más larga con el impulso). Tras la llama sale humo (`Thrusters::smoke_quads`): bocanadas grises que nacen en las toberas, suben con el `up` de la nave, conservan el 60 % de su velocidad (así se quedan cerca de la cola en vez de perderse de golpe), crecen y se desvanecen; se pintan con `glow::SmokeMaterial` (mezcla alfa normal, no aditiva) entre el halo y las chispas, de la más vieja a la más nueva. El fondo de /space es el mismo de la carga: la nebulosa (`nebula.rs`) a pantalla completa, desplazada por el rumbo y la inclinación de la cámara (`heading`, `unwrap_turn` para que una vuelta completa no salte, `pan_for`: una altura de pantalla por campo de visión). Los planetas no llevan nubes; llevan el rim violeta de la carga (la misma luz de la carga, `backdrop::lighting`, sin el tinte del planeta) y su halo violeta (`planet_halo`).

Las corridas guionizadas con `space` (ver [`src/testbed/`](../testbed/mod.md)) conducen la sesión con `stage`, `set_touch` y `update_with`, y leen su `report`.

La pantalla de carga reutiliza el planeta: `backdrop.rs` (`PlanetBackdrop`) dibuja la nebulosa (`nebula.rs`), un halo violeta detrás y el planeta (`planet_home`, sin nubes) inclinado y girando, con luz propia (`lighting`: blanca, relleno violeta tenue y un borde violeta fuerte en todo el contorno), en un `RenderTarget` con profundidad del tamaño de la pantalla, y lo pinta con un alfa (1 en la carga, el de la fundida después). Fija la capacidad de las llamadas de dibujo de Macroquad en `BASE_VERTICES`/`BASE_INDICES` (las que necesitan los trozos de la malla), que también es la que `loops::space_loop` restaura al aterrizar.

Las teclas se leen por acciones de [`controls`](../controls/mod.md) (`controls::pressed`, `controls::down`), nunca por `KeyCode`; las que nombra este documento son las de por defecto.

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
- [`SpaceSession::update_with`](session.rs) — Un fotograma con la guiñada, el cabeceo, el impulso y la acción dados en vez de leídos (corridas guionizadas).
  - Firma: `pub(crate) fn update_with(&mut self, frame_ms: f64, ship: ShipInput, action: bool) -> Option<SpaceExit> {`
- [`SpaceSession::stage / set_touch / report`](session.rs) — Colocar la nave y poner la cámara tras ella, encender el táctil y dar el `ReportSpace` de la corrida.
  - Firma: `pub(crate) fn stage(&mut self, stage: impl FnOnce(&mut SpaceState)) {` / `pub(crate) fn set_touch(&mut self, touch: bool) {` / `pub(crate) fn report(&self) -> ReportSpace {`
- [`Prompt::verb`](session.rs) — El verbo del botón de acción: «Aterrizar» o «Saltar».
  - Firma: `pub(crate) const fn verb(self) -> &'static str {`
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

### `nebula.rs`

- [`Nebula`](nebula.rs) — Fondo de la carga y de /space, pintado por un solo shader a pantalla completa, sin imagen: nubes violeta con dominio deformado (fbm) que enmarcan los bordes y dejan libre el centro, filamentos magenta en sus orillas y tres capas de estrellas en píxeles de pantalla (puntos, medianas y destellos de cuatro puntas lavanda) que titilan. Se mueve despacio con `Time` (reloj que vuelve a 0 cada hora para no perder precisión en móviles); la escala sigue el lado corto, así que en vertical también enmarca.

### `thrusters.rs`

- [`Thrusters`](thrusters.rs) — La columna de brillos naranja arcilla del propulsor: nacen en las toberas con la velocidad de la nave y se encogen al envejecer; más largos y calientes con el impulso.
  - Firma: `pub(crate) struct Thrusters { .. }`

### `view.rs`

- [`SpaceView`](view.rs) — Todo lo que dibuja la escena: estrella (emisiva + halo), planetas con rim y halo violeta, meteoros, portal, nave.
  - Firma: `pub(crate) struct SpaceView { .. }`
- [`pose_matrix`](view.rs) — Matriz de una malla con +x de morro a partir de una `Pose` del dominio.
  - Firma: `pub(crate) fn pose_matrix(pose: &Pose, at: Vec3, scale: f32) -> Mat4 {`
- [`Wobble`](view.rs) — El temblor de la nave tras un golpe (alabeo y sacudida que se apagan en 0,7 s); nunca de la cámara.
  - Firma: `pub(crate) struct Wobble { .. }`

### `input.rs`

- [`SpaceInput::poll`](input.rs) — Teclado (WASD/flechas, Mayúsculas impulso, E/Espacio acción), el stick flotante de `touch` (x guiñada, y cabeceo, borde = impulso) y el botón de acción del HUD (clic o toque sobre su `SpaceLayout`, que además queda fuera del stick) como `Controls`.
  - Firma: `pub(crate) fn poll(&mut self) -> Controls {`
