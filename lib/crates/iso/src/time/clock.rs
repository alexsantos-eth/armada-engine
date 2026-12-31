pub use iso_engine_core::simulation::TICKS_PER_SECOND;

pub const TICKS_PER_DAY: u64 = 20 * 60 * TICKS_PER_SECOND;
pub const TICKS_PER_HOUR: u64 = TICKS_PER_DAY / 24;
pub const WORLD_START_TICK: u64 = 6 * TICKS_PER_HOUR;

/// Quarter hours (250 ticks) from midnight at which the real day starts counting: the dawn.
const DAWN_QUARTERS: u64 = 24;
/// Quarter hours each phase lasts, from the dawn: the night is half of what the clock face shows.
const REAL_QUARTERS: [u64; 7] = [11, 11, 23, 11, 11, 11, 18];
/// Quarter hours each phase spans on the clock face, from the dawn.
const FACE_QUARTERS: [u64; 7] = [8, 8, 20, 8, 8, 8, 36];
/// Ticks in a quarter hour.
const QUARTER: u64 = TICKS_PER_DAY / 96;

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
    let since = (tick + TICKS_PER_DAY - DAWN_QUARTERS * QUARTER) % TICKS_PER_DAY;
    let days = (tick + TICKS_PER_DAY - DAWN_QUARTERS * QUARTER) / TICKS_PER_DAY;
    let mut start = 0;
    for (index, quarters) in REAL_QUARTERS.iter().enumerate() {
        let end = start + quarters * QUARTER;
        if since < end {
            return Sky {
                shift: days * 7 + index as u64,
                to_change: end - since,
            };
        }
        start = end;
    }
    Sky::default()
}

/// The minute of the day the clock face shows at `tick`: real phases stretched to their face hours.
pub fn face_minute(tick: u64) -> u64 {
    let since = (tick + TICKS_PER_DAY - DAWN_QUARTERS * QUARTER) % TICKS_PER_DAY;
    let (mut real, mut face) = (0, 0);
    for (quarters, shown) in REAL_QUARTERS.iter().zip(FACE_QUARTERS) {
        let end = real + quarters * QUARTER;
        if since < end {
            let into = (since - real) * shown * 15 / (quarters * QUARTER);
            return (DAWN_QUARTERS * 15 + face * 15 + into) % (24 * 60);
        }
        real = end;
        face += shown;
    }
    0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldClock {
    pub tick: u64,
}

impl Default for WorldClock {
    fn default() -> Self {
        Self {
            tick: WORLD_START_TICK,
        }
    }
}

impl WorldClock {
    pub fn new(tick: u64) -> Self {
        Self { tick }
    }

    /// Advance atomically; overflow leaves the clock unchanged.
    pub fn advance(&mut self, ticks: u64) -> Result<u64, ClockOverflow> {
        self.tick = self.tick.checked_add(ticks).ok_or(ClockOverflow)?;
        Ok(self.tick)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClockOverflow;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClockTime {
    pub day: u64,
    pub hour: u8,
    pub minute: u8,
}

pub fn clock_time(tick: u64) -> ClockTime {
    let minutes = face_minute(tick);
    ClockTime {
        day: tick / TICKS_PER_DAY,
        hour: (minutes / 60) as u8,
        minute: (minutes % 60) as u8,
    }
}

pub fn format_clock_time(time: ClockTime) -> String {
    format!("{:02}:{:02}", time.hour, time.minute)
}

#[cfg(test)]
#[path = "clock.test.rs"]
mod tests;
