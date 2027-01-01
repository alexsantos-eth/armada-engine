use crate::time::DAY_CYCLE;
use iso_engine_core::lighting::{PhaseLight, ShadowProjection};

/// An authored phase that can be selected for a shadow bake.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BakePhase {
    Dawn,
    Morning,
    Day,
    Afternoon,
    Sunset,
    Dusk,
    Night,
}

/// The phase that rules the game clock at `tick`: the atmosphere follows the game's own 24-hour cycle.
pub fn phase_at(tick: u64) -> BakePhase {
    DAY_CYCLE.phase_at(tick)
}

impl BakePhase {
    /// The Spanish label the client presents for this phase.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Dawn => "AMANECER",
            Self::Morning => "MAÑANA",
            Self::Day => "DIA",
            Self::Afternoon => "TARDE",
            Self::Sunset => "ATARDECER",
            Self::Dusk => "ANOCHECER",
            Self::Night => "NOCHE",
        }
    }

    /// The light configuration baked for this phase.
    pub const fn light(self) -> PhaseLight {
        match self {
            Self::Dawn => DAWN,
            Self::Morning => MORNING,
            Self::Day => DAY,
            Self::Afternoon => AFTERNOON,
            Self::Sunset => SUNSET,
            Self::Dusk => DUSK,
            Self::Night => NIGHT,
        }
    }
}

/// Sunrise: the sun low in the east, so shadows run long and almost straight along world `−x`.
pub const DAWN: PhaseLight = PhaseLight {
    shadow: ShadowProjection {
        dir_x: -0.92,
        dir_y: 0.391_918_358_845_308_46,
        stretch: 1.54,
        alpha: 0.34,
    },
    shadow_strength: 0.85,
};

/// Morning: the sun climbing in the east, shadows shorter than dawn's and still leaning west.
pub const MORNING: PhaseLight = PhaseLight {
    shadow: ShadowProjection {
        dir_x: -0.6,
        dir_y: 0.8,
        stretch: 1.15,
        alpha: 0.34,
    },
    shadow_strength: 0.95,
};

/// Midday: light from the upper right, short shadows at full strength.
pub const DAY: PhaseLight = PhaseLight {
    shadow: ShadowProjection {
        dir_x: -0.25,
        dir_y: 0.968_245_836_551_854_5,
        stretch: 0.8,
        alpha: 0.34,
    },
    shadow_strength: 1.0,
};

/// Afternoon: the sun sinking towards the south, shadows lengthening again.
pub const AFTERNOON: PhaseLight = PhaseLight {
    shadow: ShadowProjection {
        dir_x: 0.55,
        dir_y: 0.835_164_654_424_503_3,
        stretch: 1.15,
        alpha: 0.34,
    },
    shadow_strength: 0.95,
};

/// Sunset: the sun low in the south, shadows as long as dawn's and turned a quarter.
pub const SUNSET: PhaseLight = PhaseLight {
    shadow: ShadowProjection {
        dir_x: 0.936_749_699_759_759_8,
        dir_y: -0.35,
        stretch: 1.54,
        alpha: 0.34,
    },
    shadow_strength: 0.85,
};

/// Dusk: the blue hour, the sun gone and the sky still lit, shadows soft and fading.
pub const DUSK: PhaseLight = PhaseLight {
    shadow: ShadowProjection {
        dir_x: 0.8,
        dir_y: 0.6,
        stretch: 1.05,
        alpha: 0.26,
    },
    shadow_strength: 0.7,
};

/// Night: a dim moon, its shadows soft and faint but the same ambient kind as the day's.
pub const NIGHT: PhaseLight = PhaseLight {
    shadow: ShadowProjection {
        dir_x: 0.6,
        dir_y: 0.8,
        stretch: 0.6,
        alpha: 0.2,
    },
    shadow_strength: 0.7,
};

#[cfg(test)]
#[path = "phases.test.rs"]
mod tests;
