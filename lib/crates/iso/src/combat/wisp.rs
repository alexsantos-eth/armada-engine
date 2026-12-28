use super::raider::{Raider, direction, distance};
use crate::projection::GridPoint;

/// Ticks the wisp gathers itself before it leaps.
pub const POISE_TICKS: u32 = 5;
/// Columns a tick it covers on its way to a raider and, at least, on its way back.
const LUNGE_SPEED: f64 = 0.36;
const RETURN_SPEED: f64 = 0.3;
/// The share of what is left it covers a tick on its way back, so a running player never loses it.
const RETURN_SHARE: f64 = 0.16;
/// How close it has to come to a raider to strike it, and to the player to be back.
const STRIKE_RADIUS: f64 = 0.28;
const HOME_RADIUS: f64 = 0.45;
/// Columns from the player past which it gives up.
const LEASH: f64 = 7.5;
/// How far the next raider of the same leap can be from the last one.
const HOP_RANGE: f64 = 2.6;
/// Levels between the wisp and a raider past which it does not reach it.
const LEVEL_REACH: f64 = 2.3;
/// Levels over the ground it strikes at.
const CHEST: f64 = 0.32;

/// What the wisp is up to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WispAct {
    /// Floating beside the player.
    #[default]
    Home,
    /// Gathering itself to leap at the raider of that id, this many ticks in.
    Poised(u64, u32),
    /// On its way to the raider of that id.
    Lunging(u64),
    /// On its way back.
    Returning,
}

/// How far the wisp leaps, how many raiders it strikes and the ticks it rests between two leaps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WispSkill {
    pub range: f64,
    pub hops: usize,
    pub rest: f64,
}

/// What a tick of the wisp brought.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WispCue {
    Nothing,
    /// It left the player's side.
    Leapt,
    /// It went through the raider at that index.
    Struck(usize),
}

/// The player's flame as a fighter: it leaps at raiders, goes through them and comes back.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WispFighter {
    pub act: WispAct,
    pub at: GridPoint,
    pub was: GridPoint,
    /// Its height in levels, now and the tick before.
    pub level: f64,
    pub level_was: f64,
    rest: f64,
    struck: Vec<u64>,
}

impl WispFighter {
    /// Whether it is away from the player's side.
    pub const fn is_away(&self) -> bool {
        matches!(self.act, WispAct::Lunging(_) | WispAct::Returning)
    }

    /// Where it is drawn `alpha` of the way between the last tick and this one, and how high.
    pub fn shown(&self, alpha: f64) -> (GridPoint, f64) {
        let mix = |from: f64, to: f64| from + (to - from) * alpha;
        (
            GridPoint {
                x: mix(self.was.x, self.at.x),
                y: mix(self.was.y, self.at.y),
            },
            mix(self.level_was, self.level),
        )
    }

    /// The raider nearest to `at` within `range` it has not struck in this leap.
    fn prey(&self, raiders: &[Raider], at: GridPoint, range: f64) -> Option<u64> {
        raiders
            .iter()
            .filter(|raider| raider.stands() && !self.struck.contains(&raider.id))
            .filter(|raider| (raider.level + CHEST - self.level).abs() <= LEVEL_REACH)
            .map(|raider| (distance(raider.at, at), raider.id))
            .filter(|(far, _)| *far <= range)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id)| id)
    }

    /// Flies up to `speed` columns towards `to`; tells how far it still is.
    fn fly(&mut self, to: (GridPoint, f64), speed: f64) -> f64 {
        let left = distance(self.at, to.0);
        let step = speed.min(left);
        if let Some(way) = direction(self.at, to.0) {
            self.at = GridPoint {
                x: self.at.x + way.x * step,
                y: self.at.y + way.y * step,
            };
        }
        let share = if left > 1e-6 { step / left } else { 1.0 };
        self.level += (to.1 - self.level) * share;
        left - step
    }

    /// One tick of the wisp of a player at `hero`, whose feet are at `level`.
    pub fn step(
        &mut self,
        (hero, level): (GridPoint, f64),
        raiders: &[Raider],
        skill: WispSkill,
    ) -> WispCue {
        self.was = self.at;
        self.level_was = self.level;
        self.rest = (self.rest - 1.0).max(0.0);
        let home = (hero, level + CHEST);
        if self.is_away() && distance(self.at, hero) > LEASH {
            self.act = WispAct::Returning;
        }
        match self.act {
            WispAct::Home => {
                (self.at, self.level) = home;
                if self.rest <= 0.0 {
                    self.struck.clear();
                    if let Some(id) = self.prey(raiders, hero, skill.range) {
                        self.act = WispAct::Poised(id, 0);
                    }
                }
                WispCue::Nothing
            }
            WispAct::Poised(id, ticks) => {
                (self.at, self.level) = home;
                if ticks + 1 < POISE_TICKS {
                    self.act = WispAct::Poised(id, ticks + 1);
                    return WispCue::Nothing;
                }
                self.act = WispAct::Lunging(id);
                WispCue::Leapt
            }
            WispAct::Lunging(id) => self.lunge(id, raiders, skill),
            WispAct::Returning => {
                let far = distance(self.at, hero);
                if self.fly(home, RETURN_SPEED.max(far * RETURN_SHARE)) <= HOME_RADIUS {
                    self.act = WispAct::Home;
                    self.rest = skill.rest;
                }
                WispCue::Nothing
            }
        }
    }

    /// A tick of a leap at the raider of `id`, or at the next one if somebody else beat it.
    fn lunge(&mut self, id: u64, raiders: &[Raider], skill: WispSkill) -> WispCue {
        let Some(index) = raiders
            .iter()
            .position(|raider| raider.id == id && raider.stands())
        else {
            self.act = self
                .prey(raiders, self.at, HOP_RANGE)
                .map_or(WispAct::Returning, WispAct::Lunging);
            return WispCue::Nothing;
        };
        let prey = &raiders[index];
        if self.fly((prey.at, prey.level + CHEST), LUNGE_SPEED) > STRIKE_RADIUS {
            return WispCue::Nothing;
        }
        self.struck.push(id);
        let next = (self.struck.len() < skill.hops)
            .then(|| self.prey(raiders, self.at, HOP_RANGE))
            .flatten();
        self.act = next.map_or(WispAct::Returning, WispAct::Lunging);
        WispCue::Struck(index)
    }

    /// Has it back beside the player at once, as if it had never left.
    pub fn recall(&mut self) {
        *self = Self {
            rest: self.rest,
            ..Self::default()
        };
    }
}

#[cfg(test)]
#[path = "wisp.test.rs"]
mod tests;
