# Services

Este dominio declara los puertos para entrada, audio e interfaz que el cliente debe implementar. Establece límites explícitos entre reglas de juego y efectos del exterior mediante traits y tipos de intercambio.

Las interfaces deben ser pequeñas, orientadas a capacidades y no filtrar tipos del backend. Las implementaciones concretas viven en los clientes o en adaptadores de infraestructura.

No contiene lógica visual ni acceso directo a plataforma. Los cambios en un puerto deben acompañarse de pruebas de contrato en sus consumidores.


## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto a su código porque no forman parte del contrato estable.


## Detalles de implementación

Esta sección cubre las funciones y constantes internas de producción. Describe cómo se descompone el dominio, pero no constituye un contrato de compatibilidad para consumidores externos.

### `audio.rs`

#### Funciones internas

- [`play`](audio.rs) — Reproduce un sonido de una sola vez.
  - Firma: `fn play(&mut self, event: SoundEvent);`

- `play_with_volume` — Reproduce un sonido de una sola vez escalado a `volume` (0.0..=1.0). La implementación por defecto ignora el volumen y delega en `play`.
  - Firma: `fn play_with_volume(&mut self, event: SoundEvent, volume: f64) { ... }`

- `play_loop` — Sustituye el bucle actual por `sound` (`None` lo detiene). La implementación por defecto no hace nada.
  - Firma: `fn play_loop(&mut self, sound: Option<SoundLoop>) { ... }`

- `set_ambient` — Mantiene el fondo `sound` (`AmbientLoop`) sonando a `volume` (0.0..=1.0), o en silencio a `0.0`. La implementación por defecto no hace nada.
  - Firma: `fn set_ambient(&mut self, sound: AmbientLoop, volume: f64) { ... }`

- `set_volume` — Establece el volumen maestro (0.0..=1.0).
  - Firma: `fn set_volume(&mut self, volume: f64);`

Los tipos de intercambio son `SoundEvent` (`Jump`, `AirJump`, `Land`, `Footstep`, `Climb`, `Skid`, `HarvestHit`, `HarvestFell`, `ItemDrop`, `ItemCollect`, los veinticuatro del combate (`Throw`, `DartShot`, `BoulderShot`, `BoulderBurst`, `RaiderHit`, `RaiderFall`, `SparkCollect`, `PlayerHurt`, `PlayerFall`, `LevelUp`, `Upgrade`, `RaidHorn`, `RaidCleared`, `TowerBuild`, `GateSwing`, `TowerFall`, `WispLeap`, `WispStrike`, `RaiderBurst`, `TowerReady`, `Nova`, `FlameBreath`, `Bolt`, `Boon`), `InventoryOpen`, `InventoryClose`, `RabbitHop`, `CrabStep`, `BirdCall(n)` con `n < BIRD_CALLS`; es `Copy`), `SoundLoop` (`Walk(Footing)`, `Run(Footing)`, `Jetpack`), `Footing` (`Grass`, `Sand`, `Dirt`, `Stone`; `Footing::of` agrupa las superficies del terreno por cómo suenan: camino y gradas son `Stone`, tierra es `Dirt`, agua no tiene) y `AmbientLoop` (`Wind`, `Geyser`), los fondos que suenan todos a la vez, cada uno a su volumen.

#### Funciones y métodos

- [`Footing::of`](audio.rs) — Cómo suena caminar sobre `surface`; `None` sobre agua, donde nadie camina.
  - Firma: `pub fn of(surface: TerrainMaterial) -> Option<Self> {`

#### Constantes

- [`BIRD_CALLS`](audio.rs) — Cuántas frases distintas de pájaro empaqueta el cliente.
  - Declaración: `pub const BIRD_CALLS: u8 = 3;`

### `soundscape.rs`

Lo fuerte que suena el mundo desde donde está el jugador. Puro; el cliente junta las fuentes (`src/game/soundscape.rs`) y las reproduce.

