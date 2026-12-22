# Space

Este dominio es el minijuego de exploración espacial en puro dominio (sin Macroquad): una galaxia generada desde la semilla, sistemas solares con estrella, planetas, cinturones y portal de salto, la nave con su vuelo, los meteoros, las colisiones y la aproximación para aterrizar. Diseño completo en `docs/ESPACIO.md`.

Todo es determinista: la misma semilla da la misma galaxia, los mismos sistemas y los mismos meteoros. La generación usa un SplitMix64 propio (`math::Rng`, `hash3`) y la trigonometría de `det_math`; no hay `rand`. El mundo es de mano derecha con +y arriba; unidades de mundo y segundos.

`SpaceState` es el punto de entrada del cliente: dueño de galaxia, sistema actual, nave, meteoros y reloj. Su `step` devuelve `SpaceEvent`; el cliente decide qué hacer con `Land` (abrir el mundo con `world_seed_for`) y dibuja el resto.

Detalle de diseño: las órbitas se reparten en franjas radiales hacia fuera desde la estrella (planeta: órbita ± radio de aproximación + margen; cinturón: anillo con relleno), por lo que nada se solapa. El portal y la aparición quedan fuera de la última franja, separados entre sí. Los meteoros se siembran por celdas 3D de 80 unidades dentro de un radio de 2 celdas, con tope de 60; los cinturones son densos y el resto escaso. Los planetas son sólidos y no se atraviesan; la estrella es sólida y daña. Tras un golpe hay 1,5 s de invulnerabilidad. Con casco 0 la nave reaparece en la aparición con casco lleno. El salto conserva el casco.

## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto a su código porque no forman parte del contrato estable.

### `math.rs`

- [`Vec3::new`](math.rs) — Vector 3D de `f32` en unidades de mundo; incluye `dot`, `cross`, `length`, `length_sq`, `distance`, `normalized`, `to_array` y los operadores `+ - * -neg`.
  - Firma: `pub const fn new(x: f32, y: f32, z: f32) -> Self {`

- [`sin / cos`](math.rs) — Seno y coseno deterministas (vía `det_math`).
  - Firma: `pub fn sin(x: f32) -> f32 {` y `pub fn cos(x: f32) -> f32 {`

- [`wrap_angle`](math.rs) — Lleva un ángulo a `(-π, π]`.
  - Firma: `pub fn wrap_angle(a: f32) -> f32 {`

- [`forward_from`](math.rs) — Vector unitario hacia delante; yaw 0 mira a +z y el yaw positivo gira hacia +x.
  - Firma: `pub fn forward_from(yaw: f32, pitch: f32) -> Vec3 {`

- [`yaw_toward`](math.rs) — Yaw que apunta en la dirección horizontal `(dx, dz)`.
  - Firma: `pub fn yaw_toward(dx: f32, dz: f32) -> f32 {`

- [`Pose`](math.rs) — Posición y orientación; `forward()` y `axes() -> (right, up, forward)` con alabeo para armar la matriz del modelo. Alabeo positivo = ala derecha abajo.
  - Firma: `pub struct Pose { pub position: Vec3, pub yaw: f32, pub pitch: f32, pub roll: f32 }`

- [`hash3`](math.rs) — Hash SplitMix64 de una semilla y tres enteros.
  - Firma: `pub fn hash3(seed: u64, a: i64, b: i64, c: i64) -> u64 {`

- [`Rng`](math.rs) — Generador SplitMix64 determinista, sin `rand`.
  - Firma: `pub struct Rng { .. }` con `new(seed)`, `next_u64`, `unit`, `range(lo, hi)`, `below(n)`, `direction()`

#### Funciones y métodos

- [`Vec3::dot`](math.rs) — Producto escalar.
  - Firma: `pub fn dot(self, o: Vec3) -> f32 {`
- [`Vec3::cross`](math.rs) — Producto vectorial.
  - Firma: `pub fn cross(self, o: Vec3) -> Vec3 {`
