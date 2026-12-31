# Camera

Este dominio modela la cámara como estado de juego: foco, desplazamiento, proyección a pantalla y selección de chunks visibles. Permite decidir qué región observar sin depender de una ventana, un dispositivo de entrada o una API de gráficos.

Los cálculos deben ser deterministas y operar con los tipos espaciales del crate. La visibilidad describe una consulta de mundo, no una orden de renderizado.

No crea cámaras de una biblioteca externa, no dibuja ni aplica transformaciones de GPU. El cliente adapta estos resultados a su backend visual.


**Motor.** La geometría de la cámara y la visibilidad de chunks viven en el motor isométrico, `iso_engine_core::camera` ([mod.md](../../../../../engine/crates/iso-engine-core/src/camera/mod.md), en inglés), y este módulo los reexporta: el juego los usa igual que antes, como `iso::camera`. Aquí solo queda lo propio de Armada.

## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto a su código porque no forman parte del contrato estable.

### `focus.rs`

#### Funciones y métodos

- [`new`](focus.rs) — Un foco ya asentado sobre la cara superior sobre la que se alza `at`, para que la sesión no comience con un barrido.
  - Firma: `pub fn new(at: &PlayerRenderPosition) -> Self {`

- [`level`](focus.rs) — El nivel que muestra ahora, en bloques por encima de la elevación cero.
  - Firma: `pub fn level(&self) -> f64 {`

- [`aim_level`](focus.rs) — El nivel hacia el que se dirige, antes de cualquier persecución: la cara superior bajo el jugador.
  - Firma: `pub fn aim_level(&self) -> f64 {`

- [`rising`](focus.rs) — Si aún está ascendiendo hacia una cara superior más alta.
  - Firma: `pub fn rising(&self) -> bool {`

- [`advance`](focus.rs) — El nivel que mostrar para el jugador en `at`.
  - Firma: `pub fn advance( &mut self, at: &PlayerRenderPosition, motion: PlayerMotionType, elapsed_ms: f64, smooth_ms: f64, ) -> f64 {`

- [`ground`](focus.rs) — [`Self::advance`] como el punto de suelo en el que la cámara se centra.
  - Firma: `pub fn ground( &mut self, at: &PlayerRenderPosition, motion: PlayerMotionType, elapsed_ms: f64, projection: ProjectionConfig, ) -> GridPoint {`

#### Constantes

- [`CAMERA_RISE_MS_PER_BLOCK`](focus.rs) — Milisegundos reales que tarda la cámara en ascender un bloque hacia una cara superior más alta a la que el jugador no trepó.
  - Declaración: `pub const CAMERA_RISE_MS_PER_BLOCK: f64 = PLAYER_CLIMB_MS;`

- [`CAMERA_LEVEL_SMOOTH_MS`](focus.rs) — Cuánto tarda el nivel que muestra una cámara en asentarse en el nivel al que apunta.
  - Declaración: `pub const CAMERA_LEVEL_SMOOTH_MS: f64 = 65.0;`

## Detalles de implementación

Esta sección cubre las funciones y constantes internas de producción. Describe cómo se descompone el dominio, pero no constituye un contrato de compatibilidad para consumidores externos.

### `focus.rs`

#### Constantes internas

- [`LEVEL_SNAP`](focus.rs) — Bloques por debajo de los cuales el nivel que muestra la cámara se asienta en el nivel al que apunta.
  - Declaración: `const LEVEL_SNAP: f64 = 0.002;`

- [`LEVEL_SNAP_SPEED`](focus.rs) — Bloques por segundo por debajo de los cuales el muelle cuenta como detenido, para el asentamiento anterior.
  - Declaración: `const LEVEL_SNAP_SPEED: f64 = 0.05;`

