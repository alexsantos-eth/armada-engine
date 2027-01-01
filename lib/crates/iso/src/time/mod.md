# Time

This domain defines the game's logical clock and its time conversions. It offers a stable view of the passing of time without depending on system clocks or on the update rate.

Units and conversion limits must be explicit so that real time, ticks and simulation phases do not mix. Shared time rules are gathered here.

It does not read the current time or schedule platform events. Clients feed the logical clock with the time they observe.


## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `clock.rs`

#### Functions and methods

- [`new`](clock.rs) — Builds a new instance with the initial values given by the parameters.
  - Signature: `pub fn new(tick: u64) -> Self {`

- [`advance`](clock.rs) — Advance atomically; overflow leaves the clock unchanged.
  - Signature: `pub fn advance(&mut self, ticks: u64) -> Result<u64, ClockOverflow> {`

- [`sky_at`](clock.rs) — The phase changes passed by `tick` and the ticks left until the next one.
  - Signature: `pub fn sky_at(tick: u64) -> Sky {`

- [`face_minute`](clock.rs) — The minute of the day the dial shows: the night lasts half as long in real time (4 h 30), and its time is shared out between the other phases, which the dial shows with their usual hours.
  - Signature: `pub fn face_minute(tick: u64) -> u64 {`

- [`clock_time`](clock.rs) — The time of day (`ClockTime`) at `tick`.
  - Signature: `pub fn clock_time(tick: u64) -> ClockTime {`

- [`format_clock_time`](clock.rs) — Formats `time` as `HH:MM` (24 h).
  - Signature: `pub fn format_clock_time(time: ClockTime) -> String {`

#### Constants

- [`TICKS_PER_SECOND`](clock.rs) — Ticks per second of the logical clock (20): it is the rate of the engine's fixed step, re-exported.
  - Declaration: `pub use iso_engine_core::simulation::TICKS_PER_SECOND;`

- [`TICKS_PER_DAY`](clock.rs) — How many logical ticks make up a game day.
  - Declaration: `pub const TICKS_PER_DAY: u64 = 20 * 60 * TICKS_PER_SECOND;`

- [`TICKS_PER_HOUR`](clock.rs) — How many logical ticks make up a game hour.
  - Declaration: `pub const TICKS_PER_HOUR: u64 = TICKS_PER_DAY / 24;`

- [`WORLD_START_TICK`](clock.rs) — The logical tick a new world starts from.
  - Declaration: `pub const WORLD_START_TICK: u64 = 6 * TICKS_PER_HOUR;`


### `dial.rs`

The day dial: where the hour falls on a dial (noon at the top, midnight at the bottom, dawn on the left) and which phase rules there.

- [`DayDial`](dial.rs) — The hour (minutes since midnight) and the current phase; `at(tick, phase)` reads the clock and, when a scene forces another phase, sits in the middle of that phase.
- [`PHASES`](dial.rs) — Every phase in the order the day runs through them, from the dawn.
- [`phase_hours`](dial.rs), [`phase_start_turn`](dial.rs), [`phase_at_turn`](dial.rs) — The hours of a phase, where it starts on the dial and which phase rules at a point of it.
- [`body_direction`](dial.rs) — The unit offset from the middle of the dial (x right, y down) of the body at `turn`: noon on top.

#### Functions and methods

- [`DayDial::at`](dial.rs) — The dial for the clock at `tick` with `phase` ruling.
  - Signature: `pub fn at(tick: u64, phase: BakePhase) -> Self {`
- [`DayDial::turn`](dial.rs) — How far round the day the dial is, from 0 (midnight) to just under 1.
  - Signature: `pub fn turn(self) -> f32 {`
- [`DayDial::sun_up`](dial.rs) — Whether the sun is the body in the sky; from dusk on it is the moon.
  - Signature: `pub fn sun_up(self) -> bool {`
- [`DayDial::hour_minute`](dial.rs) — The hour and the minute for the label.
  - Signature: `pub fn hour_minute(self) -> (u32, u32) {`

## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `clock.rs`

#### Internal functions

- [`default`](clock.rs) — `Default`: the clock starts at `WORLD_START_TICK`.
  - Signature: `fn default() -> Self {`
