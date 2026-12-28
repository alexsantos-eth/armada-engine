use super::raider::{Raider, direction, distance};
use crate::projection::GridPoint;

/// What flies at a raider.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShotKind {
    /// The player's stone.
    Stone,
    /// A dart of a tower.
    Dart,
    /// A boulder of a tower, lobbed high.
    Boulder,
}

impl ShotKind {
    /// Columns it covers a tick.
    pub const fn speed(self) -> f64 {
        match self {
            Self::Stone => 0.24,
            Self::Dart => 0.32,
            Self::Boulder => 0.17,
        }
    }

    /// Levels it rises over the straight line at the middle of its way, for a flight of a column.
    pub const fn lob(self) -> f64 {
        match self {
            Self::Stone => 0.2,
            Self::Dart => 0.09,
            Self::Boulder => 0.42,
        }
    }

    /// How far it throws back whoever it hits, in columns.
    pub const fn push(self) -> f64 {
        match self {
            Self::Stone => 0.18,
            Self::Dart => 0.1,
            Self::Boulder => 0.35,
        }
    }
}

/// How far above a raider's feet a shot aims, for the player's size.
pub const SHOT_AIM: f64 = 0.3;
/// How close a shot has to come to hit.
const HIT_RADIUS: f64 = 0.3;
/// How close to where it lands a raider has to be to take a blow meant for a fallen one.
const GRAZE_RADIUS: f64 = 0.6;

/// A shot in the air.
#[derive(Clone, Debug, PartialEq)]
pub struct Shot {
    pub kind: ShotKind,
    pub at: GridPoint,
    pub was: GridPoint,
    /// Its height, in levels, now and the tick before.
    pub height: f64,
    pub height_was: f64,
    /// Where it left from and how high.
    origin: (GridPoint, f64),
    target: u64,
    /// Where its target was last seen and how high.
    aim: (GridPoint, f64),
    pub damage: f64,
    pub splash: f64,
    /// What each bite of the venom it carries takes; `0` without it.
    pub venom: f64,
}

/// What a shot leaves from and what it carries.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Launch {
    pub kind: ShotKind,
    pub from: GridPoint,
    pub height: f64,
    pub damage: f64,
    pub splash: f64,
    pub venom: f64,
}

impl Shot {
    /// A shot on its way to `target`.
    pub fn at_raider(launch: Launch, target: &Raider) -> Self {
        Self {
            kind: launch.kind,
            at: launch.from,
            was: launch.from,
            height: launch.height,
            height_was: launch.height,
            origin: (launch.from, launch.height),
            target: target.id,
            aim: (target.at, target.level + SHOT_AIM),
            damage: launch.damage,
            splash: launch.splash,
            venom: launch.venom,
        }
    }

    /// Flies one tick after its target, wherever it went; tells whether it arrived.
    pub fn fly(&mut self, raiders: &[Raider]) -> bool {
        self.was = self.at;
        self.height_was = self.height;
        if let Some(target) = raiders
            .iter()
            .find(|raider| raider.id == self.target && raider.stands())
        {
            self.aim = (target.at, target.level + SHOT_AIM);
        }
        let left = distance(self.at, self.aim.0);
        let step = self.kind.speed().min(left);
        if let Some(way) = direction(self.at, self.aim.0) {
            self.at = GridPoint {
                x: self.at.x + way.x * step,
                y: self.at.y + way.y * step,
            };
        }
        let gone = distance(self.origin.0, self.at);
        let whole = gone + distance(self.at, self.aim.0);
        let share = if whole > 1e-6 { gone / whole } else { 1.0 };
        let straight = self.origin.1 + (self.aim.1 - self.origin.1) * share;
        self.height = straight + self.kind.lob() * whole * 4.0 * share * (1.0 - share);
        distance(self.at, self.aim.0) <= HIT_RADIUS
    }

    /// The raider it flies after.
    pub const fn target(&self) -> u64 {
        self.target
    }

    /// Whom it hits where it arrived: everybody in its burst, or its target and else whoever is closest.
    pub fn struck(&self, raiders: &[Raider]) -> Vec<usize> {
        let near: Vec<(usize, f64)> = raiders
            .iter()
            .enumerate()
            .filter(|(_, raider)| raider.stands())
            .map(|(index, raider)| (index, distance(raider.at, self.at)))
            .collect();
        if self.splash > 0.0 {
            return near
                .into_iter()
                .filter(|(_, far)| *far <= self.splash)
                .map(|(index, _)| index)
                .collect();
        }
        if let Some((index, _)) = near
            .iter()
            .find(|(index, _)| raiders[*index].id == self.target)
        {
            return vec![*index];
        }
        near.into_iter()
            .filter(|(_, far)| *far <= GRAZE_RADIUS)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| vec![index])
            .unwrap_or_default()
    }

    /// Where it is drawn `alpha` of the way between the last tick and this one, and how high.
    pub fn shown(&self, alpha: f64) -> (GridPoint, f64) {
        let mix = |from: f64, to: f64| from + (to - from) * alpha;
        (
            GridPoint {
                x: mix(self.was.x, self.at.x),
                y: mix(self.was.y, self.at.y),
            },
            mix(self.height_was, self.height),
        )
    }
}

#[cfg(test)]
#[path = "shots.test.rs"]
mod tests;
