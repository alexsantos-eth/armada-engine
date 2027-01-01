# Space

This domain is the space exploration minigame as pure domain (without Macroquad): a galaxy generated from the seed, solar systems with a star, planets, belts and a jump gate, the ship and its flight, meteors, collisions and the approach for landing. Full design in `docs/ESPACIO.md`.

Everything is deterministic: the same seed gives the same galaxy, the same systems and the same meteors. Generation uses its own SplitMix64 (`math::Rng`, `hash3`) and the trigonometry of `det_math`; there is no `rand`. The world is right-handed with +y up; world units and seconds.

`SpaceState` is the client's entry point: it owns the galaxy, the current system, the ship, the meteors and the clock. Its `step` returns `SpaceEvent`; the client decides what to do with `Land` (open the world with `world_seed_for`) and draws the rest.

Design detail: orbits are laid out in radial bands outwards from the star (planet: orbit ± approach radius + margin; belt: ring with padding), so nothing overlaps. The gate and the spawn point are outside the last band, apart from each other. Meteors are sown by 3D cells of 80 units within a radius of 2 cells, 60 at most; belts are dense and the rest sparse. Planets are solid and cannot be flown through; the star is solid and hurts. After a hit there are 1.5 s of invulnerability. With hull 0 the ship reappears at the spawn point with a full hull. The jump keeps the hull.

## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `math.rs`

- [`Vec3::new`](math.rs) — 3D vector of `f32` in world units; includes `dot`, `cross`, `length`, `length_sq`, `distance`, `normalized`, `to_array` and the operators `+ - * -neg`.
  - Signature: `pub const fn new(x: f32, y: f32, z: f32) -> Self {`

- [`sin / cos`](math.rs) — Deterministic sine and cosine (through `det_math`).
  - Signature: `pub fn sin(x: f32) -> f32 {` and `pub fn cos(x: f32) -> f32 {`

- [`wrap_angle`](math.rs) — Wraps an angle into `(-π, π]`.
  - Signature: `pub fn wrap_angle(a: f32) -> f32 {`

- [`forward_from`](math.rs) — Unit forward vector for a yaw and pitch (radians).
  - Signature: `pub fn forward_from(yaw: f32, pitch: f32) -> Vec3 {`

- [`yaw_toward`](math.rs) — Yaw that makes a horizontal heading point along `(dx, dz)`.
  - Signature: `pub fn yaw_toward(dx: f32, dz: f32) -> f32 {`

- [`Pose`](math.rs) — Position and orientation; `forward()` and `axes() -> (right, up, forward)` with banking, to build the model's matrix. Positive roll = right wing down.
  - Signature: `pub struct Pose { pub position: Vec3, pub yaw: f32, pub pitch: f32, pub roll: f32 }`

- [`hash3`](math.rs) — SplitMix64 finalizer over a seed and three integer coordinates.
  - Signature: `pub fn hash3(seed: u64, a: i64, b: i64, c: i64) -> u64 {`

- [`Rng`](math.rs) — Small seeded generator (SplitMix64). Same seed, same sequence.
  - Signature: `pub struct Rng { .. }` with `new(seed)`, `next_u64`, `unit`, `range(lo, hi)`, `below(n)`, `direction()`

#### Functions and methods

- [`Vec3::dot`](math.rs) — Dot product.
  - Signature: `pub fn dot(self, o: Vec3) -> f32 {`
- [`Vec3::cross`](math.rs) — Cross product.
  - Signature: `pub fn cross(self, o: Vec3) -> Vec3 {`
- [`Vec3::length_sq`](math.rs) — Squared length.
  - Signature: `pub fn length_sq(self) -> f32 {`
- [`Vec3::length`](math.rs) — Length.
  - Signature: `pub fn length(self) -> f32 {`
- [`Vec3::distance`](math.rs) — Distance to another vector.
  - Signature: `pub fn distance(self, o: Vec3) -> f32 {`
- [`Vec3::normalized`](math.rs) — Unit vector, or zero when the length is negligible.
  - Signature: `pub fn normalized(self) -> Vec3 {`
- [`Vec3::to_array`](math.rs) — The vector as an array `[x, y, z]`.
  - Signature: `pub fn to_array(self) -> [f32; 3] {`
- [`sin`](math.rs) — Deterministic sine of `x` radians.
  - Signature: `pub fn sin(x: f32) -> f32 {`