- [`Vec3::length_sq`](math.rs) — Longitud al cuadrado.
  - Firma: `pub fn length_sq(self) -> f32 {`
- [`Vec3::length`](math.rs) — Longitud.
  - Firma: `pub fn length(self) -> f32 {`
- [`Vec3::distance`](math.rs) — Distancia a otro vector.
  - Firma: `pub fn distance(self, o: Vec3) -> f32 {`
- [`Vec3::normalized`](math.rs) — Vector unitario, o cero cuando la longitud es despreciable.
  - Firma: `pub fn normalized(self) -> Vec3 {`
- [`Vec3::to_array`](math.rs) — El vector como arreglo `[x, y, z]`.
  - Firma: `pub fn to_array(self) -> [f32; 3] {`
- [`sin`](math.rs) — Seno determinista de `x` radianes.
  - Firma: `pub fn sin(x: f32) -> f32 {`
- [`cos`](math.rs) — Coseno determinista de `x` radianes.
  - Firma: `pub fn cos(x: f32) -> f32 {`
- [`Pose::forward`](math.rs) — El vector hacia adelante de la pose.
  - Firma: `pub fn forward(&self) -> Vec3 {`
- [`Pose::axes`](math.rs) — `(derecha, arriba, adelante)` ortonormales incluyendo el alabeo, para armar una matriz de modelo.
  - Firma: `pub fn axes(&self) -> (Vec3, Vec3, Vec3) {`
- [`Rng::next_u64`](math.rs) — El siguiente número de 64 bits del generador.
  - Firma: `pub fn next_u64(&mut self) -> u64 {`
- [`Rng::unit`](math.rs) — Uniforme en `[0, 1)`.
  - Firma: `pub fn unit(&mut self) -> f32 {`
- [`Rng::range`](math.rs) — Uniforme en `[lo, hi)`.
  - Firma: `pub fn range(&mut self, lo: f32, hi: f32) -> f32 {`
- [`Rng::below`](math.rs) — Entero uniforme en `[0, n)`; `n` cero da 0.
  - Firma: `pub fn below(&mut self, n: u32) -> u32 {`
- [`Rng::direction`](math.rs) — Vector unitario uniforme.
  - Firma: `pub fn direction(&mut self) -> Vec3 {`

#### Constantes

- [`Vec3::ZERO`](math.rs) — El vector cero.
  - Declaración: `pub const ZERO: Vec3 = Vec3::new(0.0, 0.0, 0.0);`
- [`Vec3::Y`](math.rs) — El vector unitario del eje Y.
  - Declaración: `pub const Y: Vec3 = Vec3::new(0.0, 1.0, 0.0);`

### `galaxy.rs`

- [`Galaxy`](galaxy.rs) — Galaxia de la semilla; `home()`, `next(id)` (portal al siguiente sistema) y `seed()`.
  - Firma: `pub fn from_seed(seed: u64) -> Self {`

- [`Galaxy::system`](galaxy.rs) — Genera el sistema `id`; puro en `(semilla, id)`.
  - Firma: `pub fn system(&self, id: SystemId) -> StarSystem {`

- [`SystemId`](galaxy.rs) — Índice de un sistema en la galaxia.
  - Firma: `pub struct SystemId(pub u32);`

#### Funciones y métodos

- [`Galaxy::from_seed`](galaxy.rs) — La galaxia que crece de una semilla.
  - Firma: `pub fn from_seed(seed: u64) -> Self {`
- [`Galaxy::seed`](galaxy.rs) — La semilla de la galaxia.
  - Firma: `pub fn seed(&self) -> u64 {`
- [`Galaxy::home`](galaxy.rs) — El sistema donde empieza la nave.
  - Firma: `pub fn home(&self) -> SystemId {`
- [`Galaxy::next`](galaxy.rs) — El sistema al que lleva la puerta de `id`.
  - Firma: `pub fn next(&self, id: SystemId) -> SystemId {`

