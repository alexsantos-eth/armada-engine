# Simulation

This domain implements the fixed-step accumulator that separates the deterministic simulation from the render rate. It defines how elapsed time turns into game steps and into safe interpolation for drawing.

The logic must guard against time jumps, keep explicit accumulation limits and not depend on a platform clock. Whoever uses it provides the measured time and runs the resulting steps.

It does not update the scene or read the real clock by itself. It is a coordination tool for simulation systems.


## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `stepper.rs`

#### Functions and methods

- [`new`](stepper.rs) — Builds a new instance with the initial values given by the parameters.
  - Signature: `pub fn new(options: StepperOptions) -> Result<Self, InvalidStepperOptions> {`

- [`consume_frame`](stepper.rs) — Accumulates `elapsed_ms` and returns how many ticks the loop must run now.
  - Signature: `pub fn consume_frame(&mut self, elapsed_ms: f64) -> u64 {`
- [`consume_frame_early`](stepper.rs) — Like `consume_frame`, but when the frame does not complete a tick it takes one by borrowing the rest; the borrowed time is paid back with the following frames (the accumulator goes negative and `interpolation_alpha` is 0). The game uses it on the frame of a jump so that the take-off does not wait for the next tick.
  - Signature: `pub fn consume_frame_early(&mut self, elapsed_ms: f64) -> u64 {`

- [`interpolation_alpha`](stepper.rs) — How far into the current tick the frame is, from 0 to 1 (0 while a borrowed tick is repaid).
  - Signature: `pub fn interpolation_alpha(&self) -> f64 {`

- [`set_time_scale`](stepper.rs) — Sets the time scale (`1.0` = real time); `InvalidStepperOptions` when it is not finite or positive.
  - Signature: `pub fn set_time_scale(&mut self, scale: f64) -> Result<(), InvalidStepperOptions> {`

#### Constants

- [`STEP_MS`](stepper.rs) — How long a fixed simulation step lasts, in milliseconds.
  - Declaration: `pub const STEP_MS: f64 = 1000.0 / TICKS_PER_SECOND as f64;`

- [`DEFAULT_MAX_FRAME_MS`](stepper.rs) — The longest frame the accumulator accepts before clamping it.
  - Declaration: `pub const DEFAULT_MAX_FRAME_MS: f64 = 250.0;`


## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `stepper.rs`

#### Internal functions

- [`default`](stepper.rs) — `Default`: the default stepper (`max_frame_ms` of 250, no scaling).
  - Signature: `fn default() -> Self {`

- [`default`](stepper.rs) — `Default`: the default stepper (`max_frame_ms` of 250, no scaling).
  - Signature: `fn default() -> Self {`
