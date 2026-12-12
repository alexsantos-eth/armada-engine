# Touch

Este dominio de cliente implementa el control en pantalla para dispositivos táctiles: un único **joystick analógico flotante**. No tiene posición fija: el primer dedo que toca la pantalla coloca la base bajo el pulgar; sin dedo, descansa abajo a la derecha. La base se queda donde se colocó: arrastrar el mando más allá del borde sigue en dirección al dedo, y al soltarlo el jugador se detiene. El joystick mueve al jugador igual que el teclado, pero en analógico: el vector de caminar escala con la deflexión, y empujar hasta el tope enciende `run`, el equivalente táctil de mantener `Shift`.

El mismo dedo hace el resto, con gestos:

- **Mantener quieto** el joystick (dentro de la zona muerta) durante `HOLD_MS` recolecta: publica `gather_held` como la tecla `E`. Si el dedo vuelve a moverse deja de recolectar, y vuelve a hacerlo cuando descansa otra vez `HOLD_MS`.
- **Salto** — mientras el joystick mueve al jugador, tocar cualquier parte de la pantalla publica `jump_pressed`; otro toque mientras sigue moviéndose lo publica otra vez, que en el aire es el doble salto (el flanco `jump_pressed` actúa como el `Space` del teclado). Mientras el dedo del salto está abajo publica `jump_held`: el salto variable — al soltar el dedo se corta la subida, igual que Space en el teclado. No hay candado de carrera: deslizar el dedo más allá del borde sigue la dirección del dedo con el mando en el borde; al soltarlo el jugador se detiene.

Mientras el joystick tiene dedo, los demás dedos se ignoran salvo los que saltan: un toque nuevo mientras el jugador se mueve salta. El botón de inventario (el rectángulo `backpack_hit` de `ui`) es un rectángulo de bloqueo de saltos: un toque en él ni salta ni coloca el joystick; un toque nuevo sobre la mochila alterna el inventario, que conserva su estado al soltar el dedo. No hay botón SALTAR ni botón de acción táctil: el HUD (`ui`) no dibuja el botón de acción con controles táctiles.

El módulo decide dónde descansa el joystick y su tamaño (`layout`), cómo se traduce la deflexión a mundo (`stick`) y qué hace el dedo (`controls`). `platform` aporta la pista de plataforma: la build web pregunta al navegador con el import FFI `iso_pointer_coarse` (`(pointer: coarse)` o `maxTouchPoints > 0`), mismo patrón que `iso_route_path` e `iso_storage_*` de `web/adapter.js`; fuera de WASM siempre aporta `false`. En cualquier plataforma, el primer toque revela los controles el resto del proceso. En escritorio con ratón nunca aparecen.

El joystick se pinta **siempre encima del overlay**, con independencia de la ruta: es entrada de juego, no decoración del overlay. Con el kit de UI exportado lo dibuja `ui::draw_clay_stick` (base y mando de arcilla, mando rojo en carrera y la herramienta de lo que está al alcance sobre el mando, que se balancea mientras se recolecta); sin el kit, `TouchControls::draw` pinta círculos simples. El stick descansa invisible: se dibuja solo mientras el jugador lo usa.

El `MacroquadInput` (dominio `services`) mezcla el teclado con `TouchFrame`; cuando ambos están activos se suma el vector y se recorta a longitud 1.

## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto al código porque no forman parte del contrato estable.

### `mod.rs`

#### Reexportaciones

- [`TouchControls`](controls.rs) — Los controles: visibilidad, el dedo del joystick y el bloqueo de saltos del inventario.
  - Firma: `pub(crate) use controls::{RawTouch, RawTouchPhase, StickView, TouchControls};`
- [`StickView`](controls.rs) — Dónde se dibuja el joystick este fotograma y qué hace.
  - Firma: `pub(crate) use controls::{RawTouch, RawTouchPhase, StickView, TouchControls};`
- [`RawTouch`](controls.rs) — Un dedo tal y como lo ve la máquina de estados, en píxeles de pantalla.
  - Firma: `pub(crate) use controls::{RawTouch, RawTouchPhase, StickView, TouchControls};`
- [`RawTouchPhase`](controls.rs) — La fase del ciclo de vida de un dedo (`Started`, `Stationary`, `Moved`, `Ended`, `Cancelled`).
  - Firma: `pub(crate) use controls::{RawTouch, RawTouchPhase, StickView, TouchControls};`
