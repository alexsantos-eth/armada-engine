# Lighting

Este dominio calcula luz, fases temporales, caras iluminables, recepción y proyección de sombras como datos puros. Sus resultados permiten obtener iluminación coherente sin depender de texturas, shaders o recursos de GPU.

Los algoritmos deben ser deterministas, verificables y expresar sus entradas espaciales de forma explícita. La configuración de calidad visual que dependa del backend no debe filtrarse a estas estructuras.

No crea render targets ni emite órdenes de dibujo. El cliente de presentación convierte los resultados en atlas, máscaras y materiales.


**Motor.** El horneado de sombras, las caras, la sombra recibida, el volumen de las entidades y las sombras de los fuegos viven en el motor isométrico, `iso_engine_core::lighting` ([mod.md](../../../../../engine/crates/iso-engine-core/src/lighting/mod.md), en inglés), y este módulo los reexporta: el juego los usa igual que antes, como `iso::lighting`. Aquí solo queda lo propio de Armada.

## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto a su código porque no forman parte del contrato estable.

### `phases.rs`

#### Funciones y métodos

- [`phase_at`](phases.rs) — La fase que gobierna el reloj del juego en `tick`: la atmósfera sigue el ciclo del mundo; las fases se miden en horas de la esfera (`iso::time::face_minute`), así la noche dura la mitad real.
  - Firma: `pub fn phase_at(tick: u64) -> BakePhase {`

- [`opacity`](phases.rs) — La opacidad a la que se dibujan sus sombras.
  - Firma: `pub fn opacity(&self) -> f64 {`

- [`label`](phases.rs) — El rótulo en español de una fase seleccionable.
  - Firma: `pub const fn label(self) -> &'static str {`

- [`light`](phases.rs) — La configuración de luz correspondiente a una fase seleccionable.
  - Firma: `pub const fn light(self) -> PhaseLight {`

#### Tipos

- [`BakePhase`](phases.rs) — Fase de horneado seleccionable: amanecer, día, atardecer o noche.
  - Declaración: `pub enum BakePhase { Dawn, Day, Sunset, Night }`

#### Constantes

- [`DAWN`](phases.rs) — Amanecer: el sol bajo en el este, así que las sombras se alargan y van casi rectas a lo largo del mundo `−x`.
  - Declaración: `pub const DAWN: PhaseLight = PhaseLight {`

- [`DAY`](phases.rs) — Mediodía: luz desde arriba a la derecha, sombras cortas a plena intensidad.
  - Declaración: `pub const DAY: PhaseLight = PhaseLight {`

- [`SUNSET`](phases.rs) — Atardecer: el sol bajo en el sur, sombras tan largas como las del amanecer y giradas un cuarto.
  - Declaración: `pub const SUNSET: PhaseLight = PhaseLight {`

- [`NIGHT`](phases.rs) — Noche: sin sombras de ambiente (`shadow_strength` 0); no se hornea nada y las sombras de la noche son las de las fogatas.
  - Declaración: `pub const NIGHT: PhaseLight = PhaseLight {`

- [`DAWN_START_HOUR`](phases.rs) — La primera hora del amanecer, inclusiva; antes manda la noche.
  - Declaración: `pub const DAWN_START_HOUR: u64 = 6;`

- [`DAY_START_HOUR`](phases.rs) — La primera hora del día, inclusiva.
  - Declaración: `pub const DAY_START_HOUR: u64 = 9;`

- [`SUNSET_START_HOUR`](phases.rs) — La primera hora del atardecer, inclusiva.
  - Declaración: `pub const SUNSET_START_HOUR: u64 = 17;`

- [`NIGHT_START_HOUR`](phases.rs) — La primera hora de la noche, inclusiva.
  - Declaración: `pub const NIGHT_START_HOUR: u64 = 20;`
- [`MORNING_START_HOUR`](phases.rs) — La primera hora de la mañana, inclusive.
  - Declaración: `pub const MORNING_START_HOUR: u64 = 8;`
- [`AFTERNOON_START_HOUR`](phases.rs) — La primera hora de la tarde, inclusive.
  - Declaración: `pub const AFTERNOON_START_HOUR: u64 = 15;`
- [`DUSK_START_HOUR`](phases.rs) — La primera hora del crepúsculo, inclusive.
  - Declaración: `pub const DUSK_START_HOUR: u64 = 19;`
- [`MORNING`](phases.rs) — Mañana: el sol sube por el este, sombras más cortas que las del alba y aún inclinadas al oeste.
  - Declaración: `pub const MORNING: PhaseLight = PhaseLight;`
- [`AFTERNOON`](phases.rs) — Tarde: el sol baja hacia el sur, las sombras vuelven a alargarse.
  - Declaración: `pub const AFTERNOON: PhaseLight = PhaseLight;`
- [`DUSK`](phases.rs) — Crepúsculo: la hora azul, sin sol y con el cielo aún iluminado, sombras suaves que se apagan.
  - Declaración: `pub const DUSK: PhaseLight = PhaseLight;`
