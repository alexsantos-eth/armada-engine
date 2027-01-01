use super::clock::DAY_CYCLE;
use crate::lighting::BakePhase;

pub use iso_engine_core::time::dial_direction;

/// Every phase in the order the day runs through them, from the dawn.
pub const PHASES: [BakePhase; 7] = [
    BakePhase::Dawn,
    BakePhase::Morning,
    BakePhase::Day,
    BakePhase::Afternoon,
    BakePhase::Sunset,
    BakePhase::Dusk,
    BakePhase::Night,
];

/// Where the dial points: the minute of the day and the phase that rules it.
pub type DayDial = iso_engine_core::time::DayDial<BakePhase>;

/// The dial for the clock at `tick` with `phase` ruling.
pub fn dial_at(tick: u64, phase: BakePhase) -> DayDial {
    DayDial::at(&DAY_CYCLE, tick, phase)
}

/// Whether the sun is the body in the sky; from dusk on it is the moon.
pub fn sun_up(phase: BakePhase) -> bool {
    !matches!(phase, BakePhase::Dusk | BakePhase::Night)
}

#[cfg(test)]
#[path = "dial.test.rs"]
mod tests;
