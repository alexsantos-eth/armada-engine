use super::lessons::Lessons;

/// Ticks after which the first raid comes however far the player has got.
pub const GUIDE_WAITS: u32 = 20 * 60 * 6;

/// What the player is told to do next, from landing to their first raid.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum GuideStep {
    /// Look at the ship and choose what to do with it.
    Ship,
    /// Gather things until they are worth an axe, away from the shops.
    Collect,
    /// Sell them at the market.
    Sell,
    /// Buy an axe at the smithy.
    Tool,
    /// Buy a pickaxe at the smithy.
    Pickaxe,
    /// Break the stone a compass takes.
    Stone,
    /// Fell the trees whose logs a compass takes.
    Wood,
    /// Gather the grass a compass takes.
    Fiber,
    /// Build a compass from the backpack's list.
    Compass,
    /// Gather what the first defence costs.
    Gather,
    /// Build it.
    Build,
    /// Open its levels and see how to raise it.
    Upgrade,
    /// Hold through the first raid.
    Raid,
    /// Fell the trees whose logs a clock takes.
    ClockWood,
    /// Gather the grass a clock takes.
    ClockFiber,
    /// Build a clock from the backpack's list, once the time runs.
    Clock,
    /// Open the clock and close it again: the last step.
    OpenClock,
}

/// Every step, in order.
pub const GUIDE_STEPS: [GuideStep; 17] = [
    GuideStep::Ship,
    GuideStep::Collect,
    GuideStep::Sell,
    GuideStep::Tool,
    GuideStep::Pickaxe,
    GuideStep::Stone,
    GuideStep::Wood,
    GuideStep::Fiber,
    GuideStep::Compass,
    GuideStep::Gather,
    GuideStep::Build,
    GuideStep::Upgrade,
    GuideStep::Raid,
    GuideStep::ClockWood,
    GuideStep::ClockFiber,
    GuideStep::Clock,
    GuideStep::OpenClock,
];

/// What the player has done so far, as the game sees it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuideFacts {
    /// They have seen what can be done with the ship, or destroyed it.
    pub ship_seen: bool,
    /// What they carry, sold, would pay for a first tool.
    pub gathered: bool,
    /// Their coins pay for a first tool.
    pub rich: bool,
    /// They carry an axe.
    pub tooled: bool,
    /// They carry the logs a clock takes.
    pub clock_lumbered: bool,
    /// They carry the grass a clock takes.
    pub clock_grassed: bool,
    /// They carry a clock.
    pub clocked: bool,
    /// They have opened the clock's dial and closed it again.
    pub clock_closed: bool,
    /// They carry a pickaxe.
    pub picked: bool,
    /// They carry the stone a compass takes.
    pub quarried: bool,
    /// They carry the logs a compass takes.
    pub lumbered: bool,
    /// They carry the grass a compass takes.
    pub grassed: bool,
    /// They carry a compass.
    pub compassed: bool,
    /// They carry what the first defence costs.
    pub stocked: bool,
    /// They have looked at how to raise what they built, or raised it.
    pub upgraded: bool,
    /// Something of theirs stands against the raids.
    pub built: bool,
    /// They have held through a raid.
    pub held: bool,
}

impl GuideStep {
    /// The key of its text: `guide.<key>`.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Ship => "ship",
            Self::Collect => "collect",
            Self::Sell => "sell",
            Self::Tool => "tool",
            Self::ClockWood => "clock_wood",
            Self::ClockFiber => "clock_fiber",
            Self::Clock => "clock",
            Self::OpenClock => "open_clock",
            Self::Pickaxe => "pickaxe",
            Self::Stone => "stone",
            Self::Wood => "wood",
            Self::Fiber => "fiber",
            Self::Compass => "compass",
            Self::Gather => "gather",
            Self::Build => "build",
            Self::Upgrade => "upgrade",
            Self::Raid => "raid",
        }
    }

    /// Whether `facts` leave nothing to do in it; what comes later counts for what comes before.
    const fn done(self, facts: GuideFacts) -> bool {
        match self {
            Self::Ship => facts.ship_seen || facts.tooled || facts.built || facts.held,
            Self::Collect => {
                facts.gathered || facts.rich || facts.tooled || facts.built || facts.held
            }
            Self::Sell => facts.rich || facts.tooled || facts.built || facts.held,
            Self::Tool => facts.tooled || facts.built || facts.held,
            Self::ClockWood => facts.clock_lumbered || facts.clocked,
            Self::ClockFiber => facts.clock_grassed || facts.clocked,
            Self::Clock => facts.clocked || facts.clock_closed,
            Self::OpenClock => facts.clock_closed,
            Self::Pickaxe => {
                facts.picked || facts.quarried || facts.compassed || facts.built || facts.held
            }
            Self::Stone => facts.quarried || facts.compassed || facts.built || facts.held,
            Self::Wood => facts.lumbered || facts.compassed || facts.built || facts.held,
            Self::Fiber => facts.grassed || facts.compassed || facts.built || facts.held,
            Self::Compass => facts.compassed || facts.built || facts.held,
            Self::Gather => facts.stocked || facts.built || facts.held,
            Self::Build => facts.built || facts.held,
            Self::Upgrade => facts.upgraded || facts.held,
            Self::Raid => facts.held,
        }
    }

    /// Whether it asks the player to build something, by the clicks of the backpack.
    pub const fn by_clicks(self) -> bool {
        matches!(self, Self::Compass | Self::Clock | Self::Build)
    }

    /// The step after it, if there is one.
    fn next(self) -> Option<Self> {
        let at = GUIDE_STEPS.iter().position(|step| *step == self)?;
        GUIDE_STEPS.get(at + 1).copied()
    }
}

/// How far the player is in the guide; it only goes on, never back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guide {
    /// The step they are on, or `None` once it is over.
    pub step: Option<GuideStep>,
    /// Ticks the first raid has been waiting for them.
    pub waited: u32,
    /// What they already know how to do with their fingers.
    pub lessons: Lessons,
}

impl Guide {
    /// The guide of a player who has just landed.
    pub const fn landing() -> Self {
        Self::at(GuideStep::Ship)
    }

    /// The guide at `step`.
    pub const fn at(step: GuideStep) -> Self {
        Self {
            step: Some(step),
            waited: 0,
            lessons: Lessons::NONE,
        }
    }

    /// The guide of who no longer needs it.
    pub const fn over() -> Self {
        Self {
            step: None,
            waited: 0,
            lessons: Lessons::NONE,
        }
    }

    /// Moves on past every step `facts` leave done; tells whether the step changed.
    pub fn follow(&mut self, facts: GuideFacts) -> bool {
        let before = self.step;
        while let Some(step) = self.step
            && step.done(facts)
        {
            self.step = step.next();
        }
        self.step != before
    }

    /// Whether the world's clock stands still: from the landing until the guide is ready for the first raid.
    pub fn freezes_time(&self) -> bool {
        self.step.is_some_and(|step| step < GuideStep::Raid) && self.waited < GUIDE_WAITS
    }

    /// Lets `ticks` go by; tells whether the first raid still waits for the player.
    pub fn holds_raids(&mut self, ticks: u32) -> bool {
        let early = self.step.is_some_and(|step| step < GuideStep::Raid);
        if early {
            self.waited = self.waited.saturating_add(ticks);
        }
        early && self.waited < GUIDE_WAITS
    }
}

#[cfg(test)]
#[path = "steps.test.rs"]
mod tests;
