use crate::lighting::{
    AFTERNOON_START_HOUR, BakePhase, DAWN_START_HOUR, DAY_START_HOUR, DUSK_START_HOUR,
    MORNING_START_HOUR, NIGHT_START_HOUR, SUNSET_START_HOUR, phase_at,
};

use super::clock::{TICKS_PER_DAY, TICKS_PER_HOUR, face_minute};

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

/// The hours a phase spans, from its first hour to the first of the next.
pub const fn phase_hours(phase: BakePhase) -> (u64, u64) {
    match phase {
        BakePhase::Dawn => (DAWN_START_HOUR, MORNING_START_HOUR),
        BakePhase::Morning => (MORNING_START_HOUR, DAY_START_HOUR),
        BakePhase::Day => (DAY_START_HOUR, AFTERNOON_START_HOUR),
        BakePhase::Afternoon => (AFTERNOON_START_HOUR, SUNSET_START_HOUR),
        BakePhase::Sunset => (SUNSET_START_HOUR, DUSK_START_HOUR),
        BakePhase::Dusk => (DUSK_START_HOUR, NIGHT_START_HOUR),
        BakePhase::Night => (NIGHT_START_HOUR, 24 + DAWN_START_HOUR),
    }
}

/// Where the dial points: the minute of the day and the phase that rules it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayDial {
    pub phase: BakePhase,
    /// Minutes since midnight, 0 to 1439.
    pub minutes: u32,
}

impl DayDial {
    /// The dial for the clock at `tick` with `phase` ruling.
    pub fn at(tick: u64, phase: BakePhase) -> Self {
        let minutes = if phase_at(tick) == phase {
            face_minute(tick)
        } else {
            let (from, to) = phase_hours(phase);
            (from + to) * 30 % (24 * 60)
        };
        Self {
            phase,
            minutes: minutes as u32,
        }
    }

    /// How far round the day the dial is, from 0 (midnight) to just under 1.
    pub fn turn(self) -> f32 {
        self.minutes as f32 / (24.0 * 60.0)
    }

    /// Whether the sun is the body in the sky; from dusk on it is the moon.
    pub fn sun_up(self) -> bool {
        !matches!(self.phase, BakePhase::Dusk | BakePhase::Night)
    }

    /// The hour and the minute for the label.
    pub fn hour_minute(self) -> (u32, u32) {
        (self.minutes / 60, self.minutes % 60)
    }
}

/// The unit offset from the middle of the dial (x right, y down) of the body at `turn`: noon on top.
pub fn body_direction(turn: f32) -> (f32, f32) {
    let angle = (turn - 0.5) * std::f32::consts::TAU;
    (angle.sin(), -angle.cos())
}

/// The phase that rules at `turn` of the day.
pub fn phase_at_turn(turn: f32) -> BakePhase {
    let hour = (turn.rem_euclid(1.0) * 24.0) as u64;
    match hour.min(23) {
        DAWN_START_HOUR..MORNING_START_HOUR => BakePhase::Dawn,
        MORNING_START_HOUR..DAY_START_HOUR => BakePhase::Morning,
        DAY_START_HOUR..AFTERNOON_START_HOUR => BakePhase::Day,
        AFTERNOON_START_HOUR..SUNSET_START_HOUR => BakePhase::Afternoon,
        SUNSET_START_HOUR..DUSK_START_HOUR => BakePhase::Sunset,
        DUSK_START_HOUR..NIGHT_START_HOUR => BakePhase::Dusk,
        _ => BakePhase::Night,
    }
}

/// The turn (0 to 1) of the first hour of `phase`.
pub fn phase_start_turn(phase: BakePhase) -> f32 {
    (phase_hours(phase).0 * TICKS_PER_HOUR) as f32 / TICKS_PER_DAY as f32
}

#[cfg(test)]
#[path = "dial.test.rs"]
mod tests;
