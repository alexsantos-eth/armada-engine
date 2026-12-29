# Testbed (cliente)

Este dominio de cliente corre el juego **desde un archivo de escena** en vez de desde una
persona al teclado: lee `scene.json`, construye el mundo que describe, conduce al jugador por el
mismo puerto de entrada que usa el teclado, escribe en PNG los fotogramas que le piden y
responde con un `report.json`. Las reglas viven en
[`iso::testbed`](../../crates/iso/src/testbed/mod.md); aquí está el archivo, la ventana y el
disco. La guía de uso está en [docs/TESTBED.md](../../docs/TESTBED.md).

Se arranca con `--scene <archivo>` en la build nativa (`scripts/run-scene.sh escena/scene.json`),
que es también lo que elige la ruta `Route::Script`: sin overlay, sin guardado y con el jetpack
disponible. La build web no tiene argumentos, así que nunca corre una escena.

Las hordas y los items sueltos están apagados en las escenas hasta que una da un paso `raid` (`drive.rs`, `take_raid_step`), para que ninguna captura existente cambie. `shelf` y `more` mueven la lista de construir y `row` empieza a colocar una fila; `place`, `cancel` y `turn` son los botones y `hold` mantiene pulsado el de construir. El paso `ail` deja al jugador con un solo estado, para ver su efecto de cámara. Con el editor abierto (`maker`) un paso `raid` no las enciende: `place`, `turn`, `hold` y `cancel` mueven la entidad que se está poniendo.

Cuatro decisiones que no son obvias:

- **El jugador se conduce por el puerto, no por el teclado.** `ScriptInput` implementa
  `iso::services::InputService` igual que `MacroquadInput`, así que la física, la animación y el
  audio no notan la diferencia. Ese es el motivo de que esto funcione donde inyectar eventos en
  el canvas de macroquad no funciona.
- **El reloj del fotograma es fijo mientras hay guion** (`SCRIPTED_FRAME_MS`, un paso de la
  simulación), no lo que midió la ventana. Dos corridas de la misma escena avanzan la simulación,
  el oleaje, el polvo y las nubes exactamente igual, por rápido que dibujara la máquina.
- **La captura se toma después de componer la escena**, justo tras `scene_target.present`, de
  modo que lleva el grado de color de la fase y no lleva overlay.
- **El informe lista lo que se ve**, no todo lo cargado: los chunks que dibujó el último
  fotograma (`Game::shown`). Si una edición no entró, el informe dice qué había en esa celda.

## Catálogo de API pública

### `mod.rs`

#### Reexportaciones

- [`advance`, `begin`, `write_shots`](mod.rs) — Abrir la corrida, llevar un fotograma a cabo y escribir sus capturas.
  - Firma: `pub(crate) use drive::{advance, begin, write_shots};`
- [`Turn`, `advance_space`, `begin_space`](space_drive.rs) — Una escena de espacio: coloca la nave y lleva cada fotograma del vuelo.
  - Firma: `pub(crate) use space_drive::{Turn, advance_space, begin_space};`
- [`ScriptInput`](input.rs) — La entrada de un fotograma guionizado.
  - Firma: `pub(crate) use input::ScriptInput;`
- [`ScriptRun`](run.rs) — La corrida en vuelo.
  - Firma: `pub(crate) use run::ScriptRun;`
- [`load_scene`, `out_dir`, `scene_path`](mod.rs) — De dónde sale la escena y a dónde va lo que produce.
  - Firma: `pub(crate) use scene_file::{load_scene, out_dir, scene_path};`

### `scene_file.rs`

#### Funciones y métodos

- [`scene_argument`](scene_file.rs) — La escena que nombran unos argumentos: el valor tras `--scene`, o la cola de `--scene=…`.
  - Firma: `pub(crate) fn scene_argument<'a>(arguments: impl Iterator<Item = &'a String>) -> Option<String> {`
- [`scene_path`](scene_file.rs) — La escena que le pidieron a este proceso; en web, siempre `None`.
  - Firma: `pub(crate) fn scene_path() -> Option<PathBuf> {`
- [`out_dir`](scene_file.rs) — Dónde va la salida: `out` tal cual si es absoluta, y junto al archivo de escena si no.
  - Firma: `pub(crate) fn out_dir(scene: &Path, out: &str) -> PathBuf {`
- [`shot_path`](scene_file.rs) — Dónde se escribe una captura, para un nombre que la escena ya validó.
  - Firma: `pub(crate) fn shot_path(out: &Path, name: &str) -> Option<PathBuf> {`
- [`load_scene`](scene_file.rs) — Lee la escena y dice qué tiene mal en vez de reventar.
  - Firma: `pub(crate) fn load_scene(path: &Path) -> Result<Scene, String> {`

#### Constantes

- [`SCENE_FLAG`](scene_file.rs) — El argumento que corre una escena (`--scene`).
  - Declaración: `pub(crate) const SCENE_FLAG: &str = "--scene";`
- [`REPORT_FILE`](scene_file.rs) — Cómo se llama el informe de una corrida (`report.json`).
  - Declaración: `pub(crate) const REPORT_FILE: &str = "report.json";`

### `input.rs`

#### Tipos

- [`ScriptInput`](input.rs) — La entrada de un fotograma guionizado, entregada por el mismo puerto que el teclado.
  - Declaración: `pub(crate) struct ScriptInput { pub frame: NormalizedInput }`

