# Projectile (cliente)

Los proyectiles que lanza el jugador con un swipe: leer el gesto, volar sobre el terreno real y mostrarse con chispas y luz. La física es de [`iso::projectile`](../../crates/iso/src/projectile/mod.md); aquí solo se traduce el gesto a un rumbo y el estado a pantalla. Estado de vista: tiempo real, nunca se guarda.

**El gesto** (`aim.rs`). Un swipe de al menos `MIN_SWIPE_PX` (24 px) lanza; el rumbo sale de la misma transformación pantalla→mundo que el stick y el teclado (`touch::world_direction`) y la potencia de lo largo que sea (llega al máximo con el 45 % de la altura de la pantalla).
- **Escritorio:** arrastrar con el botón izquierdo y soltar (`MouseSwipe`); el botón derecho y el central siguen siendo la cámara. Una pulsación que empieza sobre la mochila, el botón de acción o la hotbar no cuenta.
- **Táctil:** un swipe del **segundo dedo** (`TouchControls::take_flick`), por pedido de Alex: el toque salta, el swipe lanza y la cámara son dos dedos. Cuenta si el segundo dedo se aleja `SWIPE_MIN_PX` (36 px) y se levanta en `SWIPE_MS` (350 ms). Con el stick empujado el salto es instantáneo (Alex rechazó un retraso de 90 ms para decidir); un swipe suelta el salto y queda un saltito junto con el lanzamiento. Con el stick quieto, el segundo dedo ya inicia la cámara de dos dedos; si se levanta como swipe lanza y se conserva el stick (la cámara vuelve sola por el muelle).
- Con un menú abierto, la toma de apertura o el editor no se lanza nada (`Game::read_throw`).

**El vuelo** (`view.rs`, `Shots`). `Game::fly_shots` (en `collect_light_sources`) saca el lanzamiento pendiente de la mano del jugador, avanza los proyectiles con el reloj real (`MAX_STEP_MS` 50 por si un fotograma se atasca) y añade sus lámparas a `lit_fires`. El suelo (`ground.rs`, `floor_at`) es el terreno más lo alto de cualquier entidad sólida de la columna: un proyectil por debajo de ese tope la ve como pared y rebota. Se dibuja una ascua redonda con núcleo caliente y chispas (voxels, como el wisp) tras el wisp en `collect_fires`; cada choque suelta una ráfaga y en el aire va soltando una estela. Al quedar quieto brilla `EMBER_MS` y se apaga.

**La luz.** Cada proyectil es un `FireSpot` `steady` (`SHOT_LIGHT` 0,9 de una fogata, atenuado con `glow`), así que entra por el mismo camino que fogatas y wisp: halo y bloom del PR #199, que se combinan por máximo. Solo las `MAX_LAMPS` (3) más nuevas dan luz para no desplazar al wisp ni a las fogatas de las 8 lámparas del shader.

**Pruebas.** `pr-swipe-projectiles.json` (paso `throw`, ver TESTBED.md). Sin sonido todavía.

## Catálogo de API pública

- [`throw_of`](aim.rs) — La `Throw` (rumbo y potencia) de un swipe de `offset` píxeles en una pantalla de `height`; `None` si es más corto que `MIN_SWIPE_PX`.
  - Firma: `pub(crate) fn throw_of(offset: (f32, f32), height: f32) -> Option<Throw> {`
- [`MouseSwipe::feed`](aim.rs) — Sigue el botón izquierdo y devuelve el arrastre al soltar.
  - Firma: `pub(crate) fn feed(&mut self, down: bool, at: (f32, f32), blocked: bool) -> Option<(f32, f32)> {`
- [`floor_at`](ground.rs) — El suelo de una columna para un proyectil: terreno elevado al tope de las entidades sólidas.
  - Firma: `pub(crate) fn floor_at(ground: &dyn PlayerGround, x: i32, y: i32) -> Option<Floor> {`
- [`Shots::throw`](view.rs) — Lanza desde `from` hacia `direction`; `false` durante el enfriamiento.
  - Firma: `pub(crate) fn throw(&mut self, from: [f64; 3], direction: GridPoint, power: f64) -> bool {`
- [`Shots::advance`](view.rs) — Mueve proyectiles y chispas `elapsed_ms` de tiempo real.
  - Firma: `pub(crate) fn advance(&mut self, elapsed_ms: f64, ground: &dyn Fn(i32, i32) -> Option<Floor>) {`
- [`Shots::lamps`](view.rs) — Las lámparas de los proyectiles, la más nueva primero y como mucho `MAX_LAMPS`.
  - Firma: `pub(crate) fn lamps(&self) -> Vec<FireSpot> {`
- [`Shots::collect`](view.rs) — Encola ascuas y chispas como voxels en el orden de profundidad de la escena.
  - Firma: `pub(crate) fn collect(&self, projection: ProjectionConfig, draws: &mut Vec<SpriteDraw>) {`
