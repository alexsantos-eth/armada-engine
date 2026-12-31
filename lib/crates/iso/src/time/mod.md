# Time

Este dominio define el reloj lógico del juego y sus conversiones temporales. Ofrece una representación estable del paso del tiempo sin depender de relojes del sistema ni de la frecuencia de actualización.

Las unidades y límites de conversión deben ser explícitos para evitar mezclar tiempo real, ticks y fases de simulación. Las reglas temporales compartidas se centralizan aquí.

No obtiene la hora actual ni programa eventos de plataforma. Los clientes alimentan el reloj lógico con el tiempo que observan.


## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto a su código porque no forman parte del contrato estable.

### `clock.rs`

#### Funciones y métodos

- [`new`](clock.rs) — Construye una instancia nueva con los valores iniciales indicados por los parámetros.
  - Firma: `pub fn new(tick: u64) -> Self {`

- [`advance`](clock.rs) — Avanza atómicamente; el desbordamiento deja el reloj sin cambios.
  - Firma: `pub fn advance(&mut self, ticks: u64) -> Result<u64, ClockOverflow> {`

- [`sky_at`](clock.rs) — Cuántos cambios de fase lleva el mundo y cuántos ticks faltan para el siguiente (`Sky`); las hordas salen en ellos.
  - Firma: `pub fn sky_at(tick: u64) -> Sky {`

- [`face_minute`](clock.rs) — El minuto del día que marca la esfera: la noche dura la mitad real (4 h 30) y su tiempo se reparte entre las otras fases, que la esfera muestra con sus horas de siempre.
  - Firma: `pub fn face_minute(tick: u64) -> u64 {`

- [`clock_time`](clock.rs) — Hora del día (`ClockTime`) correspondiente a `tick`.
  - Firma: `pub fn clock_time(tick: u64) -> ClockTime {`

- [`format_clock_time`](clock.rs) — Formatea `time` como `HH:MM` (24 h).
  - Firma: `pub fn format_clock_time(time: ClockTime) -> String {`

#### Constantes

- [`TICKS_PER_SECOND`](clock.rs) — Ticks por segundo del reloj lógico (20): es la frecuencia del paso fijo del motor, reexportada.
  - Declaración: `pub use iso_engine_core::simulation::TICKS_PER_SECOND;`

- [`TICKS_PER_DAY`](clock.rs) — Define cuántos ticks lógicos forman un día de juego.
  - Declaración: `pub const TICKS_PER_DAY: u64 = 20 * 60 * TICKS_PER_SECOND;`

- [`TICKS_PER_HOUR`](clock.rs) — Define cuántos ticks lógicos forman una hora de juego.
  - Declaración: `pub const TICKS_PER_HOUR: u64 = TICKS_PER_DAY / 24;`

- [`WORLD_START_TICK`](clock.rs) — Define el tick lógico desde el que comienza un mundo nuevo.
  - Declaración: `pub const WORLD_START_TICK: u64 = 6 * TICKS_PER_HOUR;`


### `dial.rs`

El dial del día: dónde cae la hora en una esfera (mediodía arriba, medianoche abajo, amanecer a la izquierda) y qué fase manda ahí.

- [`DayDial`](dial.rs) — La hora (minutos desde medianoche) y la fase vigente; `at(tick, fase)` lee el reloj y, si una escena fuerza otra fase, se coloca en el medio de esa fase.
- [`PHASES`](dial.rs) — Las siete fases en el orden del día.
- [`phase_hours`](dial.rs), [`phase_start_turn`](dial.rs), [`phase_at_turn`](dial.rs) — Horas de una fase, dónde empieza en la esfera y qué fase manda en un punto de ella.
- [`body_direction`](dial.rs) — El desplazamiento unitario (x a la derecha, y hacia abajo) del sol o la luna a una vuelta del día.

#### Funciones y métodos

- [`DayDial::at`](dial.rs) — El dial para el reloj en `tick` con `phase` al mando.
  - Firma: `pub fn at(tick: u64, phase: BakePhase) -> Self {`
- [`DayDial::turn`](dial.rs) — Cuánto lleva el día el dial, de 0 (medianoche) a casi 1.
  - Firma: `pub fn turn(self) -> f32 {`
- [`DayDial::sun_up`](dial.rs) — Si el sol es el astro del cielo; desde el crepúsculo es la luna.
  - Firma: `pub fn sun_up(self) -> bool {`
- [`DayDial::hour_minute`](dial.rs) — La hora y el minuto para la etiqueta.
  - Firma: `pub fn hour_minute(self) -> (u32, u32) {`

## Detalles de implementación

Esta sección cubre las funciones y constantes internas de producción. Describe cómo se descompone el dominio, pero no constituye un contrato de compatibilidad para consumidores externos.

### `clock.rs`

#### Funciones internas

- [`default`](clock.rs) — Implementación de `Default`: el reloj arranca en `WORLD_START_TICK`.
  - Firma: `fn default() -> Self {`
