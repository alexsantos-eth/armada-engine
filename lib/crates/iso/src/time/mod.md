# Time

This domain defines the game's logical clock and its time conversions. It offers a stable view of the passing of time without depending on system clocks or on the update rate.

Units and conversion limits must be explicit so that real time, ticks and simulation phases do not mix. Shared time rules are gathered here.

It does not read the current time or schedule platform events. Clients feed the logical clock with the time they observe.

**Engine.** The cycle of the day, the clock of the world and the dial are mechanisms of the isometric engine, `iso_engine_core::time` ([mod.md](../../../../../engine/crates/iso-engine-core/src/time/mod.md)). Here are only Armada's seven phases and their lengths, and this module re-exports what the game uses.

## Public API

### `clock.rs`

- [`DAY_CYCLE`](clock.rs) — Armada's day, a `DayCycle<BakePhase>` of seven phases from the dawn, which starts at six. It answers which phase rules, the time on the clock and the hours of each phase: `at`, `phase_at`, `clock_time`, `minutes_of`, `phase_at_turn`.
- [`sky_at`](clock.rs) — The phase changes passed by `tick` and the ticks left until the next one (`Sky`), for the hordes.
- [`clock_time`](clock.rs) — The day and the hour the clock face shows at `tick` (`ClockTime`), which is written out as `HH:MM`.
- [`TICKS_PER_DAY`](clock.rs), [`TICKS_PER_HOUR`](clock.rs) — Ticks in a game day (24,000) and in a twenty-fourth of it.
- `WorldClock`, `ClockOverflow`, `WORLD_START_TICK`, `TICKS_PER_SECOND` — The engine's, re-exported.

The length of each phase is in quarters of an hour of the real day (250 ticks) and in hours of the clock face. The night takes nine hours of the face, from 21:00 to 6:00, but passes in half of that (18 quarters); its time is shared out among the other phases.

| Phase | Quarters | Hours of the face |
| --- | ---: | --- |
| Dawn | 11 | 6–8 |
| Morning | 11 | 8–10 |
| Day | 23 | 10–15 |
| Afternoon | 11 | 15–17 |
| Sunset | 11 | 17–19 |
| Dusk | 11 | 19–21 |
| Night | 18 | 21–6 |

### `dial.rs`

The day dial: where the hour falls on a dial (noon at the top, midnight at the bottom, dawn on the left) and which phase rules there.

- [`DayDial`](dial.rs) — The engine's dial with Armada's phases: the hour (minutes since midnight) and the phase.
- [`dial_at`](dial.rs) — The dial at `tick`; when a scene forces another phase, it sits in the middle of that phase.
- [`sun_up`](dial.rs) — Whether the sun is the body in the sky; from dusk on it is the moon.
- [`PHASES`](dial.rs) — Every phase in the order the day runs through them, from the dawn.
- `dial_direction` — The engine's, re-exported: the offset from the middle of the dial of the body at a turn of the day.
