# Rendering

This client domain holds the materials and primitives specific to Macroquad used to draw the scene and present the offscreen pass. It gathers the reusable visual components that do not stand for a rule of the world by themselves.

The scene shader also does the dithering of the player's occlusion: in the sprite branch, a vertex with `normal.w > 0` discards the pixels whose 4 × 4 Bayer threshold (read from `gl_FragCoord`) is below that value. `normal.w` is 0 in everything else, including what `draw_texture_ex` draws, so nothing changes for an opaque sprite. `Veil` is what writes that value.

Resources must have a clear owner and a lifetime controlled by the client. The public APIs of this domain must express rendering concepts and not leak decisions about terrain, entities or simulation.

It holds no persistent game state or domain algorithms. Consumers hand it data already computed.

## What comes from the engine

The pass that gives the scene its final look lives in `iso_engine::presentation`, and the light of fires and windows in
`iso_engine::lights`; their guides explain how they work. Armada uses the engine's defaults, which were born here, so a value
that only this game should change goes in the `GradeConfig` that `Game::new` loads, and not in the engine.

What those values mean for this game:

- **Depth of field.** A strong scale-model tilt-shift, with Tunic as the reference (Alex, 2026-12-20), and a sharp band of
  40% of the height (Alex, 2026-12-31). The blur follows the isometric depth, so the crown of a tree is as sharp as its
  trunk. The body and the jetpack are `Focus::Subject` and never blur; the bands of a building share one depth
  (`Focus::Spanning`, set by `game::scene::read_as_one`). Shadows, reflections and what is seen through (X-Ray) do not go
  into the map.
- **Lens.** No contrast of any kind: micro-contrast was tried and removed because it left silhouettes jagged.
- **Fires.** The light of several fires is that of the strongest and never the sum. By day they only glow; at night they
  also shape the faces that look at them, which the scene shader tints orange (`FIRE_TINT`). The ground is not tinted, since
  it already has its patch, and pose sheets only a little (`FIRE_HEAT_SHEET`), because the floating flame always goes with
  the player. The bolts of the storm are the cold lamps.
- **Windows and doors.** Their light is drawn on a target of its own and blurred with the scene, so that a pane out of focus
  is as soft as its wall. Sparks and other emissives go straight onto the screen. Without the glow material or the depth map,
  `hide_behind_scene` hides glows by their corners.
- **Menus.** `BlurFade::DEFAULT` blurs the world behind any open menu.

## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `scene_material.rs`

#### Functions and methods

- [`set_page_uv`](scene_material.rs) — Tells the shader how big one atlas page is as a share of the texture it is drawn from.
  - Signature: `pub fn set_page_uv(&self, page: (f32, f32)) {`

- [`load`](scene_material.rs) — Loads the material and points it at `shadow_map`.
  - Signature: `pub fn load(shadow_map: &Texture2D) -> Result<Self, String> {`

- [`bind`](scene_material.rs) — Draws everything that follows with this material.
  - Signature: `pub fn bind(&self) {`

- [`release`](scene_material.rs) — Hands drawing back to Macroquad's own pipeline, for the HUD.
  - Signature: `pub fn release(&self) {`

- [`of`](scene_material.rs) — The `Veil` that leaves a sprite with `opacity` of itself; `dithered` says whether the scene's material is bound to discard the pixels (Bayer grid in the shader) or it has to fall back to normal transparency.
  - Signature: `pub fn of(opacity: f32, dithered: bool) -> Self {`

- [`over`](scene_material.rs) — The vertex with the veil on: `normal.w` carries the share of pixels to discard and the colour's alpha is multiplied by `alpha`.
  - Signature: `pub fn over(self, mut vertex: Vertex) -> Vertex {`

- [`vertex`](scene_material.rs) — One vertex of the scene: a point, where to read the bound texture, a colour.
  - Signature: `pub fn vertex( position: (f32, f32), uv: (f32, f32), colour: Color, map_uv: (f32, f32), kind: f32, ) -> Vertex {`

The material blends the colours by source alpha but keeps the render target's opaque alpha. So the target's later composition does not dim semi-transparent sprites, shadows or clouds again.
- [`blob_flag`](scene_material.rs) — The `normal.x` of a lit blob vertex with `strength` (clamped to 0..=7): the flag and an eighth.
  - Signature: `pub fn blob_flag(strength: f32) -> f32 {`