### `system.rs`

- [`StarSystem::generate`](system.rs) — Estrella, 3–6 planetas, 1–2 cinturones, portal y pose de aparición. Las órbitas se reparten en franjas radiales hacia fuera, así que planetas, cinturones y estrella nunca se solapan.
  - Firma: `pub fn generate(id: SystemId, seed: u64) -> Self {`

- [`StarSystem::belt_density_at`](system.rs) — Densidad de cinturón en `p` (0 fuera), con los cinturones ensanchados `pad`.
  - Firma: `pub fn belt_density_at(&self, p: Vec3, pad: f32) -> f32 {`

- [`StarSystem::planet / extent`](system.rs) — Busca un planeta por id; radio del borde del sistema (el portal).
  - Firma: `pub fn planet(&self, id: PlanetId) -> Option<&Planet> {` y `pub fn extent(&self) -> f32 {`

- [`planet_position`](system.rs) — Posición del planeta en el instante `t`.
  - Firma: `pub fn planet_position(planet: &Planet, t_seconds: f64) -> Vec3 {`

- [`Belt::contains`](system.rs) — Si `p` cae dentro del cinturón ensanchado `pad`.
  - Firma: `pub fn contains(&self, p: Vec3, pad: f32) -> bool {`

- [`Tipos`](system.rs) — `Star { radius, color }`, `Planet { id, orbit_radius, orbit_speed, phase, height, radius, spin, tint, approach_radius }`, `Belt { inner_radius, outer_radius, thickness, density }`, `Gate { position, radius, trigger_radius }`, `StarSystem { id, seed, star, planets, belts, gate, spawn }`, `PlanetId { system, index }`.
  - Firma: `pub struct Star / Planet / Belt / Gate / StarSystem / PlanetId`

#### Funciones y métodos

- [`StarSystem::extent`](system.rs) — El borde exterior de todo lo generado (cinturones y bandas de planetas).
  - Firma: `pub fn extent(&self) -> f32 {`
- [`StarSystem::planet`](system.rs) — El planeta en el índice dado.
  - Firma: `pub fn planet(&self, id: PlanetId) -> Option<&Planet> {`

#### Constantes

- [`GATE_TRIGGER_RADIUS`](system.rs) — Radio de la esfera que dispara la puerta de salto.
  - Declaración: `pub const GATE_TRIGGER_RADIUS: f32 = 40.0;`

### `ship.rs`

- [`Ship::new`](ship.rs) — Nave en crucero con el casco lleno.
  - Firma: `pub fn new(pose: Pose) -> Self {`

- [`Ship::step`](ship.rs) — Giro suavizado, alabeo visual, crucero/impulso y amortiguación; el cabeceo se limita a ±60°.
  - Firma: `pub fn step(&mut self, input: ShipInput, dt: f32) {`

- [`Ship::take_hit / respawn`](ship.rs) — Resta un punto de casco salvo invulnerabilidad (devuelve si hubo daño); reaparece con casco lleno.
  - Firma: `pub fn take_hit(&mut self) -> bool {` y `pub fn respawn(&mut self, pose: Pose) {`

- [`ShipInput`](ship.rs) — `yaw` positivo gira a la derecha, `pitch` positivo sube el morro; ambos en -1..1.
  - Firma: `pub struct ShipInput { pub yaw: f32, pub pitch: f32, pub boost: bool }`

- [`Constantes`](ship.rs) — Parámetros de vuelo documentados en el código (casco 5, crucero 60, impulso 140, 1,5 s de invulnerabilidad).
  - Firma: `pub const MAX_HULL / CRUISE_SPEED / BOOST_SPEED / MAX_YAW_RATE / MAX_PITCH_RATE / PITCH_LIMIT / MAX_ROLL / TURN_SMOOTHING / ROLL_SMOOTHING / VELOCITY_SMOOTHING / INVULNERABILITY_SECS / SHIP_RADIUS`