- [`cos`](math.rs) — Deterministic cosine of `x` radians.
  - Signature: `pub fn cos(x: f32) -> f32 {`
- [`Pose::forward`](math.rs) — The pose's forward vector.
  - Signature: `pub fn forward(&self) -> Vec3 {`
- [`Pose::axes`](math.rs) — Orthonormal `(right, up, forward)` including roll, for building a model matrix.
  - Signature: `pub fn axes(&self) -> (Vec3, Vec3, Vec3) {`
- [`Rng::next_u64`](math.rs) — The generator's next 64-bit number.
  - Signature: `pub fn next_u64(&mut self) -> u64 {`
- [`Rng::unit`](math.rs) — Uniform in `[0, 1)`.
  - Signature: `pub fn unit(&mut self) -> f32 {`
- [`Rng::range`](math.rs) — Uniform in `[lo, hi)`.
  - Signature: `pub fn range(&mut self, lo: f32, hi: f32) -> f32 {`
- [`Rng::below`](math.rs) — Uniform integer in `[0, n)`; `n` of zero gives 0.
  - Signature: `pub fn below(&mut self, n: u32) -> u32 {`
- [`Rng::direction`](math.rs) — Uniform unit vector.
  - Signature: `pub fn direction(&mut self) -> Vec3 {`

#### Constants

- [`Vec3::ZERO`](math.rs) — The zero vector.
  - Declaration: `pub const ZERO: Vec3 = Vec3::new(0.0, 0.0, 0.0);`
- [`Vec3::Y`](math.rs) — The unit vector of the Y axis.
  - Declaration: `pub const Y: Vec3 = Vec3::new(0.0, 1.0, 0.0);`

### `galaxy.rs`

- [`Galaxy`](galaxy.rs) — The galaxy of the seed; `home()`, `next(id)` (gate to the next system) and `seed()`.
  - Signature: `pub fn from_seed(seed: u64) -> Self {`

- [`Galaxy::system`](galaxy.rs) — Generates system `id`; pure in `(seed, id)`.
  - Signature: `pub fn system(&self, id: SystemId) -> StarSystem {`

- [`SystemId`](galaxy.rs) — Index of a star system in the galaxy.
  - Signature: `pub struct SystemId(pub u32);`

#### Functions and methods

- [`Galaxy::from_seed`](galaxy.rs) — The galaxy that grows from a seed.
  - Signature: `pub fn from_seed(seed: u64) -> Self {`
- [`Galaxy::seed`](galaxy.rs) — The galaxy's seed.
  - Signature: `pub fn seed(&self) -> u64 {`
- [`Galaxy::home`](galaxy.rs) — The system the ship starts in.
  - Signature: `pub fn home(&self) -> SystemId {`
- [`Galaxy::next`](galaxy.rs) — The system the gate of `id` leads to.
  - Signature: `pub fn next(&self, id: SystemId) -> SystemId {`

### `system.rs`

- [`StarSystem::generate`](system.rs) — Star, 3–6 planets, 1–2 belts, gate and spawn pose. Orbits are laid out in radial bands outwards, so planets, belts and star never overlap.
  - Signature: `pub fn generate(id: SystemId, seed: u64) -> Self {`

- [`StarSystem::belt_density_at`](system.rs) — Belt density at `p` (0 outside belts), with belts grown by `pad`.
  - Signature: `pub fn belt_density_at(&self, p: Vec3, pad: f32) -> f32 {`

- [`StarSystem::planet / extent`](system.rs) — Finds a planet by id; radius of the system's edge (the gate).
  - Signature: `pub fn planet(&self, id: PlanetId) -> Option<&Planet> {` and `pub fn extent(&self) -> f32 {`

- [`planet_position`](system.rs) — World position of `planet` at `t_seconds`.
  - Signature: `pub fn planet_position(planet: &Planet, t_seconds: f64) -> Vec3 {`

- [`Belt::contains`](system.rs) — Whether `p` lies within the belt grown by `pad` on every side.
  - Signature: `pub fn contains(&self, p: Vec3, pad: f32) -> bool {`

- [`Tipos`](system.rs) — `Star { radius, color }`, `Planet { id, orbit_radius, orbit_speed, phase, height, radius, spin, tint, approach_radius }`, `Belt { inner_radius, outer_radius, thickness, density }`, `Gate { position, radius, trigger_radius }`, `StarSystem { id, seed, star, planets, belts, gate, spawn }`, `PlanetId { system, index }`.
  - Signature: `pub struct Star / Planet / Belt / Gate / StarSystem / PlanetId`

