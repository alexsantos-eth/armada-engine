# Rendering

This client domain holds the materials and primitives specific to Macroquad used to draw the scene and present the offscreen pass. It gathers the reusable visual components that do not stand for a rule of the world by themselves.

The scene shader also does the dithering of the player's occlusion: in the sprite branch, a vertex with `normal.w > 0` discards the pixels whose 4 × 4 Bayer threshold (read from `gl_FragCoord`) is below that value. `normal.w` is 0 in everything else, including what `draw_texture_ex` draws, so nothing changes for an opaque sprite. `Veil` is what writes that value.

Resources must have a clear owner and a lifetime controlled by the client. The public APIs of this domain must express rendering concepts and not leak decisions about terrain, entities or simulation.

It holds no persistent game state or domain algorithms. Consumers hand it data already computed.

## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `fire_map.rs`

The light of the fires is computed once per texel of two small maps (96 × 96 stretched over the screen) and not once per pixel and per lamp: the shaders do one read instead of walking up to eight fires.

- **Direction** (`FireAim`, only at night): the sum of the vectors towards each lamp, as long as its light is strong. `dot(normal, vector)` gives the same as adding the lamps one by one. The scene shader lightens faces with it and tints orange the ones that look at the fire (`FIRE_TINT`); the ground is not tinted (it already has its patch) and pose sheets, such as the player, only a little (`FIRE_HEAT_SHEET`), because the floating flame always goes with them.
- **Glow** (`FireGlow`, at any time with fires in view): patch, halo and bloom, each that of the strongest lamp, never the sum. The grade reads it once. Since the night tint puts the red out, the grade gives the warmth back to the very orange pixels that fall inside the patch (`ember`).

Lit windows and doors (`PaneLight`) go into the same maps, but only light outwards from their wall (`out`). What is in front of them has its back to the camera, so part of their light falls from above (`PANE_TOP`, the alpha of the direction map) and shows on crowns and edges. The ground does not receive it: its straight patch is drawn by `effects/windows.rs`. The alpha of the glow map keeps how much of its colour a warm face holds on to.

The maps keep no colour, only whether the light is **cold**: the bolts of the storm (`FireLight::cold`) take their strength off the alpha of the direction map (128 is "nothing", above it the light from above, below it the cold one) and add no warmth to the alpha of the glow map. With that both shaders choose between the orange of the fire and `BOLT_COLOUR`, without reading more textures.

Without lights nothing is painted or read (`FireOn`).

- [`FireMap::new`](fire_map.rs) — Two dark maps.
- [`FireMap::aim`](fire_map.rs) and [`FireMap::glow`](fire_map.rs) — The direction and glow textures.
- [`FireMap::paint_aim`](fire_map.rs) — Paints the light that shapes faces, thrown by `lamps` and `panes` over a `screen` of `tile`s.
- [`FireMap::paint_glow`](fire_map.rs) — Paints the glow of `lamps`, whose bloom ignores the phase's `response`, and the reach of `panes`.
- [`FIRE_MAP_SIDE`](fire_map.rs) — The side of both maps, in texels: they stretch over the whole screen, whatever its size.
- [`AIM_RANGE`, `WASH_RANGE`, `BLOOM_RANGE`](fire_map.rs) — How much a full channel is worth; each shader repeats its own and a test checks it.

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
  - Signature: `pub fn set_light( &self, (sun, moon): (Vec3, f32), (relief, shade): (f32, Color), (fires, lit): (&FireMap, bool), screen: (f32, f32), ) {`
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

#### Types

- [`PhaseGrade`](grade.rs) — How a phase reads on screen: the multiplier over the scene, the saturation around the luma, the lift of blacks, the sun, the relief and the haze (`haze`: colour of the air, alpha = how much of the farthest land it takes).
  - Declaration: `pub struct PhaseGrade { pub tint: Color, pub saturation: f32, pub lift: Color, pub sun: Vec3, pub relief: f32, pub haze: Color }`

