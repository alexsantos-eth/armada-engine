/// One thing done with the fingers that the game teaches by showing where to touch.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Lesson {
    /// Drag the stick to walk.
    Walk,
    /// Push it to its rim to run.
    Run,
    /// Tap with another finger while walking to jump.
    Jump,
    /// Press the button that builds what is being placed.
    Place,
    /// Press the button over something of theirs that opens its levels.
    Owned,
    /// Rest the finger beside a merchant to open their shop.
    Trade,
    /// Rest the finger beside something to gather it.
    Harvest,
    /// Tap twice while walking to jump again in the air.
    AirJump,
    /// Drag and pinch with two fingers to look around.
    Look,
    /// Press the compass to show the map.
    Map,
    /// Press the clock to show the time.
    Clock,
    /// Press the backpack to open it.
    Pack,
    /// Press the tab of the backpack where things are built.
    Builds,
}

/// Every lesson, the first to be taught first.
pub const LESSONS: [Lesson; 13] = [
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
];

impl Lesson {
    /// The key of its text: `guide.touch.<key>`.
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
