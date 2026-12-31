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

/// The lessons a player has already learnt.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(from = "Vec<Lesson>", into = "Vec<Lesson>")]
pub struct Lessons(u16);

impl Lessons {
    /// The lessons of who has learnt none.
    pub const NONE: Self = Self(0);
    /// The lessons of who has learnt them all.
    pub const ALL: Self = Self((1 << LESSONS.len()) - 1);

    /// Whether `lesson` is among them.
    pub const fn knows(self, lesson: Lesson) -> bool {
        self.0 & (1 << lesson as u16) != 0
    }

    /// Adds `lesson`; tells whether it was new.
    pub const fn learn(&mut self, lesson: Lesson) -> bool {
        let new = !self.knows(lesson);
        self.0 |= 1 << lesson as u16;
        new
    }

    /// The same without `lesson`, to be taught again.
    pub const fn without(self, lesson: Lesson) -> Self {
        Self(self.0 & !(1 << lesson as u16))
    }

    /// The first one left to learn among those that can be taught now.
    pub fn next(self, teachable: impl Fn(Lesson) -> bool) -> Option<Lesson> {
        LESSONS
            .into_iter()
            .find(|lesson| !self.knows(*lesson) && teachable(*lesson))
    }
}

impl From<Vec<Lesson>> for Lessons {
    fn from(learnt: Vec<Lesson>) -> Self {
        let mut lessons = Self::NONE;
        for lesson in learnt {
            lessons.learn(lesson);
        }
        lessons
    }
}

impl From<Lessons> for Vec<Lesson> {
    fn from(lessons: Lessons) -> Self {
        LESSONS
            .into_iter()
            .filter(|lesson| lessons.knows(*lesson))
            .collect()
    }
}

#[cfg(test)]
#[path = "lessons.test.rs"]
mod tests;