- [`GradeTransition`](grade.rs) — The crossfade between the presented grade and the one the world wants now.
  - Declaration: `pub struct GradeTransition { current: PhaseGrade, from: PhaseGrade, to: PhaseGrade, elapsed: f32 }`

- [`GradeMaterial`](grade.rs) — The presentation material: a full-screen pass that applies the grade and the depth of field when composing the offscreen scene.
  - Declaration: `pub struct GradeMaterial { material: Material }`

#### Functions and methods

- [`grade_for`](grade.rs) — The grade a baked phase presents with.
  - Signature: `pub fn grade_for(phase: BakePhase) -> PhaseGrade {`

- [`lerp_grade`](grade.rs) — The blend between two phases' grades at `t` of the crossfade, per channel.
  - Signature: `pub fn lerp_grade(from: PhaseGrade, to: PhaseGrade, t: f32) -> PhaseGrade {`

- [`GradeTransition::new`](grade.rs) — A settled transition displaying `grade`.
  - Signature: `pub fn new(grade: PhaseGrade) -> Self {`

- [`GradeTransition::set_target`](grade.rs) — Points the transition at `grade`; re-selecting the grade it already wants changes nothing.
  - Signature: `pub fn set_target(&mut self, grade: PhaseGrade) {`

- [`GradeTransition::advance`](grade.rs) — Advances the crossfade by `dt` seconds and returns the grade to present.
  - Signature: `pub fn advance(&mut self, dt: f32) -> PhaseGrade {`

- [`GradeMaterial::load`](grade.rs) — Loads the material; fails the same way the scene's one does when the context has no OpenGL.
  - Signature: `pub fn load() -> Result<Self, String> {`