- [`blob_weights`](scene_material.rs) — The `(normal.y, normal.z)` of a lit blob vertex that faces the left face by `left`.
  - Signature: `pub fn blob_weights(left: f32, right: f32) -> (f32, f32) {`
- [`SceneMaterial::set_light`](scene_material.rs) — Sets the light the next draws are shaded with: the `sun`.
  - Signature: `pub fn set_light( &self, (sun, moon): (Vec3, f32), (relief, shade): (f32, Color), (fires, lit): (&LightMap, bool), screen: (f32, f32), ) {`
- [`SceneMaterial::set_time`](scene_material.rs) — Sets how long the water has been moving for, in seconds.
  - Signature: `pub fn set_time(&self, seconds: f32) {`
- [`SceneMaterial::set_wake`](scene_material.rs) — Sets the points the swimmer stirs the water at: `(x, y, strength, age)` in world cells.
  - Signature: `pub fn set_wake(&self, points: &[[f32; 4]; WAKE_POINTS]) {`
- [`SceneMaterial::set_water_plane`](scene_material.rs) — Sets where the water's plane lies on screen: the world's origin there and half a cell's width and height.
  - Signature: `pub fn set_water_plane(&self, origin: (f32, f32), half_cell: (f32, f32)) {`
- [`sun_uniform`](scene_material.rs) — The `Sun` uniform for the direction towards the sun: it normalised, and its strength.
  - Signature: `pub fn sun_uniform(toward: Vec3) -> Vec4 {`

#### Constants

- [`SPRITE`](scene_material.rs) — `normal.z` of a vertex drawn from the bound texture, which is every sprite.
  - Declaration: `pub const SPRITE: f32 = 0.0;`

- [`SHADOW`](scene_material.rs) — `normal.z` of a vertex whose colour is the coverage read from the shadow atlas. The shadow does not sink towards black but towards the phase's `Shade` colour (`PhaseGrade::shade`, uniform `Shade`).
  - Declaration: `pub const SHADOW: f32 = 1.0;`
- [`UNLIT`](scene_material.rs) — `normal.x` of a sprite vertex drawn from a texture other than the atlas (a sheet of poses).
  - Declaration: `pub const UNLIT: f32 = 1.0;`
- [`SHEET_NORMALS`](scene_material.rs) — `normal.x` of a sprite vertex drawn from a sheet that carries its own normal map on the right half.
  - Declaration: `pub const SHEET_NORMALS: f32 = 2.0;`
- [`TERRAIN`](scene_material.rs) — `normal.x` of a vertex of a block of terrain drawn from the shared atlas.
  - Declaration: `pub const TERRAIN: f32 = 3.0;`
- [`BLOB`](scene_material.rs) — `normal.x` of a vertex of a clay blob drawn lit (a leaf, a drop of water, a fly): it has no map.
  - Declaration: `pub const BLOB: f32 = 8.0;`
- [`WATER`](scene_material.rs) — `normal.x` of a vertex of the top of a cell of water: the shader paints it whole, from `uv`.
  - Declaration: `pub const WATER: f32 = 5.0;`
- [`FOAM`](scene_material.rs) — `normal.x` of the foam the shore lays over a cell of water, after what the water mirrors.
  - Declaration: `pub const FOAM: f32 = 6.0;`
- [`WALL_FOAM`](scene_material.rs) — `normal.x` of the foam that climbs the vertical face of the bank at the water's edge.
  - Declaration: `pub const WALL_FOAM: f32 = 7.0;`
- [`WOBBLE`](scene_material.rs) — Where `normal.y` of a sprite vertex starts when it is a reflection.
  - Declaration: `pub const WOBBLE: f32 = 10.0;`
- [`AMBIENT`](scene_material.rs) — What a face in shade is lit with, as a share of its colour.
  - Declaration: `pub const AMBIENT: f32 = 0.375;`

### `grade.rs`

The colour of each of the seven phases, as the engine's `PhaseGrade`. The loop fades from one to the next in
`PHASE_TRANSITION_SECONDS` (`game::config`), starting from what is on screen.

- [`DAWN_GRADE`, `MORNING_GRADE`, `DAY_GRADE`, `AFTERNOON_GRADE`, `SUNSET_GRADE`, `DUSK_GRADE`, `NIGHT_GRADE`](grade.rs) — One for each phase. Midday leaves the scene untouched. At night shadows turn indigo and what is lit turns lavender, and the scene shader adds a faint moon rim.
- [`grade_for`](grade.rs) — The grade a baked phase presents with.
  - Signature: `pub fn grade_for(phase: BakePhase) -> PhaseGrade {`