- `distance_gain(distance)` — `1.0` hasta `HEARING_NEAR` (1,5 columnas), cae con el cuadrado de lo que queda hasta `0.0` en `HEARING_FAR` (12 columnas).
- `distance(a, b)` — Columnas entre dos puntos de la rejilla.
- `combined(gains)` — Varias fuentes de un tipo oídas juntas, `1 − Π(1 − g)`: dos fuegos suenan más que uno sin pasar nunca de `1.0`.
- `ease_volume(current, target, elapsed_ms)` — Un fondo camino de su nivel, con semivida `AMBIENT_EASE_HALF_LIFE_MS` (180 ms), para que lo que entra en pantalla o una racha crezcan en vez de saltar.
- `wind_level(strength, time_ms)` — El viento según el `windStrength` del bioma, con rachas lentas.
- `bird_level(phase)` — Cuánto cantan los pájaros: más al amanecer, menos de día, poco al atardecer, nada de noche.
- `bird_call_due(level, elapsed_ms, since_last_ms, roll)` — Si canta un pájaro ahora: nunca antes de `BIRD_CALL_GAP_MS` (dos minutos) desde el último, y pasado ese hueco con una probabilidad por minuto de `BIRD_CALLS_PER_MINUTE` por `level`. Con muchos árboles al amanecer sale un canto cada tres minutos más o menos; con pocos, más espaciado. Los pájaros no son un fondo continuo.
- `geyser_level(gain, blow)` — Un géiser: `GEYSER_QUIET` del volumen mientras solo humea, entero en lo alto de la erupción.
- `footfall_of(kind)` y `footfall_sounds(before, npcs, listener)` — La pisada de cada animal y las de los que pisaron desde `before` (ids y `Npc::footfalls`): una por tipo, al volumen del más cercano, para que una manada no se amontone; los que no se oyen quedan fuera.
- Constantes: `HEARING_NEAR`, `HEARING_FAR`, `AMBIENT_EASE_HALF_LIFE_MS`, `BIRDS_PER_TREE` (lo que suma un árbol al canto), `BIRD_CALL_GAP_MS`, `BIRD_CALLS_PER_MINUTE`, `GEYSER_QUIET`.

#### Funciones y métodos

- [`distance_gain`](soundscape.rs) — Qué fuerte suena una fuente a `distance` columnas, desde `1.0` dentro de [`HEARING_NEAR`] hacia abajo.
  - Firma: `pub fn distance_gain(distance: f64) -> f64 {`
- [`distance`](soundscape.rs) — Columnas entre dos puntos de la cuadrícula.
  - Firma: `pub fn distance(a: GridPoint, b: GridPoint) -> f64 {`
- [`combined`](soundscape.rs) — El nivel de varias fuentes de una clase oídas a la vez: cada una suma.
  - Firma: `pub fn combined(gains: impl IntoIterator<Item = f64>) -> f64 {`
- [`ease_volume`](soundscape.rs) — El nivel de un fondo `elapsed_ms` después de estar en `current`, de camino a `target`.
  - Firma: `pub fn ease_volume(current: f64, target: f64, elapsed_ms: f64) -> f64 {`
- [`wind_level`](soundscape.rs) — Qué fuerte sopla el viento en un bioma de `strength` (su `windStrength`, de 1,5 a 5).
  - Firma: `pub fn wind_level(strength: f64, time_ms: f64) -> f64 {`
- [`bird_level`](soundscape.rs) — Cuánto cantan los pájaros en `phase`: más al alba, menos de día, algunos al atardecer y ninguno de noche.
  - Firma: `pub fn bird_level(phase: BakePhase) -> f64 {`
- [`bird_call_due`](soundscape.rs) — Si un pájaro canta ahora: nunca antes de [`BIRD_CALL_GAP_MS`] desde el último canto (`since_last_ms`).
  - Firma: `pub fn bird_call_due(level: f64, elapsed_ms: f64, since_last_ms: f64, roll: f64) -> bool {`
- [`geyser_level`](soundscape.rs) — El nivel de un géiser según su ganancia por distancia y lo fuerte que sopla (`0.0..=1.0`).
  - Firma: `pub fn geyser_level(gain: f64, blow: f64) -> f64 {`
- [`waves_level`](soundscape.rs) — Qué fuerte suena el oleaje a `nearest` columnas del agua (`None` cuando no hay agua cerca).
  - Firma: `pub fn waves_level(nearest: Option<f64>) -> f64 {`
- [`crickets_sing`](soundscape.rs) — Si los grillos cantan en `phase`: solo de noche.
  - Firma: `pub fn crickets_sing(phase: BakePhase) -> bool {`
- [`cricket_call_due`](soundscape.rs) — Si un grillo canta ahora: nunca antes de [`CRICKET_CALL_GAP_MS`] desde el último canto (`since_last_ms`).
  - Firma: `pub fn cricket_call_due(elapsed_ms: f64, since_last_ms: f64, roll: f64) -> bool {`
- [`flies_level`](soundscape.rs) — El zumbido de un enjambre a `distance` columnas: solo llega a poca distancia.
  - Firma: `pub fn flies_level(distance: f64) -> f64 {`