- [`coarse_pointer`](platform.rs) — Pista de plataforma: `true` si el puntero principal es táctil (FFI en WASM; `false` nativo).
  - Firma: `pub(crate) use platform::coarse_pointer;`
- [`audio_unlocked`](platform.rs) — `true` cuando el jugador ya tocó la pantalla tras acabar la descarga y el navegador deja sonar el audio (FFI `iso_audio_unlocked`, que responde `web/audio-unlock.js` y `web/index.html`); siempre `true` nativo. La pantalla de carga espera aquí con «Toca para empezar» y ese toque arranca el video, siempre antes de que empiece: el toque (`touchend`/`click`) reanuda los AudioContext de miniquad y pide `audioSession = "playback"` o un audio silencioso para saltarse el interruptor de silencio de iOS.
  - Firma: `pub(crate) fn audio_unlocked() -> bool {`
- [`intro_start`](platform.rs) — Pide a la página (FFI `iso_intro_start`) que empiece a bajar el video de intro en alta calidad, en paralelo con el resto de la descarga. No hace nada en nativo.
  - Firma: `pub(crate) fn intro_start() {`
- [`intro_ready`](platform.rs) — `true` cuando el video ya está descargado (o no va a llegar); siempre `true` nativo. La carga espera aquí antes de dar la descarga por completa.
  - Firma: `pub(crate) fn intro_ready() -> bool {`
- [`reveal_intro`](platform.rs) — Avisa a la página (FFI `iso_intro_reveal`, solo la primera vez) de que el mundo ya se dibuja, para que el último fotograma del video se funda con él. No hace nada en nativo.
  - Firma: `pub(crate) fn reveal_intro() {`
- [`loading_done`](platform.rs) — Avisa a la página (FFI `iso_loading_done`, que responde `web/adapter.js`) de que la descarga terminó, para que reproduzca el video de intro con sonido, una sola vez. No hace nada en nativo.
  - Firma: `pub(crate) fn loading_done() {`
- [`intro_finished`](platform.rs) — `true` cuando el video de intro terminó o no se pudo reproducir (FFI `iso_intro_finished`); siempre `true` nativo. La pantalla de carga espera aquí junto con el toque, y al terminar carga el mundo.
  - Firma: `pub(crate) fn intro_finished() -> bool {`

### `layout.rs`

- [`TouchLayout`](layout.rs) — Dónde descansa el joystick (abajo a la derecha) y los radios de la base y el mando.
  - Firma: `pub(crate) struct TouchLayout { pub(crate) rest: (f32, f32), pub(crate) radius: f32, pub(crate) knob_radius: f32 }`
- [`TouchLayout::new`](layout.rs) — La disposición para un viewport `width` × `height`: radios escalados con la altura (0.75–1.4).
  - Firma: `pub(crate) fn new(width: f32, height: f32) -> Self {`

### `stick.rs`

#### Constantes

- [`DEADZONE`](stick.rs) — Deflexión por debajo de la cual el joystick lee como parado.
  - Declaración: `pub(crate) const DEADZONE: f64 = 0.18;`
- [`RUN_THRESHOLD`](stick.rs) — Deflexión a partir de la cual `run` se enciende, el equivalente a `Shift`.
  - Declaración: `pub(crate) const RUN_THRESHOLD: f64 = 0.8;`

- [`RUN_RELEASE`](stick.rs) — Deflexión bajo la que un stick que corre vuelve a caminar: el margen evita que un pulgar apoyado cerca de `RUN_THRESHOLD` alterne entre los dos pasos.
  - Declaración: `pub(crate) const RUN_RELEASE: f64 = 0.65;`

- [`stick_speed`](stick.rs) — Columnas por segundo que pide el stick: velocidad de caminar en proporción hasta `RUN_THRESHOLD` y de ahí hasta la de correr a fondo, sin salto donde empieza a correr (antes pasaba de 2,4 a 3,2 columnas/s de golpe y se sentía como un tirón).
  - Firma: `pub(crate) fn stick_speed(magnitude: f64) -> f64 {`

#### Tipos y funciones

- [`StickReading`](stick.rs) — El resultado de una muestra del joystick: vector de caminar (longitud ≤ 1), magnitud analógica (0–1) y el flag `run`.
  - Firma: `pub(crate) struct StickReading { pub(crate) walk: GridPoint, pub(crate) magnitude: f64, pub(crate) run: bool }`
