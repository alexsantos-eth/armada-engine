# Rendering

This client domain holds the materials and primitives specific to Macroquad used to draw the scene and present the offscreen pass. It gathers the reusable visual components that do not stand for a rule of the world by themselves.

Resources must have a clear owner and a lifetime controlled by the client. The public APIs of this domain must express rendering concepts and not leak decisions about terrain, entities or simulation.

It holds no persistent game state or domain algorithms. Consumers hand it data already computed.

## What comes from the engine

The shader of the world, with its water and the shadows of the clouds, lives in `iso_engine::scene`; the pass that gives the
scene its final look in `iso_engine::presentation`; and the light of fires and windows in `iso_engine::lights`. Their guides
explain how they work. Armada uses the engine's defaults, which were born here, so a value that only this game should change
goes in the `SceneConfig` or the `GradeConfig` that `Game::new` loads, and not in the engine.

What those values mean for this game:

- **Scene shader.** `loops::frame_loop` gives it the sun and the `shade` of the phase, and the lamps only when something is
  lit. The water is clear turquoise with white glints; a sky reflected in it was rejected, as was a hemispheric light.
- **Depth of field.** A strong scale-model tilt-shift, with Tunic as the reference (Alex, 2026-12-20), and a sharp band of
  40% of the height (Alex, 2026-12-31). The blur follows the isometric depth, so the crown of a tree is as sharp as its
  trunk. The body and the jetpack are `Focus::Subject` and never blur; the bands of a building share one depth
  (`Focus::Spanning`, set by `game::scene::read_as_one`). Shadows, reflections and what is seen through (X-Ray) do not go
  into the map.
- **Lens.** No contrast of any kind: micro-contrast was tried and removed because it left silhouettes jagged.
- **Fires.** The light of several fires is that of the strongest and never the sum. By day they only glow; at night they
  also shape the faces that look at them, which the scene shader tints orange (`ShadingConfig::fire_tint`). The ground is not tinted, since
  it already has its patch, and pose sheets only a little (`fire_heat_sheet`), because the floating flame always goes with
  the player. The bolts of the storm are the cold lamps.
- **Windows and doors.** Their light is drawn on a target of its own and blurred with the scene, so that a pane out of focus
  is as soft as its wall. Sparks and other emissives go straight onto the screen. Without the glow material or the depth map,
  `hide_behind_scene` hides glows by their corners.
- **Menus.** `BlurFade::DEFAULT` blurs the world behind any open menu.

## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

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

They compile the shaders with the game's own GLSL inside and play whole scenes of `lib/scenes/` with `app::run_scene`, each read as a `SceneFile` (player,
shop, smithy, backpack, minimap, editor, space): they walk the frame loop, the UI and the menus with real GL, and that is what
raises the coverage of `game/`, `ui/`, `maker/` and `space/`. To cover a new screen, add its scene to the list of
`gpu_check.test.rs`.