- [`GradeMaterial::bind`](grade.rs) — Applies the uniforms of the grade and of the depth of field (scale of a texel of the target, depth map and focus at the player's feet) and draws what follows with this material.
  - Signature: `pub fn bind(&self, grade: &PhaseGrade, texel_size: Vec2, depth: &Texture2D, focus: f32) {`

- [`AILMENT_GLSL`](ailment_lens.rs), [`AILS`](ailment_lens.rs) — What the player feels from their ailments, in the same pass: daze waves the view and doubles it (`ailSway`, `ailGhost`), venom greens the edges with a beat and the burn lights them up (`ailTone`). `Ails` carries burn, venom, daze (0 to 1) and the seconds of its clock; every wave fits whole in a turn of the clock. Without ailments it costs no extra sample. It is not camera shake.

- [`GradeMaterial::release`](grade.rs) — Hands drawing back to Macroquad's own pipeline, for the interface.
  - Signature: `pub fn release(&self) {`

#### Constants

- [`HAZE_START`](grade.rs) — How far behind the player's feet, as a share of the screen's height, the haze starts.
  - Declaration: `pub const HAZE_START: f32 = 0.1;`

- [`HAZE_RAMP`](grade.rs) — How much further back the haze takes to reach its phase's full strength.
  - Declaration: `pub const HAZE_RAMP: f32 = 0.5;`

- [`DAWN_GRADE`](grade.rs) — Sunrise: the warm, low sun of a scene baked for `BakePhase::Dawn`.
  - Declaration: `pub const DAWN_GRADE: PhaseGrade = PhaseGrade {`

- [`DAY_GRADE`](grade.rs) — Midday: the scene untouched.
  - Declaration: `pub const DAY_GRADE: PhaseGrade = PhaseGrade {`

- [`SUNSET_GRADE`](grade.rs) — Sunset: the amber hour, punchier than dawn.
  - Declaration: `pub const SUNSET_GRADE: PhaseGrade = PhaseGrade {`

- [`NIGHT_GRADE`](grade.rs) — Night: the scene cool, desaturated and with its blacks lifted; with `Moon` (the grade's share of night) shadows turn indigo, what is lit turns lavender and the scene shader adds a faint moon rim to what looks up and back.
  - Declaration: `pub const NIGHT_GRADE: PhaseGrade = PhaseGrade {`

The material writes opaque alpha and is painted by replacement (no blending), so the grade pass never leaves the framebuffer semi-transparent or mixed with the previous content. In that same pass it applies the depth of field (see `depth_of_field.rs`): the radius of the disc bokeh (see `lens.rs`) comes from each pixel's isometric depth, not from its height on screen; then come the lens tone and the vignette. The real size of the render target is handed over as a uniform so that the radius is stable in pixels on resizing. A change of phase does not cut the world at once: the loop presents the grade through `GradeTransition`, which interpolates tint, saturation and blacks with smoothing (smoothstep) over `PHASE_TRANSITION_SECONDS` (`game::config`), starting from what is on screen when it changes halfway.

**Coloured shadows** (Tunic as the reference, Alex 2026-12-20): each `PhaseGrade` brings `shade`. Its rgb is the dark colour cast shadows blend towards (baked, volume, the player's and the clouds': everything the `SHADOW` branch of the scene shader paints), instead of black: deep blue by day, violet at dawn and dusk, almost black indigo at night. Its alpha is how much of that colour's tone a face the sun does not reach takes (`light_by`: `colour *= mix(1, Shade.rgb / luma, Shade.a·(1 − sun))`, keeping the brightness): 0.12–0.14 by day, 0 at night, where the moon already rules. It is a touch, not hemispheric light (rejected in PR #155): it does not change how much light a face receives, only its tone.

**Haze by distance** (Tunic as the reference, Alex 2026-12-20): in the same pass, after the tint and before adding the fires, `graded = mix(graded, Haze.rgb, hazeShare(uv)·Haze.a)`. `hazeShare` reads the same depth map as the DoF and rises with `smoothstep(HAZE_START, HAZE_START + HAZE_RAMP, HazeFocus − depth)`. `HazeFocus` (`DepthFrame::haze_focus`) is the depth of the player's exact feet, not that of their rounded column as in the DoF's focus: otherwise the haze jumps a tile at once on crossing each one and flickers while walking (Alex saw it on an iPhone): only what is behind the player (higher on screen) melts into the air; what is in front and their surroundings stay clean. Each phase brings its air (`haze`): light blue by day, golden in the afternoon, amber at dusk, dark indigo at night; strength 0.26–0.36, never covering the land. It is interpolated with the rest of the grade when the phase changes. Fires are added afterwards, so a distant flame does not go out in the haze.
- [`MORNING_GRADE`](grade.rs) — Morning: the light still warm but already clean, between dawn and midday.
  - Declaration: `pub const MORNING_GRADE: PhaseGrade = PhaseGrade;`
- [`AFTERNOON_GRADE`](grade.rs) — Afternoon: golden light, between midday and sunset.
  - Declaration: `pub const AFTERNOON_GRADE: PhaseGrade = PhaseGrade;`
- [`DUSK_GRADE`](grade.rs) — Dusk: the blue hour, cool violet light with the blacks starting to lift.
  - Declaration: `pub const DUSK_GRADE: PhaseGrade = PhaseGrade;`

### `depth_of_field.rs`

The depth of field blurs by **isometric depth** (the world's `x + y`, the same coordinate that sorts the drawing) and not by height on screen: the crown of a tall tree or the roof of a tower are exactly as sharp as their base. After drawing the scene, the loop draws the already sorted list again into a depth map at half the scene's resolution per axis (`DEPTH_MAP_SCALE`, the blur reads it by texture coordinates; `DepthTarget`, `DepthMaterial`, `sprites::draw_depth`): each draw carries a `DepthStamp` in the colour (two 16-bit bounds) and in `normal.x` (the elevation), and the fragment writes `clamp((y + lift) / height, least, most)` in two bytes, with an alpha test at 0.5. A standing sprite (`Focus::Standing`) has both bounds equal, that of its tile; the bands of an entity of several tiles (`Focus::Spanning`, set by `game::scene::read_as_one`) share the mean depth of their bands, so the haze and the blur do not draw a line at each cut of a roof or a wall; the top face of a terrain column (`Focus::Surface`) is read pixel by pixel between the far and the near corner of its tile, so flat ground is still a continuous gradient, and the side faces take the near corner. Depths are measured as the height on screen the ground would have at the camera's level (`DepthFrame`), so a flat field at the camera's level reads the same as before. The focus of the surroundings falls on the player's rounded column (`get_player_column`). The body and the jetpack use `Focus::Player`: the stamp carries the mark in `normal.y` and the map writes it in alpha for each visible pixel of the sprite, its semi-transparent edges included. The composition gives those pixels zero radius and applies the scene's colour grade and vignette to them. Shadows, reflections, the player's ellipse and what the player sees through (X-Ray) do not go in; what is not drawn (the void) falls back to the height on screen. The grade reads the map and applies three zones, with Tunic as the reference (Alex, 2026-12-20: a stronger scale-model tilt-shift): a focal band centred on the player's feet (`FOCAL_HALF_HEIGHT` 0.20, a band of 40% of the height; Alex, 2026-12-31: a larger sharp area) with CoC 0, a long `smoothstep` ramp of `TRANSITION_HEIGHT` 0.34 and a plateau with radius `max_blur_radius(height)` = `MAX_BLUR_SHARE` 0.009 of the target's height (7.2 px at 800), never below `MIN_MAX_BLUR_PX` 4, so it looks the same on a phone as on a monitor. The blur itself is the disc bokeh of `lens.rs`. The GPU part is checked with `armada-visual-check`; the arithmetic of both shaders has its CPU mirror in `depth_of_field.test.rs`.

#### Types

- [`DepthFrame`](depth_of_field.rs) — What one frame's projection says about depth: where the ground of the camera's level sits on screen.
  - Declaration: `pub struct DepthFrame { ground_origin, elevation_step, level, tile_height, height, focus }`

- [`DepthStamp`](depth_of_field.rs) — The depth a draw writes: `pixel_y + lift` as a share of the screen, held between `least` and `most`.
  - Declaration: `pub struct DepthStamp { pub least: f32, pub most: f32, pub lift: f32, sharp: bool }`

- [`DepthMaterial`](depth_of_field.rs) — The material the depth pass draws with.
  - Declaration: `pub struct DepthMaterial { material: Material }`

- [`DepthTarget`](depth_of_field.rs) — The scene-resolution map of depths the grade reads; cleared to "nothing drawn" each frame.
  - Declaration: `pub struct DepthTarget { target: RenderTarget, size: (u32, u32) }`

#### Functions and methods

- [`encode_depth`](depth_of_field.rs) — Packs a depth into two bytes, high byte first, held to the map's range.
  - Signature: `pub fn encode_depth(depth: f32) -> [u8; 2] {`

- [`DepthFrame::new`](depth_of_field.rs) — The depth frame of `projection` at the camera level `level`, focused on the player's rounded column (`feet` = the feet as `player_feet` projects them, expected as `rp + 0.5`; `get_player_column(feet - 0.5)`), just as `scene_key` sorts.
  - Signature: `pub fn new(projection: ProjectionConfig, level: f64, height: f32, feet: GridPoint) -> Self {`

- [`DepthFrame::focus`](depth_of_field.rs) — The depth of the player's feet, which the focal band is centred on.
  - Signature: `pub fn focus(&self) -> f32 {`

- [`DepthFrame::height`](depth_of_field.rs) — The screen's height in pixels, which depths are a share of.
  - Signature: `pub fn height(&self) -> f32 {`

- [`DepthFrame::stamp`](depth_of_field.rs) — Where a draw sorted by `key` sits in depth, read as `focus` says.
  - Signature: `pub fn stamp(&self, key: DrawKey, focus: Focus) -> DepthStamp {`

- [`DepthStamp::over`](depth_of_field.rs) — Lays the stamp over `vertex`: the two bounds in its colour, the lift in `normal.x`, and the sharp flag.
  - Signature: `pub fn over(&self, vertex: &mut Vertex) {`

- [`DepthMaterial::load`](depth_of_field.rs) — Loads the material; fails like the scene's does when the context has no OpenGL.
  - Signature: `pub fn load() -> Result<Self, String> {`

- [`DepthTarget::new`](depth_of_field.rs) — Allocates the map for a framebuffer of `width` by `height` pixels.
  - Signature: `pub fn new(width: f32, height: f32) -> Self {`

- [`DepthTarget::resize`](depth_of_field.rs) — Reallocates only after the framebuffer's size changed.
  - Signature: `pub fn resize(&mut self, width: f32, height: f32) {`

- [`DepthTarget::texture`](depth_of_field.rs) — The map, for the grade to sample.
  - Signature: `pub fn texture(&self) -> &Texture2D {`

- [`DepthTarget::begin`](depth_of_field.rs) — Clears the map and points following drawing at it through `material`, in the scene's own pixel coordinates.
  - Signature: `pub fn begin(&self, material: &DepthMaterial, frame: &DepthFrame) {`

- [`DepthTarget::end`](depth_of_field.rs) — Hands drawing back to Macroquad's own pipeline.
  - Signature: `pub fn end(&self) {`
- [`max_blur_radius`](depth_of_field.rs) — The full blur radius, in pixels, for a scene target `height` pixels tall.
  - Signature: `pub fn max_blur_radius(height: f32) -> f32 {`
- [`DepthFrame::haze_focus`](depth_of_field.rs) — The depth of the player's exact feet, not rounded to a column: the haze is measured from it.
  - Signature: `pub fn haze_focus(&self) -> f32 {`
- [`DepthFrame::tolerance`](depth_of_field.rs) — How much nearer than a pixel the depth map may read before light on it counts as covered: a fifth.
  - Signature: `pub fn tolerance(&self) -> f32 {`

#### Constants

- [`DEPTH_MIN`](depth_of_field.rs) — The lowest depth the map can hold, as a share of the screen's height from its top.
  - Declaration: `pub const DEPTH_MIN: f32 = -1.0;`

- [`DEPTH_SPAN`](depth_of_field.rs) — How much depth the map spans above [`DEPTH_MIN`]: feet far below the screen still count.
  - Declaration: `pub const DEPTH_SPAN: f32 = 3.0;`

- [`FOCAL_HALF_HEIGHT`](depth_of_field.rs) — Half the height of the band around the focus that stays perfectly sharp (CoC 0).
  - Declaration: `pub const FOCAL_HALF_HEIGHT: f32 = 0.20;`

- [`TRANSITION_HEIGHT`](depth_of_field.rs) — How far past the focal band the blur takes to reach its full radius: a long, gentle ramp.
  - Declaration: `pub const TRANSITION_HEIGHT: f32 = 0.20;`


- [`DEPTH_MAP`](depth_of_field.rs) — The name the grade gives the depth map.
  - Declaration: `pub const DEPTH_MAP: &str = "DepthMap";`

- [`GRADE_DEPTH_GLSL`](depth_of_field.rs) — The GLSL the grade includes to read the depth map and turn it into a blur radius.
  - Declaration: `pub const GRADE_DEPTH_GLSL: &str = r#"`

- [`DEPTH_FRAGMENT`](depth_of_field.rs) — The depth pass's fragment shader: alpha-tested artwork writing its depth in two bytes.
  - Declaration: `pub const DEPTH_FRAGMENT: &str = r#"#version 100`
- [`MAX_BLUR_SHARE`](depth_of_field.rs) — The full blur radius as a share of the scene target's height.
  - Declaration: `pub const MAX_BLUR_SHARE: f32 = 0.009;`
- [`MIN_MAX_BLUR_PX`](depth_of_field.rs) — The full blur radius never drops below this many pixels, on a short screen.
  - Declaration: `pub const MIN_MAX_BLUR_PX: f32 = 4.0;`
- [`DEPTH_MAP_SCALE`](depth_of_field.rs) — The depth map's size as a share of the scene's, each way: the blur reads it by texture coordinates.
  - Declaration: `pub const DEPTH_MAP_SCALE: f32 = 0.5;`

### `lens.rs`

The lens of the scale-model look, included in the presentation fragment. **Disc bokeh**: `BOKEH_TAPS` (24) samples in a Vogel spiral, turned per pixel with interleaved gradient noise (`BOKEH_TURN_GLSL`, `bokehTurn`) so that at large radii the samples melt into a smooth blur instead of showing as copies of the scene (golden angle, equal-area radii `√((i + ½)/n)`), unrolled from `vogel_offsets` and scaled by the CoC radius; each sample weighs `1 + BOKEH_HIGHLIGHT·luma⁴`, so highlights keep their disc and the corners of blurred blocks round off like clay instead of washing out (the previous filter of 9 samples in a cross left grid ghosts). With a radius < 0.05 px a single sample is read. With `focus = 1 − radius/max`, **tone**: saturation `+SCENE_SATURATION + FOCUS_SATURATION·focus` (0% over the whole scene, +2% in focus) before the phase grade; the lens does not touch contrast (removed on request). **Vignette**: `1 − VIGNETTE_STRENGTH·smoothstep(VIGNETTE_START, 1, d)` with `d` 0 at the centre and 1 at the corner (−14% at the corners), multiplied with the `Tint`. The client has no SSAO pass and does not draw `contact_shadow`: the darkness between blocks comes baked from Blender's clay render, and it is not reinforced on screen (micro-contrast was tried and removed: it left silhouettes jagged). The arithmetic has its mirror in `lens.test.rs`.

#### Functions and methods

- [`vogel_offsets`](lens.rs) — The `count` taps of a Vogel spiral over the unit disc: tap `i` at radius `√((i + ½) / n)`.
  - Signature: `pub fn vogel_offsets(count: usize) -> Vec<(f32, f32)> {`

- [`glsl_float`](lens.rs) — `value` written as a GLSL float literal.
  - Signature: `pub fn glsl_float(value: f32) -> String {`

- [`lens_glsl`](lens.rs) — The GLSL the presentation includes: `bokeh`, `lensTone` and `vignette`.
  - Signature: `pub fn lens_glsl() -> String {`
- [`glow_lens_glsl`](lens.rs) — The GLSL that blurs the glow map by the same disc as the scene: `glowBokeh`, the plain mean of the taps.
  - Signature: `pub fn glow_lens_glsl() -> String {`

#### Constants

- [`BOKEH_TAPS`](lens.rs) — How many taps the bokeh disc reads.
  - Declaration: `pub const BOKEH_TAPS: usize = 16;`

- [`GOLDEN_ANGLE`](lens.rs) — The turn between consecutive Vogel taps, in radians: `π (3 − √5)`.
  - Declaration: `pub const GOLDEN_ANGLE: f32 = 2.399_963;`

- [`BOKEH_HIGHLIGHT`](lens.rs) — How much more a fully bright tap weighs in the bokeh than a black one (`1 + k·luma⁴`).
  - Declaration: `pub const BOKEH_HIGHLIGHT: f32 = 2.0;`

- [`SCENE_SATURATION`](lens.rs) — Saturation added everywhere, as a share of the source.
  - Declaration: `pub const SCENE_SATURATION: f32 = 0.0;`

- [`FOCUS_SATURATION`](lens.rs) — Saturation added on top where the scene is perfectly sharp.
  - Declaration: `pub const FOCUS_SATURATION: f32 = 0.02;`


- [`VIGNETTE_START`](lens.rs) — How far from the centre (0) to a corner (1) the vignette starts.
  - Declaration: `pub const VIGNETTE_START: f32 = 0.55;`

- [`VIGNETTE_STRENGTH`](lens.rs) — How much the vignette darkens the very corners.
  - Declaration: `pub const VIGNETTE_STRENGTH: f32 = 0.14;`
- [`BOKEH_TURN_GLSL`](lens.rs) — The GLSL of the turn each pixel gives the bokeh's spiral: interleaved gradient noise.
  - Declaration: `pub const BOKEH_TURN_GLSL: &str = r#" mat2 bokehTurn();`

### `render_target.rs`

#### Functions and methods

- [`render_target_size`](render_target.rs) — Turns the framebuffer's size into whole dimensions valid for a texture, rounding up and avoiding zero or non-finite values.
  - Signature: `pub fn render_target_size(width: f32, height: f32) -> (u32, u32) {`

- [`SceneTarget::new`](render_target.rs) — Allocates a nearest-filtered target for a framebuffer of `width` by `height` pixels.
  - Signature: `pub fn new(width: f32, height: f32) -> Self {`

- [`SceneTarget::resize`](render_target.rs) — Reallocates only after the framebuffer's texture dimensions changed.
  - Signature: `pub fn resize(&mut self, width: f32, height: f32) -> bool {`

- [`SceneTarget::begin`](render_target.rs) — Directs the scene's drawing to the offscreen target keeping the coordinate system in framebuffer pixels.
  - Signature: `pub fn begin(&self) {`

- [`SceneTarget::present`](render_target.rs) — Goes back to the framebuffer, flips the offscreen texture vertically and composes the finished scene, applying the grade and the depth of field (map `depth`, focus `focus`) with the presentation material when available.
  - Signature: `pub fn present( &self, material: Option<&GradeMaterial>, grade: &PhaseGrade, (depth, focus): (&Texture2D, f32), ) {`

## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `grade.rs`

#### Internal constants

- [`VERTEX`](grade.rs) — GLSL vertex (`#version 100`) of the grade/material shader.
  - Declaration: `const VERTEX: &str = r#"#version 100 attribute vec3 position;`

- [`FRAGMENT_HEAD`](grade.rs) — Head of the presentation fragment: precision, `uv` and the grade's uniforms.
  - Declaration: `const FRAGMENT_HEAD: &str = r#"#version 100 #ifdef GL_FRAGMENT_PRECISION_HIGH`

- [`FRAGMENT_BODY`](grade.rs) — Body of the fragment: blurs with the radius of `blurRadius`, scales by `Tint`, shifts saturation around the Rec. 601 luma and adds `Lift`.
  - Declaration: `const FRAGMENT_BODY: &str = r#"`

- [`fragment`](grade.rs) — The grade's fragment shader: its head, the depth-of-field reader, the haze, the lens and its body.
  - Signature: `fn fragment() -> String {`

- [`grade_pipeline`](grade.rs) — The grade's pipeline: opaque replacement (no blending) so that the pass never mixes with the framebuffer's previous content.
  - Signature: `fn grade_pipeline() -> PipelineParams {`

### `scene_material.rs`

#### Internal constants

- [`SHADOW_MAP`](scene_material.rs) — The name the shader gives the shadow atlas. `Texture` and `_ScreenTexture` belong to Macroquad.
  - Declaration: `const SHADOW_MAP: &str = "ShadowMap";`

- [`VERTEX`](scene_material.rs) — GLSL vertex (`#version 100`) of the grade/material shader.
  - Declaration: `const VERTEX: &str = r#"#version 100 attribute vec3 position;`

- [`FRAGMENT`](scene_material.rs) — GLSL fragment (`#version 100`) of the material shader.
  - Declaration: `const FRAGMENT: &str = r#"#version 100 #ifdef GL_FRAGMENT_PRECISION_HIGH precision highp float;`

### `backdrop.rs`

- `fade(blur, open, frame_ms)` — The blur pixels behind an open menu in this frame: it rises to `MENU_BLUR_PX` while a menu is open (shop, backpack) and drops to zero on closing. The presentation pass applies it to the whole scene (`MenuBlur` in `grade.rs`).

- `glow_material`: material of the night light (windows and doors); it compares each pixel's depth with the depth-of-field map and discards what is behind terrain or entities. Without the material or the map, `hide_behind_scene` hides it by corners.

#### Functions and methods

- [`fade`](backdrop.rs) — The blur `blur` pixels wide a frame of `frame_ms` later.
  - Signature: `pub fn fade(blur: f32, open: bool, frame_ms: f64) -> f32 {`

#### Constants

- [`MENU_BLUR_PX`](backdrop.rs) — The blur, in pixels of the scene target, once a menu is fully open.
  - Declaration: `pub const MENU_BLUR_PX: f32 = 7.0;`
- [`FADE_MS`](backdrop.rs) — Milliseconds the blur takes to go from clear to full (and back).
  - Declaration: `pub const FADE_MS: f32 = 180.0;`

## Window and door light with blur (`glow_material.rs`)

The night light of windows and doors (`DrawKind::Glow`) is not drawn straight onto the screen: `GlowTarget` is a target of its own, clear where there is no light, that keeps premultiplied light and its coverage. `GlowMaterial` draws it there comparing each pixel's depth with the depth-of-field map (what is in front hides it). The grade (`GlowMap`, `GlowOn`, `glow_lens_glsl`) blurs it with the same disc as the scene and lays it over the graded result, so a pane out of focus looks as soft as its wall. Sparks and other emissives that are not `Glow` are still drawn onto the screen after the grade. Without the material or the depth map, glows go straight to the screen as before.

## Checks with a real OpenGL context (`gpu_check.rs`, tests only)

`gpu_check::run_suite` runs checks that really draw (compiling the shaders, painting a `SceneTarget`, presenting with the grade) inside `cargo test`. Macroquad opens a single window per process, so the test launches itself again as a child process (`ARMADA_GPU_SUITE`), which opens the window and runs every check; the parent requires it to end well. Without `DISPLAY` it is skipped; with `ARMADA_GPU_REQUIRED=1` (CI sets it) it fails instead. Locally: `xvfb-run -a cargo test`; in CI, Mesa (llvmpipe) + Xvfb, also under `cargo llvm-cov`, so this drawing code counts towards coverage. For a new check one more `fn()` in the list of `gpu_check.test.rs` is enough.

The checks of `gpu_check.test.rs` also play whole scenes of `lib/scenes/` with `app::run_scene` (player, shop, smithy, backpack, minimap, editor, space): they walk the frame loop, the UI and the menus with real GL, and that is what raises the coverage of `game/`, `ui/`, `maker/` and `space/`. To cover a new screen, add its scene to the list.

### `glow_material.rs`

#### Functions and methods

- [`span_of`](glow_material.rs) — What a glow vertex carries in `normal.xyz` for the shader: the least and most depth the light may take.
  - Signature: `pub fn span_of(stamp: DepthStamp, flat: bool) -> Vec3 {`
- [`GlowMaterial::load`](glow_material.rs) — Loads the material; fails like the scene's does when the context has no OpenGL.
  - Signature: `pub fn load() -> Result<Self, String> {`
- [`GlowMaterial::aim`](glow_material.rs) — Points the material at the `depth_map` of the frame `frame` was made for.
  - Signature: `pub fn aim(&self, depth_map: &Texture2D, frame: &DepthFrame) {`
- [`GlowMaterial::bind`](glow_material.rs) — Draws the following meshes with the material.
  - Signature: `pub fn bind(&self) {`
- [`GlowMaterial::release`](glow_material.rs) — Hands drawing back to Macroquad's own pipeline.
  - Signature: `pub fn release(&self) {`
- [`GlowTarget::new`](glow_material.rs) — Allocates the target for a framebuffer of `width` by `height` pixels.
  - Signature: `pub fn new(width: f32, height: f32) -> Self {`
- [`GlowTarget::resize`](glow_material.rs) — Reallocates only after the framebuffer's size changed.
  - Signature: `pub fn resize(&mut self, width: f32, height: f32) {`
- [`GlowTarget::texture`](glow_material.rs) — The light, for the grade to sample.
  - Signature: `pub fn texture(&self) -> &Texture2D {`
- [`GlowTarget::begin`](glow_material.rs) — Clears the target and points the drawing that follows at it, in the scene's pixels.
  - Signature: `pub fn begin(&self) {`

### `gpu_check.rs`

#### Functions and methods

- [`run_suite`](gpu_check.rs) — Runs `checks` in a GL context: the test `test_name` of this binary is its own parent and child.
  - Signature: `pub fn run_suite(test_name: &str, checks: &[Check]) {`