- [`stick_reading`](stick.rs) — Traduce un desplazamiento en píxeles de pantalla respecto al centro a mundo: aplica la misma transformación que el teclado (`x = across + up`, `y = up - across`), normaliza y le da el largo que pide `stick_speed` respecto a la velocidad del paso (caminar o correr); `dy` crece hacia abajo, así que se invierte para `up`. `was_running` es el `run` de la lectura anterior, para el margen de `RUN_RELEASE`.
  - Firma: `pub(crate) fn stick_reading(dx: f64, dy: f64, radius: f64, was_running: bool) -> StickReading {`
- [`clamp_offset`](stick.rs) — La posición del mando dibujada, recortada a `radius` para que no salga de la base.
  - Firma: `pub(crate) fn clamp_offset(dx: f64, dy: f64, radius: f64) -> (f64, f64) {`

### `controls.rs`

#### Constantes

- [`HOLD_MS`](controls.rs) — Cuánto debe descansar el joystick en su zona muerta para recolectar (300 ms).

#### Tipos y funciones

- [`RawTouchPhase`](controls.rs) — La fase del ciclo de vida de un dedo.
  - Firma: `pub(crate) enum RawTouchPhase { Started, Stationary, Moved, Ended, Cancelled }`
- [`RawTouch`](controls.rs) — Un dedo en píxeles de pantalla.
  - Firma: `pub(crate) struct RawTouch { pub(crate) id: u64, pub(crate) phase: RawTouchPhase, pub(crate) x: f32, pub(crate) y: f32 }`
- [`TouchFrame`](controls.rs) — Lo que los controles piden este frame: `walk` analógico, `magnitude`, `run`, `jump_pressed` (flanco), `jump_held` (el salto variable: el dedo del salto sigue abajo) y `gather_held`.
- [`StickView`](controls.rs) — Centro de la base, posición del mando, radios, si hay dedo, si corre, si recolecta.
- [`TouchControls::new`](controls.rs) — Crea los controles; `coarse_pointer` los deja visibles desde el arranque en móviles.
  - Firma: `pub(crate) fn new(coarse_pointer: bool) -> Self {`
- [`TouchControls::visible`](controls.rs) — Si los controles se pintan: pista de plataforma o primer toque recibido.
  - Firma: `pub(crate) fn visible(&self) -> bool {`
- [`TouchControls::set_jump_block`](controls.rs) — El rectángulo del botón de inventario: un toque en él ni salta ni coloca el joystick.
  - Firma: `pub(crate) fn set_jump_block(&mut self, rect: Option<Rect>) {`
- [`TouchControls::update`](controls.rs) — Avanza la máquina de estados con los dedos del frame en el instante `now_ms`: el primer `Started` sin joystick lo coloca bajo el dedo; el dedo arrastra la base; quieto `HOLD_MS` recolecta; al soltar el stick el jugador se detiene; mientras el stick mueve al jugador, un `Started` nuevo (fuera del rectángulo de inventario) publica `jump_pressed` (el doble salto con el segundo) y, mientras ese dedo siga abajo, `jump_held` (salto variable). Devuelve el `TouchFrame`.
  - Firma: `pub(crate) fn update( &mut self, width: f32, height: f32, touches: &[RawTouch], now_ms: f64, ) -> TouchFrame {`
- [`TouchControls::view`](controls.rs) — Dónde se dibuja el joystick: bajo el dedo si hay uno, descansando en la esquina si no.
  - Firma: `pub(crate) fn view(&self, width: f32, height: f32) -> StickView {`
- [`TouchControls::draw`](controls.rs) — Pinta el joystick simple (círculos; el mando naranja en carrera) para cuando falta el kit de UI; no se pinta mientras el stick descansa idle. No-op si no es visible.
  - Firma: `pub(crate) fn draw(&self) {`

## Detalles de implementación

La conversión desde `macroquad::input::Touch` y el reloj (`get_time`) viven en `services::macroquad_adapters::poll`. Los tests cubren la colocación bajo el dedo, la base fija, los saltos por toque nuevo mientras el joystick mueve al jugador (simple y doble), el toque en el inventario bloqueado, la cancelación y un segundo dedo. La pasada de dibujo y la lectura real de `touches()` dependen de macroquad/GPU y se verifican en la build web con un móvil emulado.


**Cámara:** un segundo dedo que toca con el stick quieto (sin empujar) entrega ambos dedos a la cámara (`CameraGesture`: desplazamiento del punto medio y razón del pellizco); con el stick empujado, el segundo dedo sigue saltando.
