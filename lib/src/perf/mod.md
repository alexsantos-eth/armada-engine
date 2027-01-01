# Perf

This client domain gathers a window of frame metrics and produces performance reports. It provides a small, isolated layer to watch the cost of running without polluting the simulation logic.

Metrics must be read-only and not affect the game's rules. Names, units and sampling windows must stay stable so that comparisons are useful.

It applies no optimisations automatically and decides no budgets of the domain. It only watches and reports performance data.


## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `frame_log.rs`

#### Functions and methods

- [`cpu_ms`](frame_log.rs) — What this loop spent on the CPU (the simulation includes `stream_ms` and `bake_ms`). The rest of `frame_ms` went to the GPU or to waiting.
  - Signature: `pub fn cpu_ms(&self) -> f64 {`

- [`new`](frame_log.rs) — Builds a new instance with the initial values given by the parameters.
  - Signature: `pub fn new(capacity: usize) -> Self {`

- [`push`](frame_log.rs) — Adds the received value to the collection or sequence.
  - Signature: `pub fn push(&mut self, sample: FrameSample) {`

- [`len`](frame_log.rs) — How many elements the log holds.
  - Signature: `pub fn len(&self) -> usize {`

- [`is_empty`](frame_log.rs) — Whether the log holds no elements.
  - Signature: `pub fn is_empty(&self) -> bool {`

- [`fps`](frame_log.rs) — The window's frames over their own duration: the rate the window implies, instead of the reciprocal of a single frame. A hitch hardly moves it; it is what the HUD shows.
  - Signature: `pub fn fps(&self) -> f64 {`

- [`span_seconds`](frame_log.rs) — Seconds the window covers, taken from the frames themselves rather than a clock.
  - Signature: `pub fn span_seconds(&self) -> f64 {`

- [`worst`](frame_log.rs) — The frame that took longest, which is the one a stutter is made of.
  - Signature: `pub fn worst(&self) -> FrameSample {`

- [`dropped`](frame_log.rs) — Frames that missed two display refreshes, whoever made them wait: the browser included.
  - Signature: `pub fn dropped(&self) -> usize {`
- [`cpu_dropped`](frame_log.rs) — Frames this loop dropped on its own: the frame was long and this loop's CPU spent a whole refresh on it.
  - Signature: `pub fn cpu_dropped(&self) -> usize {`

- [`frame_ms`](frame_log.rs) — `(p50, p95, max)` of whole frames, in milliseconds.
  - Signature: `pub fn frame_ms(&self) -> (f64, f64, f64) {`

- [`cpu_ms`](frame_log.rs) — `(p50, p95, max)` of this loop's own CPU time, in milliseconds.
  - Signature: `pub fn cpu_ms(&self) -> (f64, f64, f64) {`

- [`summary`](frame_log.rs) — The whole report, as lines to print. It includes the breakdown `stream` (chunk generation: terrain, entities, roads, archive and unloading) and `bake` (shadow baking and upload to the atlas), on average and in the worst frame.
  - Signature: `pub fn summary(&self) -> String {`

#### Constants

- [`WINDOW_FRAMES`](frame_log.rs) — Frames kept in the window: five seconds at 60 fps.
  - Declaration: `pub const WINDOW_FRAMES: usize = 300;`

- [`DROPPED_FRAME_MS`](frame_log.rs) — Two refreshes of a 60 Hz display. A frame over this dropped one, which is what reads as a stutter.
  - Declaration: `pub const DROPPED_FRAME_MS: f64 = 33.4;`
- [`CPU_DROPPED_MS`](frame_log.rs) — A 60 Hz refresh spent whole on the loop's own CPU. Beyond it, the frame is the loop's fault even if it is waiting.
  - Declaration: `pub const CPU_DROPPED_MS: f64 = 16.7;`


## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `frame_log.rs`

#### Internal functions

- [`default`](frame_log.rs) — `Default`: the empty frame log with its fields at zero.
  - Signature: `fn default() -> Self {`

- [`percentile`](frame_log.rs) — Value at `fraction` of the way through `values` once sorted, nearest rank.
  - Signature: `fn percentile(sorted: &[f64], fraction: f64) -> f64 {`

- [`sorted`](frame_log.rs) — A sorted copy of the extract `of` for statistics (p50/p95/…).
  - Signature: `fn sorted(&self, of: impl Fn(&FrameSample) -> f64) -> Vec<f64> {`

- [`mean`](frame_log.rs) — Mean of the extract `of` over the window's samples.
  - Signature: `fn mean(&self, of: impl Fn(&FrameSample) -> f64) -> f64 {`
