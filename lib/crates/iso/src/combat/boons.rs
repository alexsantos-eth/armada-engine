use super::arena::{Blow, Combat, CombatEvent, HeroAt};
use super::raider::{direction, distance};
use crate::projection::GridPoint;

/// The most boons that lie around at once.
pub const BOONS_MAX: usize = 8;
/// Ticks a boon waits to be taken, and the last ones in which it fades.
pub const BOON_TICKS: u32 = 20 * 45;
pub const BOON_FADES: u32 = 20 * 4;
/// Ticks a new one lies before it can be taken, long enough to see it land.
const BOON_HANGS: u32 = 10;
/// Columns from which a boon comes to the player, and from which it is taken.
const BOON_PULL: f64 = 1.8;
const BOON_TAKEN: f64 = 0.5;
/// Columns it moves in a tick once it comes.
const BOON_PACE: f64 = 0.2;
/// The share of its health a fruit gives the player back.
const FRUIT_MENDS: f64 = 0.35;
/// Columns a bomb reaches, its damage and how far it throws whoever it hits.
pub const BOMB_RADIUS: f64 = 6.5;
const BOMB_DAMAGE: f64 = 34.0;
const BOMB_PUSH: f64 = 0.9;

/// What a raider may leave that works the moment it is touched.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoonKind {
    /// Gives health back.
    Fruit,
    /// Calls every spark on the ground.
    Magnet,
    /// Blows up everything around the player.
    Bomb,
}

/// Every boon and how often it is left against the others.
pub const BOONS: [(BoonKind, f64); 3] = [
    (BoonKind::Fruit, 0.5),
    (BoonKind::Magnet, 0.3),
    (BoonKind::Bomb, 0.2),
];

impl BoonKind {
    /// Its name in the packed loot: `boon_<key>`.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Fruit => "boon_fruit",
            Self::Magnet => "boon_magnet",
            Self::Bomb => "boon_bomb",
        }
    }

    /// The kind a roll from 0 to 1 falls on.
    pub fn rolled(roll: f64) -> Self {
        let mut left = roll;
        for (kind, share) in BOONS {
            if left < share {
                return kind;
            }
            left -= share;
        }
        Self::Fruit
    }
}

/// A boon on the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boon {
    pub kind: BoonKind,
    pub at: GridPoint,
    pub was: GridPoint,
    pub level: f64,
    /// Ticks since it was left.
    pub age: u32,
}

impl Boon {
    /// Where it is drawn, `alpha` of the way between two ticks.
    pub fn shown(&self, alpha: f64) -> GridPoint {
        GridPoint {
            x: self.was.x + (self.at.x - self.was.x) * alpha,
            y: self.was.y + (self.at.y - self.was.y) * alpha,
        }
    }

    /// The share of itself that is left while it fades, one until then.
    pub fn strength(&self) -> f64 {
        let left = BOON_TICKS.saturating_sub(self.age);
        (f64::from(left) / f64::from(BOON_FADES)).min(1.0)
    }
}

impl Combat {
    /// The boons on the ground.
    pub fn boons(&self) -> &[Boon] {
        &self.boons
    }

    /// Leaves a boon of `kind` at `at`; the oldest goes when there is no room.
    pub fn leave_boon(&mut self, kind: BoonKind, at: GridPoint, level: f64) {
        if self.boons.len() >= BOONS_MAX {
            self.boons.remove(0);
        }
        self.boons.push(Boon {
            kind,
            at,
            was: at,
            level,
            age: 0,
        });
    }

    /// The boons age, come to a player close by and do what they do when touched.
    pub(super) fn step_boons(&mut self, hero: HeroAt) {
        let mut taken = Vec::new();
        self.boons.retain_mut(|boon| {
            boon.age += 1;
            boon.was = boon.at;
            let far = distance(boon.at, hero.at);
            if boon.age < BOON_HANGS || far > BOON_PULL {
                return boon.age < BOON_TICKS;
            }
            if let Some(way) = direction(boon.at, hero.at) {
                let step = BOON_PACE.min(far);
                boon.at.x += way.x * step;
                boon.at.y += way.y * step;
            }
            boon.level += (hero.level - boon.level) * 0.3;
            if distance(boon.at, hero.at) > BOON_TAKEN {
                return true;
            }
            taken.push(boon.kind);
            false
        });
        for kind in taken {
            self.events.push(CombatEvent::BoonTaken { kind });
            match kind {
                BoonKind::Fruit => {
                    self.hero.ails.clear();
                    self.hero.mend(self.hero.full_health() * FRUIT_MENDS);
                }
                BoonKind::Magnet => self.sparks.call_all(),
                BoonKind::Bomb => {
                    let damage = BOMB_DAMAGE * self.hero.might();
                    for index in self.nearest(hero.at, BOMB_RADIUS, usize::MAX) {
                        self.strike(index, damage, hero.at, (BOMB_PUSH, Blow::Bomb));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "boons.test.rs"]
mod tests;
