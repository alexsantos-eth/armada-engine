# Space exploration minigame

Design and implementation plan (2026-12-02). The ship flies in **third person**, in real 3D,
through solar systems of a galaxy generated from the seed; it dodges meteors and approaches
planets to land. For now **every planet leads to the same world** the game already generates.
The plan for different planets (`PLANETAS.md`, PR #115) is left for later, and this minigame leaves
its socket ready (`PlanetId` → world seed).

## 0. State of v1

Implemented (phases 1 to 5):

- **Domain** `iso::space` complete (galaxy, systems, ship, meteors, collisions, approach, landing, jump), with tests.
- **Assets**: ship, 4 meteors, planet, clouds, star and gate as kit shapes (`artifacts/vox/space/space_models.py`) and meshes in `lib/content/space/`. The clouds are a few small pockets so that the planet can be seen.
- **3D render** in Macroquad, chase camera, sky, thruster flame (a continuous column from both nozzles) and the ship at a quarter of the screen's width.
- **Game**: meteors and collisions (hull 5), approach, landing in the world and a gate to jump to the next system; route `/space` and `--space`.
- **Clay HUD** through the kit: hull (`hull_pip`), name "System N", button "Land"/"Jump" (click, touch or E/Space). No sound yet (3.5 is still open).
- **Testbed**: header `space` and steps `fly` and `land` ([TESTBED.md](TESTBED.md)); scenes `pr-space-*.json`.
- Changes over the plan: `Planet::scale` and `PLANET_MESH_RADIUS` were removed (the client scales by the real mesh); `hud.rs` is `src/ui/space.rs` and `space_draw.rs`; the ship's collision sphere went from 2 to 3 units when it was made larger.

What is in section 7 is left for later.

## 1. Underlying decisions

| Decision | Choice | Why |
| --- | --- | --- |
| Engine | Macroquad, `Camera3D` + `Mesh` + our own `Material` | It is already in the project and runs on WebGL; no wgpu. |
| View | Chase camera behind and slightly above the ship, on a spring | Third person was asked for by Alex; the spring gives a sense of speed without motion sickness. |
| Style | **Clay meshes baked in Blender** from the kit's shapes (the same clay meshes as the sprites, `mesh_lib.py`), exported with colour per vertex | The same finish as the rest of the game, but in real 3D. |
| Light | One sun per system (soft lambert + hemispheric ambient + rim) in the shader; no cast shadows | Cheap on phones; the clay already carries its volume in the mesh. |
| Grade | Light saturation + vignette, like the world; **no extra contrast** | A fixed preference of Alex's. |
| Route | `/space` on the web and `--space` in native; `/` does not change yet | It is tried apart; Alex decides later whether the game starts in space. |
| Landing | A transition in the same process: loading veil → normal `Game` | Without reloading the page; it reuses the existing loading screen. |

## 2. Game experience

1. **Start**: the ship appears at the edge of the home system, facing its star.
2. **Flight**: always moving forward at cruising speed; it turns (yaw/pitch) and the ship
   banks when turning (visual roll). Boost to speed up.
3. **Solar system**: 1 star, 3–6 planets on almost coplanar orbits (turning slowly), 1–2
   meteor belts, dust/stars in the background.
4. **Meteors**: clay rocks that spin and drift. Belts are dense; stray ones elsewhere.
   Collision = a push, a shake of the ship (not of the camera: Alex rejected that one in harvesting),
   a spark of clay dust and −1 hull. Hull at 0 = the ship reappears at the start of the system
   (no game over screen in v1).
5. **Planets**: they look round and alive (they rotate, clay clouds). On entering their approach
   radius the **"Land"** prompt comes out (action button of the clay kit). On pressing it, the ship
   dives towards the planet, the loading veil falls and the generated world opens.
6. **Galaxy**: in v1, each system has a **jump gate** (clay ring) that leads to the
   next system of the seed; the HUD shows the current system. A navigable galactic
   map is left for v2.

### Controls

| Input | Desktop | Touch |
| --- | --- | --- |
| Turn | WASD / arrows (or mouse with right click) | The single floating stick (Alex's rule: one hand) |
| Boost | Shift | Run lock: slide off the stick's edge, as when running |
| Land / jump | E or Space over the prompt | The HUD's action button |

## 3. Architecture

### 3.1 Pure domain: `lib/crates/iso/src/space/` (without Macroquad)

Deterministic, with tests in separate `.test.rs` files and a `mod.md` per folder (repo rules).

- `galaxy.rs` — `Galaxy::from_seed(seed)`; `SystemId(u32)`; `system(id) -> StarSystem`
  generated with `det_math` (the same RNG as the world, without `rand`).
- `system.rs` — `StarSystem { star: Star, planets: Vec<Planet>, belts: Vec<Belt>, gate: Gate,
  spawn: Pose }`; `Planet { id: PlanetId, orbit_radius, orbit_speed, phase, radius, palette:
  PlanetLook, approach_radius }`; positions at an instant `t`.
- `ship.rs` — `Ship { pose, velocity, hull, boost }`; `ShipInput { yaw, pitch, boost }`;
  `step(&mut self, input, dt)` with smoothed turning, banking, cruise/boost and damping.
- `meteors.rs` — meteor field: deterministic sowing by 3D cells around the ship
  (they appear/disappear like chunks, with a limit), rotation and drift per meteor.
- `collision.rs` — sphere-sphere for ship/meteor and ship/planet/star (bounce, a planet cannot be
  flown through); output: `Impact { normal, strength }`.
- `approach.rs` — which planet is in range and whether the gate is; `SpaceEvent::{Approach,
  Leave, Land(PlanetId), Jump(SystemId), Hit, Respawn}`.
- `landing.rs` — `world_seed_for(PlanetId) -> u64`: **today it returns the game's seed for
  all of them**; it is the point where `PLANETAS.md` will plug in.
- `math.rs` — minimal `Vec3`/`Quat` of our own (the crate depends on neither Macroquad nor glam).

### 3.2 Client: `lib/src/space/`

- `mod.rs` (barrel) + `mod.md`.
- `mesh_asset.rs` — loads `content/space/<name>.mesh` (our own binary: header, f32 positions,
  i8 normals, u8 colours, u16 indices) into `macroquad::models::Mesh`; it splits it into pieces when
  it goes over 65,535 vertices.
- `material.rs` — 3D `Material` with depth test and write, uniforms `sun_dir`,
  `sun_color`, `ambient_top`, `ambient_bottom`, `rim`, `model`; GLSL ES 100 (WebGL1) — beware of
  reserved words (`packed`).
- `camera.rs` — chase camera on a critical spring, with an FOV that opens a little with the boost.
- `sky.rs` — background: a nebula gradient on a full-screen quad + stars (fixed
  points on a far sphere, in a single `Mesh`), slight twinkle.
- `view.rs` — draws the star (emissive sphere + additive halo), planets (rotation + cloud layer),
  meteors (a few different meshes, transforms per instance), gate and ship (with banking and
  a thruster flame of clay particles).
- `input.rs` — keyboard and the floating stick of `touch` → `ShipInput`.
- `session.rs` — `SpaceSession` owns the state; `update(frame_ms) -> Option<SpaceExit>`.
- The clay HUD of space lives in `src/ui/space.rs` and `space_draw.rs` (see 3.4).

`app::run`: when the route is `Route::Space`, it runs the loop of `space` until `SpaceExit::Land`,
then builds `Game` with the seed of `landing::world_seed_for` and enters the usual loop
(with the loading veil while the world gets ready).

`gui::route`: `Route::Space`, `/space` and `--space`; `scripts/build-web.sh` also emits
`space/index.html`; `web/adapter.js` needs no changes unless the route affects touch.

### 3.3 Assets (the official clay route, skill `armada-voxel-assets`)

Sources in `lib/assets/space/<name>/` (`data.json`, and `parts.json` for ship and gate), packed
outputs in `lib/content/space/<name>.mesh`. Generators in `artifacts/vox/space/`.

- **Ship** (`ship`): that of the crashed ship at the spawn (`vox_prefabs.ship()`: hull of red/cream
  bricks 4 wide, glass dome, striped wings, fin and two engines with fire), loose
  pieces for the future debris, scaled to a length of 42.
- **Meteors** (`meteor_a..d`): rounded rocks of kit shapes, with
  darker/greyer scales and tones.
- **Planet** (`planet_home`): a clay sphere of radius ~24 with its surface painted by noise:
  ocean, sand, grass and groves (green crowns), from the same `PALETTE`. **Only one** for now,
  repeated with a different tint/scale per planet so that the system does not look cloned.
- **Planet clouds** (`planet_clouds`): loose white pockets, rotating apart.
- **Star** (`star`): emissive clay sphere (warm colour per vertex); the glow comes from the
  shader.
- **Gate** (`gate`): a stone ring with runes (it reuses the kit's runestone pieces).

`artifacts/vox/space/space_mesh.py`: shapes → clay meshes (`mesh_lib.py`) in Blender → decimate to
a budget (ship 16k tris, planet 12k, meteor 1.5k) → colour per vertex → write `.mesh`. `content/` is
never edited by hand: it is regenerated with this script.

### 3.4 Interface (skill `armada-ui`)

No shapes or colours made up in Rust. The kit `lib/web/ui/` is extended:

- Hull bar (5 clay dots `hull_pip` over a `toast` label), name of the system (another
  `toast` label), prompt "Land" / "Jump" (it reuses the action button `action`, tappable on
  touch). The reticle of the plan was not made.
- `export-ui.cjs` → `lib/content/ui/`; it is drawn with `src/ui/` / `ui::draw`.

### 3.5 Sound (optional in v1)

An engine hum that rises with the boost, a meteor hit, a jump "whoosh". The usual recipe
(Strudel → WAV).

## 4. Tests and screenshots

- Domain tests: a galaxy deterministic by seed, planets that overlap neither the star nor
  each other, belts off the landing orbits, a ship that does not go through planets,
  meteors sown the same twice, `world_seed_for` the same for all.
- Testbed: the field `"space": { "system": 0, "ship": [x,y,z], "facing": [yaw, pitch], "t": 12.0,
  "approach": true }` in `scene.json` and the steps `fly` and `land` (format in `TESTBED.md`) for framing.
- Scenes `lib/scenes/pr-space-*.json`: cruise towards a planet, meteor belt, landing
  prompt, gate, and the arrival in the world after landing.

## 5. Implementation phases

1. **Domain** `iso::space` with tests (no graphics).
2. **Assets** and `space_mesh.py`; first meshes in `content/space/`.
3. **3D render**: mesh loading, material, camera, sky; fly through a system with the keyboard.
4. **Game**: meteors, collisions, approach, landing in the world, jump gate, touch.
5. **Clay HUD** through the kit, testbed and scenes, docs (`mod.md`, `ARCHITECTURE.md`, `TESTBED.md`),
   version of `lib/Cargo.toml`, PR against `iso-rust`.

## 6. Risks

- **Performance on phones**: dozens of meteors = dozens of draw calls. Mitigation:
  few meshes and a limit of visible meteors (≈60); if that is not enough, join the meteors of a belt in
  one `Mesh` rebuilt per batch.
- **Meshes on WebGL1**: u16 indices → split; no `gl_FragDepth`; `mediump` precision.
- **Scale**: large f32 coordinates jitter; the system is drawn with its origin on the ship
  (relative camera).
- **Blender time**: decimate in the script and cache; meshes are generated once and
  versioned in `content/space/`.

## 7. Outside v1

Different planets (PLANETAS.md), galactic map, going back to space from the world (taking off),
combat, trade between systems, saving the position in space.