#### Functions and methods

- [`StarSystem::extent`](system.rs) — Outer edge of everything generated (belts and planet bands).
  - Signature: `pub fn extent(&self) -> f32 {`
- [`StarSystem::planet`](system.rs) — The planet at the given index.
  - Signature: `pub fn planet(&self, id: PlanetId) -> Option<&Planet> {`

#### Constants

- [`GATE_TRIGGER_RADIUS`](system.rs) — Radius of the jump gate trigger sphere.
  - Declaration: `pub const GATE_TRIGGER_RADIUS: f32 = 40.0;`

### `ship.rs`

- [`Ship::new`](ship.rs) — New ship at `pose`, cruising, with a full hull.
  - Signature: `pub fn new(pose: Pose) -> Self {`

- [`Ship::step`](ship.rs) — Smoothed turning, visual banking, cruise/boost and damping; pitch is limited to ±60°.
  - Signature: `pub fn step(&mut self, input: ShipInput, dt: f32) {`

- [`Ship::take_hit / respawn`](ship.rs) — Takes one hull point away unless invulnerable (returns whether there was damage); reappears with a full hull.
  - Signature: `pub fn take_hit(&mut self) -> bool {` and `pub fn respawn(&mut self, pose: Pose) {`

- [`ShipInput`](ship.rs) — Steering input. `yaw` positive turns right, `pitch` positive pitches the nose up; both in -1..1.
  - Signature: `pub struct ShipInput { pub yaw: f32, pub pitch: f32, pub boost: bool }`

- [`Constants`](ship.rs) — Flight parameters documented in the code (hull 5, cruise 60, boost 140, 1.5 s of invulnerability).
  - Signature: `pub const MAX_HULL / CRUISE_SPEED / BOOST_SPEED / MAX_YAW_RATE / MAX_PITCH_RATE / PITCH_LIMIT / MAX_ROLL / TURN_SMOOTHING / ROLL_SMOOTHING / VELOCITY_SMOOTHING / INVULNERABILITY_SECS / SHIP_RADIUS`

#### Functions and methods

- [`Ship::speed`](ship.rs) — The ship's current speed.
  - Signature: `pub fn speed(&self) -> f32 {`
- [`Ship::take_hit`](ship.rs) — Takes one hull point unless invulnerable; returns whether damage was applied.
  - Signature: `pub fn take_hit(&mut self) -> bool {`
- [`Ship::respawn`](ship.rs) — Back at `pose` with a full hull, briefly invulnerable.
  - Signature: `pub fn respawn(&mut self, pose: Pose) {`

#### Constants

- [`MAX_HULL`](ship.rs) — Maximum (and starting) hull points.
  - Declaration: `pub const MAX_HULL: u8 = 5;`
- [`CRUISE_SPEED`](ship.rs) — Forward speed without boost, world units per second.
  - Declaration: `pub const CRUISE_SPEED: f32 = 60.0;`
- [`BOOST_SPEED`](ship.rs) — Forward speed with boost.
  - Declaration: `pub const BOOST_SPEED: f32 = 140.0;`
- [`MAX_YAW_RATE`](ship.rs) — Yaw rate at full input, rad/s.
  - Declaration: `pub const MAX_YAW_RATE: f32 = 1.4;`
- [`MAX_PITCH_RATE`](ship.rs) — Pitch rate at full input, rad/s.
  - Declaration: `pub const MAX_PITCH_RATE: f32 = 1.0;`
- [`PITCH_LIMIT`](ship.rs) — Pitch limit (60 degrees) in radians.
  - Declaration: `pub const PITCH_LIMIT: f32 = std::f32::consts::FRAC_PI_3;`
- [`MAX_ROLL`](ship.rs) — Visual roll at full turn rate, radians.
  - Declaration: `pub const MAX_ROLL: f32 = 0.7;`
- [`TURN_SMOOTHING`](ship.rs) — How fast turn rates follow the input (1/s).
  - Declaration: `pub const TURN_SMOOTHING: f32 = 6.0;`
- [`ROLL_SMOOTHING`](ship.rs) — How fast roll follows the turn rate (1/s).
  - Declaration: `pub const ROLL_SMOOTHING: f32 = 5.0;`
