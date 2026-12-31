# Loops

Este dominio de cliente contiene el bucle de fotograma y nada más: el orden de un frame — `update` → escena → dibujo → overlay — y la contabilidad de rendimiento. Ninguna regla de juego vive aquí; cada paso delega en su dominio (`game::frame` actualiza, `game::scene` ensambla los sprites, `assets::sprites::draw_sorted` ordena y dibuja, `gui` pinta el overlay). Los datos (texto plano, sin marco) solo se escriben cuando `game.show_overlay` está activo (`H` o el interruptor del editor); si no, el bucle salta esa pasada y vacía los mensajes para que no se acumulen. Si el editor pide un mundo con semilla, `run` devuelve esa semilla y `app::bootstrap` arranca el juego normal con ella. El panel del editor (`maker`) se pinta después del overlay, cuando hay sesión de edición, y los controles táctiles (`touch`) no pasan por ningún filtro: son entrada de juego y se pintan siempre encima.

El dominio también es dueño del **reloj del frame** (`clock.rs`): cuánto cuenta que duró el fotograma anterior. En la build web ese dato no sale del reloj de pared, sino del instante que el navegador le pasa a su callback de `requestAnimationFrame` (import `iso_frame_timestamp`, mismo patrón FFI que `touch::platform`); en nativo sigue saliendo de la medición de la ventana (`get_frame_time`). Encima de eso el reloj **marca el paso**: aprende la cadencia que el navegador entrega de verdad (mediana de las últimas 11 mediciones), redondea a esa cadencia lo que cae lo bastante cerca de un múltiplo entero suyo, y un fotograma que el navegador aplazó no se le entrega entero a la simulación: se reparte entre los siguientes.

Existe para que la forma del frame se pueda leer de un vistazo y para que añadir una etapa nueva sea editar un solo archivo.

Antes de dibujar, el fotograma pinta los mapas de luz de los fuegos y las ventanas (`fire_map`). Las luces del fotograma incluyen las del combate (`fight_lamps`), que se eligen aparte de los fuegos del mundo y con su propio tope, y la presentación recibe lo que siente el jugador (`combat.feeling.lens`). El fotograma pinta las barras del combate bajo el HUD (`draw_combat_bars`) y, sobre él, los menús del combate (`draw_combat`) y al final los toasts. Con el menú de mejora abierto ningún otro botón recibe el toque, ni el toque que eligió la mejora (`Front::took_press`). `B` abre la lista de construir y `1`–`4` eligen su fila.
El HUD no recibe ninguna nota de texto: con la mochila llena avisa la propia mochila sacudiéndose.

Las teclas se leen por acciones de [`controls`](../controls/mod.md) (`controls::pressed`, `controls::down`), nunca por `KeyCode`; las que nombra este documento son las de por defecto.

## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto al código porque no forman parte del contrato estable.

### `mod.rs`

#### Reexportaciones

- [`run`](frame_loop.rs) — El bucle principal: corre el juego hasta que el jugador pide salir; con un toast a la vista el HUD se aparta, salvo la mochila abierta.
  - Firma: `pub(crate) use frame_loop::run;`

### `frame_loop.rs`

#### Funciones y métodos

- [`run`](frame_loop.rs) — El bucle (con la ruta con la que arrancó el juego, que decide si `H` alterna el overlay): mide el frame, deja actualizar el mundo o salir, limpia el fondo, ensambla la escena, dibuja ordenada, pinta nubes, (si la ruta lo permite) el overlay, los controles táctiles y alimenta el `PerfLog`. Lo que se pulsa al colocar una construcción (`place_layout`, `place_key`) se atiende tras pintar el HUD, y mientras tanto el botón de acción no sale. Igual lo que se pulsa en los botones y el diálogo de lo construido (`owned_press`, `press_owned`). Con el minimapa abierto, junta las marcas de los mercados, la nave y las torres construidas (`MarkKind`). Sin brújula o sin reloj en la mochila cierra el minimapa o el dial e ignora `M` y `C` (`ClayHud::lacks_compass`, `lacks_clock`). Pasa a `fire_lights` el tamaño de la pantalla para que las luces lejanas aparezcan atenuadas. La nota de la guía sale también con un menú abierto mientras pide un clic (`guide_clicks`). Los botones de colocar los atiende aquí en supervivencia; en el editor los atiende `maker::placing` y, sin HUD, el bucle solo los pinta.
  - Firma: `pub(crate) async fn run(mut game: Game, route: Route) {`

