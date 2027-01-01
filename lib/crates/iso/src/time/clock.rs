use iso_engine_core::time::{DayCycle, DayPhase};

use crate::lighting::BakePhase;

pub use iso_engine_core::simulation::TICKS_PER_SECOND;
pub use iso_engine_core::time::{ClockOverflow, ClockTime, WORLD_START_TICK, WorldClock};

/// Ticks in a game day: twenty minutes.
pub const TICKS_PER_DAY: u64 = 20 * 60 * TICKS_PER_SECOND;
/// Ticks in a twenty-fourth of a day; the face of the clock runs at its own pace.
pub const TICKS_PER_HOUR: u64 = TICKS_PER_DAY / 24;

/// A phase that lasts `quarters` of 250 ticks and takes `hours` on the face of the clock.
const fn phase(phase: BakePhase, quarters: u64, hours: u64) -> DayPhase<BakePhase> {
    DayPhase {
        phase,
        ticks: quarters * (TICKS_PER_DAY / 96),
        minutes: hours * 60,
    }
}

/// Every phase from the dawn: the night lasts half of what the clock face shows.
const DAY_PHASES: [DayPhase<BakePhase>; 7] = [
    phase(BakePhase::Dawn, 11, 2),
    phase(BakePhase::Morning, 11, 2),
    phase(BakePhase::Day, 23, 5),
    phase(BakePhase::Afternoon, 11, 2),
    phase(BakePhase::Sunset, 11, 2),
    phase(BakePhase::Dusk, 11, 2),
    phase(BakePhase::Night, 18, 9),
];

/// Armada's day: its dawn is at six and every world starts with it.
pub const DAY_CYCLE: DayCycle<'static, BakePhase> =
    match DayCycle::new(&DAY_PHASES, WORLD_START_TICK, 6 * 60) {
        Ok(cycle) => cycle,
        Err(_) => panic!("the phases make a day"),
    };

/// Where the clock stands among the phases, for what happens at their change.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sky {
    /// How many phase changes the world has gone through.
    pub shift: u64,
    /// Ticks left until the next phase change.
    pub to_change: u64,
}

/// The phase changes passed by `tick` and the ticks left until the next one.
pub fn sky_at(tick: u64) -> Sky {
    let now = DAY_CYCLE.at(tick);
    Sky {
        shift: now.changes,
        to_change: now.to_change,
    }
}

/// The day and the hour the clock face shows at `tick`.
pub fn clock_time(tick: u64) -> ClockTime {
    DAY_CYCLE.clock_time(tick)
}

#[cfg(test)]
#[path = "clock.test.rs"]
mod tests;