#### Funciones y métodos

- [`Ship::speed`](ship.rs) — La velocidad actual de la nave.
  - Firma: `pub fn speed(&self) -> f32 {`
- [`Ship::take_hit`](ship.rs) — Quita un punto de casco salvo que sea invulnerable; devuelve si hubo daño.
  - Firma: `pub fn take_hit(&mut self) -> bool {`
- [`Ship::respawn`](ship.rs) — De vuelta en `pose` con el casco lleno y invulnerable un momento.
  - Firma: `pub fn respawn(&mut self, pose: Pose) {`

#### Constantes

- [`MAX_HULL`](ship.rs) — Puntos de casco máximos (y de partida).
  - Declaración: `pub const MAX_HULL: u8 = 5;`
- [`CRUISE_SPEED`](ship.rs) — Velocidad hacia adelante sin impulso, en unidades del mundo por segundo.
  - Declaración: `pub const CRUISE_SPEED: f32 = 60.0;`
- [`BOOST_SPEED`](ship.rs) — Velocidad hacia adelante con impulso.
  - Declaración: `pub const BOOST_SPEED: f32 = 140.0;`
- [`MAX_YAW_RATE`](ship.rs) — Velocidad de guiñada a máxima entrada, rad/s.
  - Declaración: `pub const MAX_YAW_RATE: f32 = 1.4;`
- [`MAX_PITCH_RATE`](ship.rs) — Velocidad de cabeceo a máxima entrada, rad/s.
  - Declaración: `pub const MAX_PITCH_RATE: f32 = 1.0;`
- [`PITCH_LIMIT`](ship.rs) — Límite de cabeceo (60 grados) en radianes.
  - Declaración: `pub const PITCH_LIMIT: f32 = std::f32::consts::FRAC_PI_3;`
- [`MAX_ROLL`](ship.rs) — Alabeo visual a máxima velocidad de giro, radianes.
  - Declaración: `pub const MAX_ROLL: f32 = 0.7;`
- [`TURN_SMOOTHING`](ship.rs) — Qué rápido siguen las velocidades de giro a la entrada (1/s).
  - Declaración: `pub const TURN_SMOOTHING: f32 = 6.0;`
- [`ROLL_SMOOTHING`](ship.rs) — Qué rápido sigue el alabeo a la velocidad de giro (1/s).
  - Declaración: `pub const ROLL_SMOOTHING: f32 = 5.0;`
- [`VELOCITY_SMOOTHING`](ship.rs) — Qué rápido se relaja la velocidad hacia la velocidad objetivo (1/s); es el amortiguamiento.
  - Declaración: `pub const VELOCITY_SMOOTHING: f32 = 2.5;`
- [`INVULNERABILITY_SECS`](ship.rs) — Segundos de invulnerabilidad tras un golpe o una reaparición.
  - Declaración: `pub const INVULNERABILITY_SECS: f32 = 1.5;`
- [`SHIP_RADIUS`](ship.rs) — Radio de la esfera de colisión de la nave.
  - Declaración: `pub const SHIP_RADIUS: f32 = 3.0;`

### `meteors.rs`

- [`MeteorField::update`](meteors.rs) — Mueve los meteoros y siembra/retira celdas 3D (80 u, radio de 2 celdas) alrededor de la nave; tope de 60, se conservan los más cercanos. Cada celda sale de `(semilla del sistema, celda)`.
  - Firma: `pub fn update(&mut self, ship_pos: Vec3, system: &StarSystem, t: f64, dt: f32) {`

- [`MeteorField`](meteors.rs) — Campo de meteoros; denso en cinturones, escaso fuera.
  - Firma: `pub fn new() -> Self {` / `meteors(&self) -> &[Meteor]` / `meteors_mut` / `clear`