- [`footfall_of`](soundscape.rs) — El sonido que hace un animal de `kind` al dar un paso.
  - Firma: `pub fn footfall_of(kind: NpcKind) -> Option<SoundEvent> {`
- [`footfall_sounds`](soundscape.rs) — Los pasos de los animales que dieron uno desde `before` (sus ids y [`Npc::footfalls`] entonces).
  - Firma: `pub fn footfall_sounds<'a>( before: &[(u64, u32)], npcs: impl IntoIterator<Item = &'a Npc>, listener: GridPoint, ) -> Vec<(SoundEvent, f64)> {`

#### Constantes

- [`HEARING_NEAR`](soundscape.rs) — Columnas dentro de las cuales una fuente suena a todo volumen.
  - Declaración: `pub const HEARING_NEAR: f64 = 1.5;`
- [`HEARING_FAR`](soundscape.rs) — Columnas más allá de las cuales una fuente no se oye.
  - Declaración: `pub const HEARING_FAR: f64 = 12.0;`
- [`AMBIENT_EASE_HALF_LIFE_MS`](soundscape.rs) — Milisegundos reales que tarda un fondo en cubrir la mitad del camino hacia un nuevo nivel.
  - Declaración: `pub const AMBIENT_EASE_HALF_LIFE_MS: f64 = 180.0;`
- [`BIRDS_PER_TREE`](soundscape.rs) — Lo que suma un árbol al canto de los pájaros a pleno volumen: un grupo de árboles canta, uno solo casi no.
  - Declaración: `pub const BIRDS_PER_TREE: f64 = 0.22;`
- [`BIRD_CALL_GAP_MS`](soundscape.rs) — Lo mínimo de tiempo real entre dos cantos de pájaro, haya los árboles que haya: dos minutos, para que un canto sea un suceso.
  - Declaración: `pub const BIRD_CALL_GAP_MS: f64 = 120_000.0;`
- [`BIRD_CALLS_PER_MINUTE`](soundscape.rs) — Probabilidad por minuto, pasado el intervalo y a pleno canto (una arboleda cerca al alba), de que un pájaro cante.
  - Declaración: `pub const BIRD_CALLS_PER_MINUTE: f64 = 1.0;`
- [`GEYSER_QUIET`](soundscape.rs) — Nivel del géiser mientras solo humea, como parte de su nivel en lo más alto de una erupción.
  - Declaración: `pub const GEYSER_QUIET: f64 = 0.3;`
- [`WAVES_REACH`](soundscape.rs) — Columnas desde el agua dentro de las cuales se oye el oleaje.
  - Declaración: `pub const WAVES_REACH: f64 = 8.0;`
- [`WAVES_LOUDEST`](soundscape.rs) — Lo más fuerte que suena el oleaje, en la orilla del agua.
  - Declaración: `pub const WAVES_LOUDEST: f64 = 0.7;`
- [`CRICKET_CALL_GAP_MS`](soundscape.rs) — Lo mínimo de tiempo real entre dos cantos de grillo: 40 segundos.
  - Declaración: `pub const CRICKET_CALL_GAP_MS: f64 = 40_000.0;`
- [`CRICKET_CALLS_PER_MINUTE`](soundscape.rs) — Probabilidad por minuto, pasado el intervalo, de que un grillo cante.
  - Declaración: `pub const CRICKET_CALLS_PER_MINUTE: f64 = 1.5;`
- [`FLIES_HEARING_SCALE`](soundscape.rs) — Hasta dónde llega un enjambre de moscas, como parte de lo que llegan otras fuentes.
  - Declaración: `pub const FLIES_HEARING_SCALE: f64 = 2.0;`

### `input.rs`

#### Funciones internas

- [`poll`](input.rs) — Sondea el estado actual de la entrada. Se llama una vez por fotograma.
  - Firma: `fn poll(&mut self) -> NormalizedInput;`
  - `NormalizedInput` lleva `walk`, `jump_pressed`, `jump_held`, `run` `jetpack_pressed` y `gather_held` (la tecla de recolectar mantenida: el trabajo sobre lo que está al alcance avanza mientras se mantiene). `jetpack_pressed` es la pulsación de la tecla que se pone el jetpack, no un mantenido: el cliente alterna el equipo con ella, y volar es mantener la tecla de salto.

### `ui.rs`

#### Funciones internas

- [`push`](ui.rs) — Envía un evento a la capa de UI.
  - Firma: `fn push(&mut self, event: UiEvent);`
