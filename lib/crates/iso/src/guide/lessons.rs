use iso_engine_core::guide;

/// One of the controls the game teaches by showing where to touch or what to press.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Lesson {
    /// Walk.
    Walk,
    /// Run.
    Run,
    /// Jump.
    Jump,
    /// Build what is being placed.
    Place,
    /// Open the levels of something of theirs.
    Owned,
    /// Open the shop of a merchant.
    Trade,
    /// Gather something.
    Harvest,
    /// Jump again in the air.
    AirJump,
    /// Look around and zoom.
    Look,
    /// Show the map.
    Map,
    /// Show the time.
    Clock,
    /// Open the backpack.
    Pack,
    /// Open the tab of the backpack where things are built.
    Builds,
    /// Pick an upgrade when a level is gained: explained in the dialog itself.
    Upgrades,
}

/// Every lesson, the first to be taught first.
pub const LESSONS: [Lesson; 14] = [
    Lesson::Walk,
    Lesson::Run,
    Lesson::Jump,
    Lesson::Place,
    Lesson::Owned,
    Lesson::Trade,
    Lesson::Harvest,
    Lesson::AirJump,
    Lesson::Look,
    Lesson::Map,
    Lesson::Clock,
    Lesson::Pack,
    Lesson::Builds,
    Lesson::Upgrades,
];

impl Lesson {
    /// The key of its text: `guide.touch.<key>` with the fingers, `guide.keys.<key>` with a keyboard.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Walk => "walk",
            Self::Run => "run",
            Self::Jump => "jump",
            Self::Place => "place",
            Self::Owned => "owned",
            Self::Trade => "trade",
            Self::Harvest => "harvest",
            Self::AirJump => "air_jump",
            Self::Look => "look",
            Self::Map => "map",
            Self::Clock => "clock",
            Self::Pack => "pack",
            Self::Builds => "builds",
            Self::Upgrades => "upgrades",
        }
    }
}

impl guide::Lesson for Lesson {
    const ALL: &'static [Self] = &LESSONS;

    fn practice_ms(self) -> f64 {
        match self {
            Self::Walk => 700.0,
            Self::Run => 500.0,
            Self::Look => 300.0,
            _ => 0.0,
        }
    }
}

/// The lessons a player has already learnt.
pub type Lessons = guide::Lessons<Lesson>;

#[cfg(test)]
#[path = "lessons.test.rs"]
mod tests;