- [`Meteor`](meteors.rs) — `mesh_variant` en `0..MESH_VARIANTS` (4); `shade` en 0,6..1,0.
  - Firma: `pub struct Meteor { id, position, radius, mesh_variant, spin_axis, spin_speed, angle, spin_phase, drift, shade }`

#### Funciones y métodos

- [`MeteorField::new`](meteors.rs) — Un campo de meteoritos vacío.
  - Firma: `pub fn new() -> Self {`
- [`MeteorField::meteors`](meteors.rs) — Los meteoritos vivos.
  - Firma: `pub fn meteors(&self) -> &[Meteor] {`
- [`MeteorField::meteors_mut`](meteors.rs) — Los meteoritos vivos, mutables.
  - Firma: `pub fn meteors_mut(&mut self) -> &mut [Meteor] {`
- [`MeteorField::clear`](meteors.rs) — Quita todo meteorito y toda celda sembrada.
  - Firma: `pub fn clear(&mut self) {`

#### Constantes

- [`CELL_SIZE`](meteors.rs) — Largo del lado de una celda de siembra.
  - Declaración: `pub const CELL_SIZE: f32 = 80.0;`
- [`CELL_RANGE`](meteors.rs) — Celdas que se mantienen vivas alrededor de la nave, como radio en celdas.
  - Declaración: `pub const CELL_RANGE: i32 = 2;`
- [`METEOR_CAP`](meteors.rs) — Máximo de meteoritos vivos.
  - Declaración: `pub const METEOR_CAP: usize = 60;`
- [`MESH_VARIANTS`](meteors.rs) — Número de variantes de malla (`mesh_variant` va de `0..MESH_VARIANTS`).
  - Declaración: `pub const MESH_VARIANTS: u8 = 4;`

### `collision.rs`

- [`collide_sphere`](collision.rs) — Saca la nave de la esfera y refleja su velocidad.
  - Firma: `pub fn collide_sphere(ship: &mut Ship, center: Vec3, radius: f32, restitution: f32, min_bounce: f32) -> Option<Impact> {`

- [`collide_meteors / planets / star`](collision.rs) — Resuelven la nave contra meteoros (rebote), planetas (sólidos, sin daño) y estrella. El daño lo decide quien llama.
  - Firma: `pub fn collide_meteors(ship: &mut Ship, meteors: &[Meteor]) -> Option<Impact> {` / `pub fn collide_planets(ship: &mut Ship, system: &StarSystem, t: f64) -> Option<Impact> {` / `pub fn collide_star(ship: &mut Ship, system: &StarSystem) -> Option<Impact> {`

- [`Impact`](collision.rs) — Normal del obstáculo hacia la nave y velocidad de cierre.
  - Firma: `pub struct Impact { pub normal: Vec3, pub strength: f32 }`

#### Funciones y métodos

- [`collide_meteors`](collision.rs) — La nave contra todos los meteoritos; devuelve el impacto más fuerte, si lo hay.
  - Firma: `pub fn collide_meteors(ship: &mut Ship, meteors: &[Meteor]) -> Option<Impact> {`
- [`collide_planets`](collision.rs) — La nave contra todos los planetas en el tiempo `t`; los planetas son sólidos pero inofensivos.
  - Firma: `pub fn collide_planets(ship: &mut Ship, system: &StarSystem, t: f64) -> Option<Impact> {`
- [`collide_star`](collision.rs) — La nave contra la estrella; el contacto es sólido y quien llama aplica el daño.
  - Firma: `pub fn collide_star(ship: &mut Ship, system: &StarSystem) -> Option<Impact> {`

#### Constantes

- [`METEOR_BOUNCE_SPEED`](collision.rs) — Velocidad mínima de separación tras rebotar en un meteorito.
  - Declaración: `pub const METEOR_BOUNCE_SPEED: f32 = 25.0;`

### `approach.rs`

