# Gui

Este dominio de cliente escribe los **datos (stats) como texto plano** sobre la escena, sin marcos, botones ni título: la lectura del mundo (posición, movimiento, chunks, hora `HH:MM`), la semilla, el rendimiento y los mensajes transitorios, apilados abajo a la izquierda. No toca el mundo ni la cámara. Los datos empiezan ocultos: `H` los muestra en `/` y, en `/maker`, el interruptor «Mostrar datos» de Ajustes (o `H`). La ruta `/playground` y su interfaz de desarrollo ya no existen.

Los datos están **ocultos al arrancar** en todas las rutas. La ruta decide además **qué se arranca**: `/maker` carga un único chunk plano y abre el editor de mundo (ver [`src/maker/`](../maker/mod.md)) en vez de transmitir el mundo procedural. La build nativa no tiene ruta y la toma de sus argumentos: `--maker` abre el editor, sin argumentos corre el juego tal como se presenta; la tecla `H` muestra u oculta los datos en `Plain`, `--space` abre el minijuego espacial (ver [`src/space/`](../space/mod.md); `/space` en web), que al aterrizar entrega el control al juego normal, y `--scene <archivo>` corre una escena guionizada (ver [`src/testbed/`](../testbed/mod.md)), que tampoco pinta overlay ni toca la partida guardada. La regla vive en `route.rs` y se consulta una vez por proceso, antes de que arranque el bucle.

El **jetpack** vale en cualquier ruta. Se alterna con la tecla `J` o, con el overlay visible, con el botón que sigue a los de fase, y el estado vive en `game::state::Game` (`jetpack`), que el bucle pasa al HUD y `game::frame` baja al jugador con `iso::player::set_player_jetpack`. Llevarlo puesto no vuela por sí solo: volar es mantener la tecla de salto en el aire.

La división es deliberada: `push_hud_update` publica lo que el jugador está haciendo mediante el servicio de UI (`UiEvent::HudUpdate`), y `draw_hud` renderiza lo que ese servicio retiene, incluidos los mensajes efímeros, que se vacían al pintarlos.

El HUD del juego (barra de slots, globo de aviso, botón de acción y números voladores) vive en el subdominio [`ui/`](../ui/mod.md): el kit de UI exportado a sprites (`content/ui/`) y dibujado con Macroquad, igual en nativo y en web.

## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto al código porque no forman parte del contrato estable.

### `mod.rs`

#### Reexportaciones

- [`draw_hud`](hud.rs) — Pinta el overlay completo y devuelve la fase de sombras pulsada, si hubo una.
  - Firma: `pub(crate) use hud::{PerfCounts, draw_hud, push_hud_update};`
- [`push_hud_update`](hud.rs) — Publica la lectura de este fotograma (posición, elevación, movimiento, chunks) al servicio de UI.
  - Firma: `pub(crate) use hud::{draw_hud, push_hud_update};`
- [`Route`](route.rs) — Lo que corre este proceso: `Plain`, `Maker`, `Script` o `Space`.
  - Firma: `pub(crate) use route::{Route, current};`
- [`current`](route.rs) — La ruta de este proceso: el camino de la página en web, los argumentos en nativo.
  - Firma: `pub(crate) use route::{Route, current};`

### `route.rs`

#### Tipos

- [`Route`](route.rs) — La ruta de este proceso: `Plain` (el juego), `Maker` (el editor) `Script` (corrida guionizada, solo nativa) o `Space` (minijuego espacial; no pinta overlay ni toca la partida).
  - Declaración: `pub(crate) enum Route { Plain, Maker, Script, Space }`

#### Funciones y métodos

  - Firma: `pub(crate) fn shows_overlay(self) -> bool {`
- [`starts_in_space`](route.rs) — Si esta ruta arranca en el espacio y aterriza en el juego normal: solo `Space`.
  - Firma: `pub(crate) fn starts_in_space(self) -> bool {`

- [`keeps_the_save`](route.rs) — Si esta ruta carga y escribe la partida del jugador: `Plain` sí; el editor y una corrida guionizada trabajan sobre un mundo propio y no la tocan.
  - Firma: `pub(crate) fn keeps_the_save(self) -> bool {`
- [`edits_the_world`](route.rs) — Si esta ruta edita un chunk a mano en vez de transmitir el mundo.
  - Firma: `pub(crate) fn edits_the_world(self) -> bool {`
- [`current`](route.rs) — En WASM consulta `window.location.pathname` mediante el import `iso_route_path` del bundle y aplica `route_for_path`; fuera de WASM lee los argumentos del proceso con `native_route`.
  - Firma: `pub(crate) fn current() -> Route {`

