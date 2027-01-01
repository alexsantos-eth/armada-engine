# Wind

This domain models the push of the wind on what sways: the horizontal displacement of the tip of a sprite with `sway` (today, the crown of a tree), as a pure function of real time, of the sprite's parameters (`cut`, `amplitude`, `period` of its blueprint) and of the strength of the wind over its column. It is view state, like the camera: it runs in real time, not in ticks, and is never saved nor affects the world.

The sway parameters live in the content (`entities.json`, `asset.sway`); the strength per region, in the biome (`windStrength` in `biomes.json`); each instance's phase comes from a hash of its id, so two neighbouring trees do not sway in unison and a tree always sways the same way when shown. The client decides how it applies the displacement (today: the crown is drawn skewed around the cut; the trunk does not move).

It knows no textures, sprites or Macroquad: the client turns the displacement into drawing geometry.

## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `sway.rs`

#### Functions

- [`sway_phase`](sway.rs) — Phase (radians, in `[0, 2π)`) of the entity with this instance `id`: a hash of it (`derive_seed(0, "sway@{id}")`), so neighbours do not sway in unison and the instance always sways the same way when shown.
  - Signature: `pub fn sway_phase(id: &str) -> f64 {`

- [`sway_offset`](sway.rs) — Horizontal displacement of the sprite's tip (world pixels, positive to the right) at the instant `time_ms`: a main wave of `sway.period` plus [`SWAY_GUST_WEIGHT`](sway.rs) of another wave [`SWAY_GUST_RATE`](sway.rs) times faster, shifted by `phase` ([`sway_phase`](sway.rs)), never beyond `sway.amplitude × strength`.
  - Signature: `pub fn sway_offset(sway: &EntitySway, phase: f64, time_ms: f64, strength: f64) -> f64 {`

#### Constants

- [`DEFAULT_WIND_STRENGTH`](sway.rs) — Strength of the wind when nothing else says (no biomes content loaded).
  - Declaration: `pub const DEFAULT_WIND_STRENGTH: f64 = 1.5;`

- [`SWAY_GUST_WEIGHT`](sway.rs) — Weight of the second, faster wave in [`sway_offset`]: what keeps a sway from ticking like a metronome.
  - Declaration: `pub const SWAY_GUST_WEIGHT: f64 = 0.3;`

- [`SWAY_GUST_RATE`](sway.rs) — How much faster the second wave of [`sway_offset`] is than the first.
  - Declaration: `pub const SWAY_GUST_RATE: f64 = 2.3;`