- [`planet_in_range`](approach.rs) — Planeta más cercano cuyo radio de aproximación contiene a la nave.
  - Firma: `pub fn planet_in_range(system: &StarSystem, ship_pos: Vec3, t: f64) -> Option<PlanetId> {`

- [`gate_in_range`](approach.rs) — Si el portal está en rango.
  - Firma: `pub fn gate_in_range(system: &StarSystem, ship_pos: Vec3) -> bool {`

- [`ApproachTracker::update`](approach.rs) — Emite `Approach` / `Leave` solo en los cambios.
  - Firma: `pub fn update(&mut self, now: Option<PlanetId>, events: &mut Vec<SpaceEvent>) {`

- [`SpaceEvent`](approach.rs) — Eventos de un paso.
  - Firma: `pub enum SpaceEvent { Approach(PlanetId), Leave, Land(PlanetId), Jump(SystemId), Hit, Respawn }`


### `landing.rs`

- [`world_seed_for`](landing.rs) — Semilla del mundo al aterrizar; hoy devuelve `game_seed` para todos los planetas (enchufe de `PLANETAS.md`).
  - Firma: `pub fn world_seed_for(_planet: PlanetId, game_seed: u64) -> u64 {`


### `state.rs`

- [`SpaceState::new`](state.rs) — Empieza en el punto de aparición del sistema natal.
  - Firma: `pub fn new(galaxy_seed: u64) -> Self {`

- [`SpaceState::step`](state.rs) — Vuelo, meteoros, choques (daño y reaparición), aproximación y acción: `Land` sobre el planeta aproximado, `Jump` junto al portal. `dt` se limita a `MAX_STEP_SECS`.
  - Firma: `pub fn step(&mut self, input: ShipInput, action_pressed: bool, dt: f32) -> Vec<SpaceEvent> {`

- [`enter / set_time`](state.rs) — Cambian de sistema (la nave en su aparición, con su casco) y ponen el reloj; sirven al salto y al testbed.
  - Firma: `pub fn enter(&mut self, id: SystemId) {` / `pub fn set_time(&mut self, seconds: f64) {`

- [`approached / near_gate / system_id / place_ship`](state.rs) — Consultas para el HUD y colocación de la nave (testbed; `place_ship` vuelve a sembrar los meteoros a su alrededor).
  - Firma: `pub fn approached(&self) -> Option<PlanetId> {` / `pub fn near_gate(&self) -> bool {` / `pub fn system_id(&self) -> SystemId {` / `pub fn place_ship(&mut self, position: Vec3, yaw: f32, pitch: f32) {`

#### Funciones y métodos

- [`SpaceState::system_id`](state.rs) — El id del sistema en que está la nave.
  - Firma: `pub fn system_id(&self) -> SystemId {`
- [`SpaceState::approached`](state.rs) — El planeta cuyo aterrizaje se ofrece ahora.
  - Firma: `pub fn approached(&self) -> Option<PlanetId> {`
- [`SpaceState::near_gate`](state.rs) — Si la puerta de salto está al alcance.
  - Firma: `pub fn near_gate(&self) -> bool {`
- [`SpaceState::enter`](state.rs) — Mueve la nave a la aparición del sistema `id`, conservando su casco.
  - Firma: `pub fn enter(&mut self, id: SystemId) {`
- [`SpaceState::set_time`](state.rs) — Fija el reloj (pruebas, escenas del testbed): los planetas van a donde estén en `seconds`.
  - Firma: `pub fn set_time(&mut self, seconds: f64) {`
- [`SpaceState::place_ship`](state.rs) — Coloca la nave (pruebas, escenas del testbed); no cambia el sistema.
  - Firma: `pub fn place_ship(&mut self, position: Vec3, yaw: f32, pitch: f32) {`

#### Constantes

- [`MAX_STEP_SECS`](state.rs) — El paso más largo que se simula de una vez; los fotogramas mayores se recortan para que nada atraviese un planeta.
  - Declaración: `pub const MAX_STEP_SECS: f32 = 0.05;`