### `space_loop.rs`

#### Funciones

- [`run_space`](space_loop.rs) — El bucle del minijuego espacial: sube la capacidad de las llamadas de dibujo de Macroquad (las mallas están troceadas para caber), corre `SpaceSession` hasta que la nave aterriza y devuelve el `SpaceExit`; `None` si la sesión no pudo arrancar (mallas o shaders). Es pegamento de ventana y GPU sin lógica propia, por eso no lleva `.test.rs`: las reglas son de `iso::space` y el trabajo de cada fotograma de `SpaceSession`.
  - Firma: `pub(crate) async fn run() -> Option<SpaceExit> {` (reexportada como `run_space`)
- [`run_scripted`](space_loop.rs) — El mismo bucle conducido por el guion de una escena con `space`: devuelve el `SpaceExit` junto con la `ScriptRun` cuando `land` aterriza la nave (el resto de pasos sigue en el mundo) y `None` si el guion acabó en el espacio.
  - Firma: `pub(crate) async fn run_scripted(scene: &Scene, setup: &SceneSpace, out: PathBuf) -> Option<(SpaceExit, ScriptRun)> {` (reexportada como `run_space_scripted`)

### `clock.rs`

#### Constantes

- [`DEFAULT_FRAME_MS`](clock.rs) — Lo que dura un fotograma a sesenta: lo que el reloj reporta cuando la medición que recibe no es una duración.
  - Firma: `pub(crate) const DEFAULT_FRAME_MS: f64 = 1000.0 / 60.0;`
- [`MAX_FRAME_MS`](clock.rs) — El fotograma más largo que el reloj reporta; más allá la página no estaba corriendo.
  - Firma: `pub(crate) const MAX_FRAME_MS: f64 = 250.0;`

#### Funciones y métodos

- [`frame_timestamp_seconds`](clock.rs) — El instante que el navegador dio a esta actualización de render, en segundos, cuando la plataforma tiene uno; en nativo, `None`. Único `unsafe` del dominio: el import `iso_frame_timestamp` de la página (declarado en `web/adapter.js`).
  - Firma: `pub(crate) fn frame_timestamp_seconds() -> Option<f64> {`
- [`FrameClock::new`](clock.rs) — Un reloj que todavía no ha visto ningún fotograma.
  - Firma: `pub(crate) fn new() -> Self {`
- [`FrameClock::tick`](clock.rs) — Cuánto cuenta que duró este fotograma, en milisegundos: parte del timestamp del navegador cuando lo hay y de la medición de la ventana cuando no, y le aplica el marcado de paso.
  - Firma: `pub(crate) fn tick(&mut self, timestamp_seconds: Option<f64>, fallback_ms: f64) -> f64 {`

#### Tipos

- [`FrameClock`](clock.rs) — El reloj del fotograma: el instante anterior, la ventana de mediciones de la que sale la cadencia y el tiempo que un fotograma aplazado todavía debe.
  - Firma: `pub(crate) struct FrameClock { last_seconds: Option<f64>, history: [f64; HISTORY_LEN], samples: usize, cursor: usize, debt_ms: f64 }`

## Detalles de implementación

### `clock.rs`

#### Constantes y funciones internas

- [`HISTORY_LEN`](clock.rs) — De cuántas mediciones es mediana la cadencia (11).
- [`SNAP_TOLERANCE`](clock.rs) — Cuánto puede alejarse una medición de un múltiplo entero de la cadencia y aun así redondearse a él (0,2 cadencias).
- [`MAX_SNAP_MULTIPLE`](clock.rs) — El múltiplo de cadencia más grande al que se redondea (4).
- [`CATCH_UP_SHARE`](clock.rs) — La fracción de cadencia que un fotograma puede durar de más o de menos mientras se devuelve el tiempo de un fotograma aplazado (0,25).
- [`MAX_DEBT_MULTIPLE`](clock.rs) — Cuánto tiempo, en cadencias, llega a deber el reloj antes de dar el resto por perdido (2).
- [`sanitised_ms`](clock.rs) — Una medición como duración: lo que no lo es pasa a `DEFAULT_FRAME_MS`, y lo que pasa de un cuarto de segundo se recorta a `MAX_FRAME_MS`.
  - Firma: `fn sanitised_ms(value: f64) -> f64 {`