- [`VELOCITY_SMOOTHING`](ship.rs) — How fast velocity relaxes toward the target velocity (1/s); this is the damping.
  - Declaration: `pub const VELOCITY_SMOOTHING: f32 = 2.5;`
- [`INVULNERABILITY_SECS`](ship.rs) — Seconds of invulnerability after a hit or a respawn.
  - Declaration: `pub const INVULNERABILITY_SECS: f32 = 1.5;`
- [`SHIP_RADIUS`](ship.rs) — Collision sphere radius of the ship.
  - Declaration: `pub const SHIP_RADIUS: f32 = 3.0;`

### `meteors.rs`

- [`MeteorField::update`](meteors.rs) — Moves the meteors and sows/removes 3D cells (80 u, radius of 2 cells) around the ship; 60 at most, keeping the nearest. Each cell comes from `(system seed, cell)`.
  - Signature: `pub fn update(&mut self, ship_pos: Vec3, system: &StarSystem, t: f64, dt: f32) {`

- [`MeteorField`](meteors.rs) — Field of meteors; dense in belts, sparse outside.
  - Signature: `pub fn new() -> Self {` / `meteors(&self) -> &[Meteor]` / `meteors_mut` / `clear`

- [`Meteor`](meteors.rs) — `mesh_variant` in `0..MESH_VARIANTS` (4); `shade` in 0.6..1.0.
  - Signature: `pub struct Meteor { id, position, radius, mesh_variant, spin_axis, spin_speed, angle, spin_phase, drift, shade }`

#### Functions and methods

- [`MeteorField::new`](meteors.rs) — An empty meteor field.
  - Signature: `pub fn new() -> Self {`
- [`MeteorField::meteors`](meteors.rs) — The live meteors.
  - Signature: `pub fn meteors(&self) -> &[Meteor] {`
- [`MeteorField::meteors_mut`](meteors.rs) — The live meteors, mutable.
  - Signature: `pub fn meteors_mut(&mut self) -> &mut [Meteor] {`
- [`MeteorField::clear`](meteors.rs) — Drops every meteor and seeded cell.
  - Signature: `pub fn clear(&mut self) {`

#### Constants

- [`CELL_SIZE`](meteors.rs) — Edge length of a seeding cell.
  - Declaration: `pub const CELL_SIZE: f32 = 80.0;`
- [`CELL_RANGE`](meteors.rs) — Cells kept alive around the ship, as a radius in cells.
  - Declaration: `pub const CELL_RANGE: i32 = 2;`
- [`METEOR_CAP`](meteors.rs) — Maximum live meteors.
  - Declaration: `pub const METEOR_CAP: usize = 60;`
- [`MESH_VARIANTS`](meteors.rs) — Number of mesh variants (`mesh_variant` is `0..MESH_VARIANTS`).
  - Declaration: `pub const MESH_VARIANTS: u8 = 4;`

### `collision.rs`

- [`collide_sphere`](collision.rs) — Resolves the ship against one sphere; `min_bounce` is the least separation speed afterwards.
  - Signature: `pub fn collide_sphere(ship: &mut Ship, center: Vec3, radius: f32, restitution: f32, min_bounce: f32) -> Option<Impact> {`

- [`collide_meteors / planets / star`](collision.rs) — Resolve the ship against meteors (bounce), planets (solid, no damage) and the star. The caller decides the damage.
  - Signature: `pub fn collide_meteors(ship: &mut Ship, meteors: &[Meteor]) -> Option<Impact> {` / `pub fn collide_planets(ship: &mut Ship, system: &StarSystem, t: f64) -> Option<Impact> {` / `pub fn collide_star(ship: &mut Ship, system: &StarSystem) -> Option<Impact> {`

- [`Impact`](collision.rs) — A contact: unit `normal` pointing from the obstacle to the ship, and the closing speed.
  - Signature: `pub struct Impact { pub normal: Vec3, pub strength: f32 }`

#### Functions and methods

- [`collide_meteors`](collision.rs) — Ship against all meteors; returns the strongest impact, if any.
  - Signature: `pub fn collide_meteors(ship: &mut Ship, meteors: &[Meteor]) -> Option<Impact> {`
- [`collide_planets`](collision.rs) — Ship against all planets at time `t`; planets are solid but harmless.
  - Signature: `pub fn collide_planets(ship: &mut Ship, system: &StarSystem, t: f64) -> Option<Impact> {`