- [`night_share`](grade.rs) — How far into the night `grade` is, `0.0` at dusk and earlier, `1.0` at night: the fires shape the light.
  - Signature: `pub fn night_share(grade: &PhaseGrade) -> f32 {`

**Coloured shadows** (Tunic as the reference, Alex 2026-12-20): each `PhaseGrade` brings `shade`. Its rgb is the dark colour cast shadows blend towards (baked, volume, the player's and the clouds': everything the `SHADOW` branch of the scene shader paints), instead of black: deep blue by day, violet at dawn and dusk, almost black indigo at night. Its alpha is how much of that colour's tone a face the sun does not reach takes (`light_by`: `colour *= mix(1, Shade.rgb / luma, Shade.a·(1 − sun))`, keeping the brightness): 0.12–0.14 by day, 0 at night, where the moon already rules. It is a touch, not hemispheric light (rejected in PR #155): it does not change how much light a face receives, only its tone.

**Haze by distance** (Tunic as the reference, Alex 2026-12-20): in the same pass, after the tint and before adding the fires, the colour moves towards `PhaseGrade::haze`. It reads the same depth map as the DoF. Its focus (`DepthFrame::haze_focus`) is the depth of the player's exact feet, not that of their rounded column as in the DoF's focus: otherwise the haze jumps a tile at once on crossing each one and flickers while walking (Alex saw it on an iPhone): only what is behind the player (higher on screen) melts into the air; what is in front and their surroundings stay clean. Each phase brings its air (`haze`): light blue by day, golden in the afternoon, amber at dusk, dark indigo at night; strength 0.26–0.36, never covering the land. It is interpolated with the rest of the grade when the phase changes. Fires are added afterwards, so a distant flame does not go out in the haze.

### `ailment_lens.rs`

What the player feels from their ailments, as the `ScreenEffect` of the last pass: daze waves the view and doubles it
(`ailSway`, `ailGhost`), venom greens the edges with a beat and the burn lights them up (`ailTone`). `Ails` carries burn,
venom, daze (0 to 1) and the seconds of its clock; every wave fits whole in a turn of the clock. Without ailments it costs no
extra sample. It is not camera shake.

- [`AILS`](ailment_lens.rs) — The uniform, which the loop sets every frame with `GradeMaterial::set_effect`.
- [`effect`](ailment_lens.rs) — What the last pass of the scene runs of this game.
  - Signature: `pub fn effect() -> ScreenEffect {`

### `gpu_check.rs`

- [`SUITE`](gpu_check.rs) — The window the checks that draw run in, and the environment variables CI sets for them.

The checks run inside `cargo test` with the engine's `GpuSuite`, which opens a window in a process of its own. Without
`DISPLAY` they are skipped; with `ARMADA_GPU_REQUIRED=1` (CI sets it) they fail instead. Locally: `xvfb-run -a cargo test`;
in CI, Mesa (llvmpipe) + Xvfb, also under `cargo llvm-cov`.

They compile the shaders with the game's own GLSL inside and play whole scenes of `lib/scenes/` with `app::run_scene` (player,
shop, smithy, backpack, minimap, editor, space): they walk the frame loop, the UI and the menus with real GL, and that is what
raises the coverage of `game/`, `ui/`, `maker/` and `space/`. To cover a new screen, add its scene to the list of
`gpu_check.test.rs`.

## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `scene_material.rs`

#### Internal constants

- [`SHADOW_MAP`](scene_material.rs) — The name the shader gives the shadow atlas. `Texture` and `_ScreenTexture` belong to Macroquad.
  - Declaration: `const SHADOW_MAP: &str = "ShadowMap";`

- [`VERTEX`](scene_material.rs) — GLSL vertex (`#version 100`) of the grade/material shader.
  - Declaration: `const VERTEX: &str = r#"#version 100 attribute vec3 position;`

- [`FRAGMENT`](scene_material.rs) — GLSL fragment (`#version 100`) of the material shader.
  - Declaration: `const FRAGMENT: &str = r#"#version 100 #ifdef GL_FRAGMENT_PRECISION_HIGH precision highp float;`