- [`snap_to_cadence`](clock.rs) — La medición redondeada al múltiplo entero de cadencia más cercano, cuando está lo bastante cerca de uno.
  - Firma: `fn snap_to_cadence(raw_ms: f64, cadence_ms: f64) -> f64 {`
- [`FrameClock::measure_ms`](clock.rs) — El hueco entre esta actualización de render y la anterior, con la medición de la ventana como respaldo.
  - Firma: `fn measure_ms(&mut self, timestamp_seconds: Option<f64>, fallback_ms: f64) -> f64 {`
- [`FrameClock::record`](clock.rs) — Guarda la medición en la ventana rodante de la que sale la cadencia.
  - Firma: `fn record(&mut self, raw_ms: f64) {`
- [`FrameClock::cadence_ms`](clock.rs) — La cadencia que el navegador entrega de verdad, una vez llena la ventana: la mediana de sus mediciones, para que un fotograma aplazado no la mueva.
  - Firma: `fn cadence_ms(&self) -> Option<f64> {`
- [`FrameClock::paced_ms`](clock.rs) — La medición tal como la ve la simulación: un fotograma que duró de más entrega como mucho un cuarto de cadencia extra y queda a deber el resto; los siguientes lo devuelven a un cuarto de cadencia por fotograma.
  - Firma: `fn paced_ms(&mut self, raw_ms: f64, cadence_ms: f64) -> f64 {`

### `frame_loop.rs`

#### Tipos y funciones internas

- [`FrameMarks`](frame_loop.rs) — Los instantes que el bucle toma en un frame (arranque, fin de simulación, fin de recogida, fin de dibujo), en segundos de macroquad.
  - Firma: `struct FrameMarks { frame_start: f64, after_simulation: f64, after_collect: f64, after_draw: f64 }`
- [`frame_sample`](frame_loop.rs) — La muestra del frame para el perf log: cada sección cuesta el hueco entre dos marcas, en milisegundos; lleva aparte los milisegundos de lifecycle de chunks (`stream_ms`) y de horneado de sombras (`bake_ms`) que `FrameView` midió.
  - Firma: `fn frame_sample( frame_ms: f64, marks: FrameMarks, stream_ms: f64, bake_ms: f64, sprites: usize, chunks: usize, chunks_alive: usize, ) -> FrameSample {`

### `frame_loop.rs`

#### Constantes internas

- [`SCRIPTED_FRAME_MS`](frame_loop.rs) — Cuánto vale un fotograma mientras hay un guion corriendo: un paso fijo de la simulación, en vez de lo que midiera la ventana, para que dos corridas de la misma escena den la misma imagen.
  - Declaración: `const SCRIPTED_FRAME_MS: f64 = iso::simulation::STEP_MS;`

Bajo los menús pinta la nota de la guía (`draw_guide`), y un toque en su X la quita (`close_guide`). El guante que enseña a tocar (`Game::glove`, `draw_glove`), o en escritorio las teclas (`Game::keys`, `draw_keys`), va encima de todo, también de la mochila, y antes de las capturas.

Tras la escena y antes del HUD pinta el velo único de los menús (`ui::draw_scrim`, ver [`ui`](../ui/mod.md)); con un menú abierto o un aviso de horda (`Game::hud_cleared`) se apartan la guía, las barras, la cartera y el stick táctil, y `ClayHud::menu_up` oculta el HUD.

Antes de pintar el HUD llama a `update_news`, que le dice a la mochila si hay algo nuevo que construir.

La elección de modo del inicio (`draw_modes`) suma, con guardado online, la línea de la cuenta y su botón arriba (`ModeSet`, `save::cloud_status`, `save::cloud_email`).