### `run.rs`

#### Tipos

- [`ScriptRun`](run.rs) — Una corrida en vuelo: los pasos que quedan, a dónde va su salida y lo que tiene que contar.
  - Declaración: `pub(crate) struct ScriptRun { script, out, written, notes }`

#### Funciones y métodos

- [`new`](run.rs) — Una corrida de los pasos de una escena escribiendo en `out`.
  - Firma: `pub(crate) fn new(scene: &Scene, out: PathBuf) -> Self {`
- [`out`](run.rs) — Dónde se escriben las capturas y el informe de esta corrida.
  - Firma: `pub(crate) fn out(&self) -> &Path {`
- [`frame`](run.rs) — El fotograma que toca ahora, anotando lo que el guion tenga que decir de él.
  - Firma: `pub(crate) fn frame(&mut self, lit: bool) -> ScriptFrame {`
- [`note`](run.rs) — Anota algo que merece aparecer en el informe.
  - Firma: `pub(crate) fn note(&mut self, text: String) {`
- [`wrote`](run.rs) — Anota una captura que llegó al disco.
  - Firma: `pub(crate) fn wrote(&mut self, name: &str) {`
- [`report`](run.rs) — El informe de la corrida tal como está, para el estado que el cliente lee del mundo.
  - Firma: `pub(crate) fn report(&self, player: Option<ReportPlayer>, entities: Vec<ReportEntity>, phase: BakePhase) -> Report {`
- [`phase_name`](run.rs) — El nombre con el que una escena llama a una fase del día.
  - Firma: `pub(crate) const fn phase_name(phase: BakePhase) -> &'static str {`
- [`summary`](run.rs) — La línea que imprime una corrida terminada, para que la terminal diga qué pasó sin abrir el informe.
  - Firma: `pub(crate) fn summary(report: &Report) -> String {`
- [`shots_asked`](run.rs) — Las capturas que pide una escena, para anunciarlas antes de correr.
  - Firma: `pub(crate) fn shots_asked(scene: &Scene) -> Vec<String> {`

### `space_drive.rs`

Pegamento del vuelo (la sesión se carga con GPU), con la decisión pura `turn_after` probada aparte. `app::run` mira primero si la escena trae `space`: si la trae, `loops::run_space_scripted` vuela el guion y, si `land` aterriza la nave, entrega la `ScriptRun` ya empezada a `begin_with` para que el resto de pasos corra en el mundo del planeta (los fotogramas y los pasos cuentan juntos).

- [`begin_space`](space_drive.rs) — Enciende o apaga el táctil, pone el sistema, el reloj y la nave que pide `space` y anota lo que no se pudo cumplir.
  - Firma: `pub(crate) fn begin_space(session: &mut SpaceSession, scene: &Scene, setup: &SceneSpace, out: PathBuf) -> ScriptRun {`
- [`advance_space`](space_drive.rs) — Toma el fotograma que toca: avanza el vuelo con lo que sostiene el guion y dice si hay que dibujarlo (`Frame`, con sus capturas), si aterrizó (`Landed`) o si el guion acabó en el espacio (`Over`, con el informe escrito).
  - Firma: `pub(crate) fn advance_space(session: &mut SpaceSession, run: &mut ScriptRun) -> Turn {`

### `drive.rs`

Pegamento con la ventana, el mundo y el disco: sin decisiones propias, se comprueba con una
corrida real (`scripts/run-scene.sh`), por la excepción de FILE_STRUCTURE para código atado a GPU
y E/S.

#### Funciones y métodos

- [`begin`](drive.rs) — Abre la corrida que describe la escena: fija su luz, construye lo que pide y pone al jugador donde lo quiere.
  - Firma: `pub(crate) fn begin(game: &mut Game, scene: &Scene, out: PathBuf) {`
- [`advance`](drive.rs) — Lleva a cabo el fotograma que pide el guion y devuelve la entrada del jugador; `None` termina el proceso con el informe escrito.
  - Firma: `pub(crate) fn advance(game: &mut Game) -> Option<(NormalizedInput, Vec<String>)> {`
- [`begin_with`](drive.rs) — Como `begin`, con una corrida que ya dio sus primeros pasos en el espacio.
  - Firma: `pub(crate) fn begin_with(game: &mut Game, scene: &Scene, run: ScriptRun) {`
- [`write_shots`](drive.rs) — Escribe las capturas que pidió este fotograma, ya con él en pantalla.
  - Firma: `pub(crate) fn write_shots(game: &mut Game, names: &[String]) {`
- [`write_run_shots`](drive.rs) — Lo mismo para una corrida suelta (la del vuelo).
  - Firma: `pub(crate) fn write_run_shots(run: &mut ScriptRun, names: &[String]) {`

La cabecera de la escena también reparte herramientas (`tools`, ids que `Toolbelt::give` acepta) además de `carry` y `wallet`.

Los pasos `raid` con `owned` y `guide` tocan los botones de lo construido, o de la nave, que esté al lado y ponen la guía en un paso; en las escenas la guía está apagada hasta entonces. `lesson` enseña un solo gesto con el guante (pide `touch`). Una escena que tale o pique declara sus herramientas en `tools`: el jugador ya no empieza con ninguna.

El paso `raid` con `give` mete material en la mochila a mitad de escena.