- [`collide_star`](collision.rs) — Ship against the star; contact is solid and the caller applies damage.
  - Signature: `pub fn collide_star(ship: &mut Ship, system: &StarSystem) -> Option<Impact> {`

#### Constants

- [`METEOR_BOUNCE_SPEED`](collision.rs) — Minimum separation speed after bouncing off a meteor.
  - Declaration: `pub const METEOR_BOUNCE_SPEED: f32 = 25.0;`

### `approach.rs`

- [`planet_in_range`](approach.rs) — The nearest planet whose approach radius contains `ship_pos` at time `t`.
  - Signature: `pub fn planet_in_range(system: &StarSystem, ship_pos: Vec3, t: f64) -> Option<PlanetId> {`

- [`gate_in_range`](approach.rs) — Whether the gate trigger sphere contains `ship_pos`.
  - Signature: `pub fn gate_in_range(system: &StarSystem, ship_pos: Vec3) -> bool {`

- [`ApproachTracker::update`](approach.rs) — Updates from the new nearest planet and pushes the transition events.
  - Signature: `pub fn update(&mut self, now: Option<PlanetId>, events: &mut Vec<SpaceEvent>) {`

- [`SpaceEvent`](approach.rs) — What happened during a step; the client reacts with sound, HUD and scene changes.
  - Signature: `pub enum SpaceEvent { Approach(PlanetId), Leave, Land(PlanetId), Jump(SystemId), Hit, Respawn }`


### `landing.rs`

- [`world_seed_for`](landing.rs) — World seed for `planet`. Every planet returns `game_seed` today; hook for PLANETAS.md.
  - Signature: `pub fn world_seed_for(_planet: PlanetId, game_seed: u64) -> u64 {`


### `state.rs`

- [`SpaceState::new`](state.rs) — Starts at the spawn of the home system.
  - Signature: `pub fn new(galaxy_seed: u64) -> Self {`

- [`SpaceState::step`](state.rs) — Flight, meteors, collisions (damage and reappearing), approach and action: `Land` over the approached planet, `Jump` next to the gate. `dt` is limited to `MAX_STEP_SECS`.
  - Signature: `pub fn step(&mut self, input: ShipInput, action_pressed: bool, dt: f32) -> Vec<SpaceEvent> {`

- [`enter / set_time`](state.rs) — Change system (the ship at its spawn point, with its hull) and set the clock; they serve the jump and the testbed.
  - Signature: `pub fn enter(&mut self, id: SystemId) {` / `pub fn set_time(&mut self, seconds: f64) {`

- [`approached / near_gate / system_id / place_ship`](state.rs) — Queries for the HUD and placing the ship (testbed; `place_ship` sows the meteors around it again).
  - Signature: `pub fn approached(&self) -> Option<PlanetId> {` / `pub fn near_gate(&self) -> bool {` / `pub fn system_id(&self) -> SystemId {` / `pub fn place_ship(&mut self, position: Vec3, yaw: f32, pitch: f32) {`

#### Functions and methods

- [`SpaceState::system_id`](state.rs) — The id of the system the ship is in.
  - Signature: `pub fn system_id(&self) -> SystemId {`
- [`SpaceState::approached`](state.rs) — The planet whose landing is currently offered.
  - Signature: `pub fn approached(&self) -> Option<PlanetId> {`
- [`SpaceState::near_gate`](state.rs) — Whether the jump gate is in range.
  - Signature: `pub fn near_gate(&self) -> bool {`
- [`SpaceState::enter`](state.rs) — Moves the ship to the spawn of system `id`, keeping its hull.
  - Signature: `pub fn enter(&mut self, id: SystemId) {`
- [`SpaceState::set_time`](state.rs) — Sets the clock (tests, testbed scenes): the planets move to where they are at `seconds`.
  - Signature: `pub fn set_time(&mut self, seconds: f64) {`
- [`SpaceState::place_ship`](state.rs) — Places the ship (tests, testbed scenes); keeps the system unchanged.
  - Signature: `pub fn place_ship(&mut self, position: Vec3, yaw: f32, pitch: f32) {`

#### Constants

- [`MAX_STEP_SECS`](state.rs) — Longest step simulated at once; bigger frames are clamped so nothing tunnels through a planet.
  - Declaration: `pub const MAX_STEP_SECS: f32 = 0.05;`
