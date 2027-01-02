# Space

This client domain draws and handles the space exploration minigame: the ship in third person through the solar systems `iso::space` generates (see `docs/ESPACIO.md`). Every game rule —flight, meteors, collisions, approach, landing— lives in the pure domain; here it is only loaded, drawn and its input read.

The `Route::Space` route (`--space` in native, `/space` on the web) runs `loops::run_space` before the game: the session flies until `SpaceEvent::Land` arrives, and `SpaceExit::Land { world_seed }` (with `world_seed_for(planet, game seed)`) makes `app::run` create the normal `Game` with that seed and the `Plain` route. While the flight lasts the capacity of Macroquad's draw calls is raised (meshes reach 6,000 vertices and 36,000 indices), and it is restored on landing.

The meshes are those of `content/space/*.mesh` (never edited by hand; `artifacts/vox/space/space_mesh.py` generates them). `mesh_asset` splits them into pieces of ≤ 3,000 vertices and ≤ 9,000 indices to fit in one draw call. The model looks at +x (nose), +y up, +z the right wing; the domain looks at +z with yaw 0, so `view::pose_matrix` builds the matrix with the columns (forward, up, right) of `Pose::axes()`. The scale of each body comes from the loaded mesh (`radius`, `body_radius`) (the domain keeps no mesh scale).

Everything is drawn with its origin at the ship (subtracting its position on the CPU) so that no large coordinate reaches an `f32` matrix. The model matrix is Macroquad's `Model` uniform (`push_model_matrix` per instance); the light goes in uniforms of its own (`SunDir` towards the star from each object, `SunColor`, `AmbientTop`/`AmbientBottom`, `Rim`, `Tint`, `Emissive`). The shading is wrapped lambert, hemispheric ambient and a soft rim, without extra contrast. The default framebuffer already brings depth; `clear_background` clears it every frame. The material does nothing with the world's grade.

