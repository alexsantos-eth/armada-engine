# Lighting

This domain computes light, time phases, lit faces, and the receiving and casting of shadows as pure data. Its results give consistent lighting without depending on textures, shaders or GPU resources.

The algorithms must be deterministic, verifiable and state their spatial inputs explicitly. Visual quality settings that depend on the backend must not leak into these structures.

It creates no render targets and issues no draw commands. The presentation client turns the results into atlases, masks and materials.


**Engine.** The shadow bake, the faces, the received shadow, the volume of the entities, the shadows of the fires and the type of a phase's light (`PhaseLight`) live in the isometric engine, `iso_engine_core::lighting` ([mod.md](../../../../../engine/crates/iso-engine-core/src/lighting/mod.md)), and this module re-exports them: the game uses them as before, as `iso::lighting`. Only what belongs to Armada stays here.

## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `phases.rs`

#### Functions and methods

- [`phase_at`](phases.rs) — The phase that rules the game's clock at `tick`, read from `iso::time::DAY_CYCLE`, where the length of each phase lives.
  - Signature: `pub fn phase_at(tick: u64) -> BakePhase {`

- [`label`](phases.rs) — The Spanish label the client presents for this phase.
  - Signature: `pub const fn label(self) -> &'static str {`

- [`light`](phases.rs) — The light configuration baked for this phase.
  - Signature: `pub const fn light(self) -> PhaseLight {`

#### Types

- [`BakePhase`](phases.rs) — An authored phase that can be selected for a shadow bake.
  - Declaration: `pub enum BakePhase { Dawn, Morning, Day, Afternoon, Sunset, Dusk, Night }`

#### Constants

- [`DAWN`](phases.rs) — Sunrise: the sun low in the east, so shadows run long and almost straight along world `−x`.
  - Declaration: `pub const DAWN: PhaseLight = PhaseLight {`

- [`DAY`](phases.rs) — Midday: light from the upper right, short shadows at full strength.
  - Declaration: `pub const DAY: PhaseLight = PhaseLight {`

- [`SUNSET`](phases.rs) — Sunset: the sun low in the south, shadows as long as dawn's and turned a quarter.
  - Declaration: `pub const SUNSET: PhaseLight = PhaseLight {`

- [`NIGHT`](phases.rs) — Night: a dim moon, its shadows soft and faint but the same ambient kind as the day's.
  - Declaration: `pub const NIGHT: PhaseLight = PhaseLight {`

- [`MORNING`](phases.rs) — Morning: the sun climbing in the east, shadows shorter than dawn's and still leaning west.
  - Declaration: `pub const MORNING: PhaseLight = PhaseLight;`
- [`AFTERNOON`](phases.rs) — Afternoon: the sun sinking towards the south, shadows lengthening again.
  - Declaration: `pub const AFTERNOON: PhaseLight = PhaseLight;`
- [`DUSK`](phases.rs) — Dusk: the blue hour, the sun gone and the sky still lit, shadows soft and fading.
  - Declaration: `pub const DUSK: PhaseLight = PhaseLight;`