### `hud.rs`

#### Funciones y métodos

- [`push_hud_update`](hud.rs) — Encola `UiEvent::HudUpdate` con la posición, la elevación, el movimiento y los chunks descubiertos.
  - Firma: `pub(crate) fn push_hud_update(ui: &mut MacroquadUi, player: &PlayerState, animation: &PlayerAnimation, elevation: i32, chunks: usize) {`
- [`draw_hud`](hud.rs) — Dibuja el título, la ayuda y, cuando hay una fase seleccionable, los botones de fase (con la activa resaltada), el interruptor del jetpack a continuación de ellos, el estado del mundo con `ui.hud` (incluida la hora `HH:MM` del reloj del mundo, como `clock`), el panel de rendimiento y los mensajes; devuelve lo pulsado y vacía los mensajes.
  - Firma: `pub(crate) fn draw_hud(ui: &mut MacroquadUi, perf: &PerfLog, counts: PerfCounts, frame_ms: f64, world: HudWorld<'_>) -> HudClicks {`

#### Tipos

- [`HudWorld`](hud.rs) — Lo que el overlay cuenta del mundo este fotograma: si los controles táctiles están en pantalla, la fase seleccionable, si el jugador lleva jetpack y la hora del reloj.
  - Declaración: `pub(crate) struct HudWorld<'a> { pub touch_visible: bool, pub phase: Option<BakePhase>, pub jetpack: bool, pub clock: &'a str }`
- [`HudClicks`](hud.rs) — Lo que se pulsó en el overlay: la fase elegida, si la hubo, y si se tocó el interruptor del jetpack.
  - Declaración: `pub(crate) struct HudClicks { pub phase: Option<BakePhase>, pub jetpack: bool }`

## Detalles de implementación

### `route.rs`

#### Funciones internas

- [`MAKER_FLAG`](route.rs) — El argumento que abre el editor en una build nativa (`--maker`).
  - Firma: `const MAKER_FLAG: &str = "--maker";`
- [`SCENE_FLAG`](route.rs) — El argumento que corre un archivo de escena (`--scene`); la escena misma la lee `testbed::scene_path`.
  - Firma: `const SCENE_FLAG: &str = "--scene";`
- [`browser_path`](route.rs) — Lee `window.location.pathname` en WASM mediante el import `iso_route_path` (mismo patrón FFI acotado que `save::persistence`); devuelve `None` si el host falla.
  - Firma: `fn browser_path() -> Option<String> {`
- [`route_for_path`](route.rs) — La regla pura de la web: `/maker` es el editor, con barra final opcional; cualquier otra ruta es la presentación limpia. Se prueba en `route.test.rs`.
  - Firma: `fn route_for_path(path: &str) -> Route {`
- [`native_route`](route.rs) — La regla pura de nativo: el playground salvo que los argumentos pidan otra cosa; el último argumento de ruta es el que cuenta. Se prueba en `route.test.rs`.
  - Firma: `fn native_route<'a>(arguments: impl Iterator<Item = &'a String>) -> Route {`

### `hud.rs`

#### Funciones internas

- [`Readout`](hud.rs) — Los datos de la línea de lectura del mundo, con la hora del reloj como `HH:MM` ya formateada. El `fps` es el de la ventana de rendimiento (`PerfLog::fps`), no el recíproco instantáneo de macroquad, que un tirón desboca.
  - Declaración: `struct Readout<'a> { x: f64, y: f64, elevation: i32, motion: &'a str, chunks: usize, clock: &'a str, fps: f64, frame_ms: f64, }`

- [`world_readout_line`](hud.rs) — La línea de lectura del mundo: posición, elevación, movimiento, chunks, hora del reloj del mundo y coste del fotograma. Se prueba en `hud.test.rs`.
  - Firma: `fn world_readout_line(readout: &Readout<'_>) -> String {`
- [`readout_colour`](hud.rs) — Colour del readout: `LIME` hasta 20 ms, `ORANGE` hasta 33.4 ms, `RED` por encima.
  - Firma: `fn readout_colour(frame_max: f64) -> Color {`
- [`help_line`](hud.rs) — La línea de controles del título: los atajos de teclado, o los del táctil (joystick, mantener para recolectar y tocar la pantalla para saltar) cuando los controles están visibles. Se prueba en `hud.test.rs`.
  - Firma: `fn help_line(touch_visible: bool) -> &'static str {`
- [`phase_button_hit`](hud.rs) — Devuelve la fase del botón que contiene el punto de pantalla dado; se prueba en `hud.test.rs`.
  - Firma: `fn phase_button_hit(x: f32, y: f32) -> Option<BakePhase> {`