The additive glow (the star's halo, nebula, stars of the sky, sparks of the thruster) uses a second shader (`glow`) with depth testing but without writing, so a planet covers what is behind it. The camera never shakes: the hit of a meteor only makes the ship tremble and bank (`view::Wobble`).

The HUD is made with the clay kit and lives in [`src/ui/`](../ui/mod.md) (`space.rs`, `space_draw.rs`): `SpaceSession::hud_state` gives the hull, the `Land`/`Jump` prompt and the system's name; the session turns it into a `UiSpace` and draws it with the kit's pieces (`toast` labels with the `hull_pip`/`hull_pip_empty` hull dots and the name "System N", and the round `action` button with the verb "Land" or "Jump"; without the kit loaded there is no HUD). The action is also that button, with the mouse or the finger (`SpaceInput::poll` receives its `SpaceLayout`): a touch on it never places the stick, and E and Space stay. On touch the button is larger and does not carry the key; the stick is drawn with the `stick_*` pieces (`draw_clay_stick`).

The ship is drawn at `SHIP_SCALE` 0.184 (a quarter of the screen's width from the camera; its collision sphere goes up to 3 units so that meteors do not go through the wings), and the camera aims a little below the line of flight (`LOOK_DROP`) so that the ship stays in the lower third with its flame in view. The flame (`thrusters.rs`) comes out of the two nozzles measured on the mesh (`NOZZLES`, −21 in x, ±5.15 in z): hundreds of soft glows per second that are born halfway through the frame and inherit the ship's velocity, so they overlap in a continuous column that shrinks and cools with age (longer with the boost). After the flame comes smoke (`Thrusters::smoke_quads`): grey puffs that are born at the nozzles, rise with the ship's `up`, keep 60% of its velocity (so they stay near the tail instead of being lost at once), grow and fade; they are painted with `glow::SmokeMaterial` (normal alpha blending, not additive) between the halo and the sparks, from the oldest to the newest. The background of /space is the same as the loading one: the nebula (`nebula.rs`) at full screen, shifted by the heading and the pitch of the camera (`heading`, `unwrap_turn` so that a whole turn does not jump, `pan_for`: one screen height per field of view). Planets carry no clouds; they carry the violet rim of the loading screen (the same light, `backdrop::lighting`, without the planet's tint) and their violet halo (`planet_halo`).

Scripted runs with `space` (see [`src/testbed/`](../testbed/mod.md)) drive the session with `stage`, `set_touch` and `update_with`, and read its `report`.

The loading screen reuses the planet: `backdrop.rs` (`PlanetBackdrop`), on a canvas as large as the engine's targets (`iso_engine::presentation::render_target_size`), draws the nebula (`nebula.rs`), a violet halo behind and the planet (`planet_home`, without clouds) tilted and turning, with light of its own (`lighting`: white, a faint violet fill and a strong violet rim all around the outline), into a `RenderTarget` with depth the size of the screen, and paints it with an alpha (1 while loading, that of the fade afterwards). It sets the capacity of Macroquad's draw calls to `BASE_VERTICES`/`BASE_INDICES` (what the pieces of the mesh need), which is also what `loops::space_loop` restores on landing.

Keys are read by actions of [`controls`](../controls/mod.md) (`controls::pressed`, `controls::down`), never by `KeyCode`; the ones this document names are the default ones.

## Public API

This catalog documents the functions, methods and constants this domain exports. It includes the signature and a link to the implementation; private helpers stay next to the code because they are not part of the stable contract.

### `mod.rs`

#### Re-exports

- [`SpaceSession`](session.rs) — A flight through the galaxy of the game's seed.
  - Signature: `pub(crate) use session::{SpaceExit, SpaceSession};`
- [`SpaceExit`](session.rs) — Why a session ends.
  - Signature: `pub(crate) use session::{SpaceExit, SpaceSession};`

### `session.rs`

- [`SpaceSession::load`](session.rs) — Loads the meshes and starts the flight at the home system's spawn; the galaxy.
  - Signature: `pub(crate) async fn load(game_seed: u64) -> Result<Self, String> {`
- [`SpaceSession::update`](session.rs) — Advances the flight by one frame of `frame_ms` milliseconds.
  - Signature: `pub(crate) fn update(&mut self, frame_ms: f64) -> Option<SpaceExit> {`
- [`SpaceSession::draw`](session.rs) — Paints the frame.
  - Signature: `pub(crate) fn draw(&self) {`
- [`SpaceSession::update_with`](session.rs) — Advances the flight by one frame of `frame_ms` milliseconds with the given steering and action, instead.
  - Signature: `pub(crate) fn update_with(&mut self, frame_ms: f64, ship: ShipInput, action: bool) -> Option<SpaceExit> {`
- [`SpaceSession::stage / set_touch / report`](session.rs) — Placing the ship and putting the camera behind it, turning touch on, and giving the run's `ReportSpace`.
  - Signature: `pub(crate) fn stage(&mut self, stage: impl FnOnce(&mut SpaceState)) {` / `pub(crate) fn set_touch(&mut self, touch: bool) {` / `pub(crate) fn report(&self) -> ReportSpace {`
- [`Prompt::verb`](session.rs) — The verb of the action button: "Land" or "Jump".
  - Signature: `pub(crate) const fn verb(self) -> &'static str {`
- [`SpaceSession::hud_state`](session.rs) — What the HUD shows: `SpaceHud { hull, max_hull, prompt: Option<Prompt::{Land, Jump}>, system_name }`.
  - Signature: `pub(crate) fn hud_state(&self) -> SpaceHud {`
- [`exit_for`](session.rs) — The exit a step's `events` ask for: landing on a planet opens that planet's world.
  - Signature: `pub(crate) fn exit_for(events: &[SpaceEvent], game_seed: u64) -> Option<SpaceExit> {`
- [`system_name`](session.rs) — The name a system goes by until the galaxy names them: its number, from 1.
  - Signature: `pub(crate) fn system_name(id: SystemId) -> String {`

### `mesh_asset.rs`

- [`parse`](mesh_asset.rs) — Parses the bytes of a `.mesh`, checking the header, the sizes and that every index points at a vertex.
  - Signature: `pub(crate) fn parse(bytes: &[u8]) -> Result<MeshData, String> {`
- [`chunks`](mesh_asset.rs) — Splits `data` into meshes of at most [`CHUNK_VERTICES`] vertices and [`CHUNK_INDICES`] indices.
  - Signature: `pub(crate) fn chunks(data: &MeshData) -> Vec<Mesh> {`
- [`load`](mesh_asset.rs) — Downloads and builds `content/space/<name>.mesh` (native asset path or `./content/…` in WASM).
  - Signature: `pub(crate) async fn load(name: &str) -> Result<SpaceMesh, String> {`

### `material.rs`

- [`SpaceMaterial`](material.rs) — The 3D shader (GLSL ES 100) with depth, back faces discarded and the star's light.
  - Signature: `pub(crate) struct SpaceMaterial { .. }`
- [`Lighting::for_star`](material.rs) — The light of a star of `color`: its warmth tints the sun, the ambient stays cool above and warm-dark below.
  - Signature: `pub(crate) fn for_star(color: [u8; 3]) -> Self {`
- [`sun_direction`](material.rs) — The unit direction from `at` towards the star at the origin of the system, both relative.
  - Signature: `pub(crate) fn sun_direction(at: Vec3, origin: Vec3) -> Vec3 {`

### `glow.rs`

- [`billboard`](glow.rs) — One glow quad around `center`, facing along `right` and `up` (unit vectors) with half-size `half`.
  - Signature: `pub(crate) fn billboard(center: Vec3, right: Vec3, up: Vec3, half: f32, color: [u8; 4], twinkle: Twinkle) -> [Vertex; 4] {`
- [`GlowMaterial`](glow.rs) — The additive glow shader.
  - Signature: `pub(crate) struct GlowMaterial { .. }`

### `camera.rs`

- [`ChaseCamera`](camera.rs) — Chase camera: critically damped springs for heading, distance and FOV (it opens with the boost); everything relative to the ship.
  - Signature: `pub(crate) struct ChaseCamera { .. }`
- [`spring`](camera.rs) — One step of a critically damped spring: `(value, velocity)` moved towards `target`.
  - Signature: `pub(crate) fn spring(value: f32, velocity: f32, target: f32, omega: f32, dt: f32) -> (f32, f32) {`

### `nebula.rs`

- [`Nebula`](nebula.rs) — Background of the loading screen and of /space, painted by a single full-screen shader, without an image: violet clouds with a warped domain (fbm) that frame the edges and leave the centre free, magenta filaments at their rims and three layers of stars in screen pixels (points, medium ones and four-pointed lavender glints) that twinkle. It moves slowly with `Time` (a clock that goes back to 0 every hour so as not to lose precision on phones); the scale follows the short side, so it frames in portrait too.

### `thrusters.rs`

- [`Thrusters`](thrusters.rs) — The column of clay orange glows of the thruster: they are born at the nozzles with the ship's velocity and shrink as they age; longer and hotter with the boost.
  - Signature: `pub(crate) struct Thrusters { .. }`

### `view.rs`

- [`SpaceView`](view.rs) — Everything the scene needs to draw, and the state that only the picture has.
  - Signature: `pub(crate) struct SpaceView { .. }`
- [`pose_matrix`](view.rs) — The matrix of a mesh whose +x is the nose, +y up and +z the right wing, for a body posed as `pose`.
  - Signature: `pub(crate) fn pose_matrix(pose: &Pose, at: Vec3, scale: f32) -> Mat4 {`
- [`Wobble`](view.rs) — The ship's shake after a hit: a roll and a jolt that die away.
  - Signature: `pub(crate) struct Wobble { .. }`

### `input.rs`

- [`SpaceInput::poll`](input.rs) — Keyboard (WASD/arrows, Shift boost, E/Space action), the engine's floating stick (`TouchControls`, there from the start when `is_touch_first`, x yaw, y pitch, edge = boost) and the HUD's action button (click or touch on its `SpaceLayout`, which is also kept out of the stick) as `Controls`.
  - Signature: `pub(crate) fn poll(&mut self) -> Controls {`
