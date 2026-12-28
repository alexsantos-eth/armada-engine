use super::raider::{direction, distance};
use crate::projection::GridPoint;

/// The most sparks on the ground; past it the newest melt into the nearest one.
pub const SPARKS_MAX: usize = 90;
/// How close a spark has to come to be taken in.
const TAKE_RADIUS: f64 = 0.35;
/// Ticks a spark flies out of the fallen raider and lies before anything draws it.
const HANG_TICKS: u32 = 12;
/// Ticks of that a spark is in the air, and the levels it jumps.
const LEAP_TICKS: f64 = 9.0;
const LEAP_RISE: f64 = 0.75;
/// The most sparks one raider breaks into, and the nearest and furthest they land from it.
const PIECES_MAX: u32 = 7;
const SCATTER: (f64, f64) = (0.18, 0.62);
/// The turn between two sparks of a raider, in radians, so that they never line up.
const GOLDEN_TURN: f64 = 2.399_963;

/// The experience a fallen raider leaves behind.
#[derive(Clone, Debug, PartialEq)]
pub struct Spark {
    pub at: GridPoint,
    pub was: GridPoint,
    /// Where it came out of the raider and where it lands.
    leap: (GridPoint, GridPoint),
    /// The level of the ground under it.
    pub level: f64,
    pub worth: u32,
    /// Ticks since it fell.
    pub age: u32,
    /// Columns a tick it is flying at towards the player; `0` while it lies.
    pull: f64,
}

/// The sparks on the ground.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sparks {
    list: Vec<Spark>,
    /// Sparks dropped so far, which turns each one another way.
    dropped: u32,
}

impl Spark {
    /// Levels it is over the ground `alpha` of the way through this tick, while it leaps.
    pub fn leap_height(&self, alpha: f64) -> f64 {
        let share = ((f64::from(self.age) + alpha) / LEAP_TICKS).min(1.0);
        4.0 * LEAP_RISE * share * (1.0 - share)
    }

    /// Whether the player is drawing it in.
    pub fn flies(&self) -> bool {
        self.pull > 0.0 && self.age >= HANG_TICKS
    }
}

impl Sparks {
    /// Every spark on the ground.
    pub fn list(&self) -> &[Spark] {
        &self.list
    }

    /// Breaks `worth` into sparks that leap out of `at` and land around it.
    pub fn scatter(&mut self, at: GridPoint, level: f64, worth: u32) {
        let pieces = worth.clamp(1, PIECES_MAX);
        for piece in 0..pieces {
            let share = worth / pieces + u32::from(piece < worth % pieces);
            self.dropped = self.dropped.wrapping_add(1);
            let turn = f64::from(self.dropped) * GOLDEN_TURN;
            let near = f64::from(piece + 1) / f64::from(pieces + 1);
            let far = SCATTER.0 + (SCATTER.1 - SCATTER.0) * near;
            let lands = GridPoint {
                x: at.x + turn.cos() * far,
                y: at.y + turn.sin() * far,
            };
            self.drop(at, level, share);
            if let Some(spark) = self.list.last_mut().filter(|spark| spark.age == 0) {
                spark.leap = (at, lands);
            }
        }
    }

    /// Leaves a spark worth `worth` at `at`; with the ground full it adds to the nearest one.
    pub fn drop(&mut self, at: GridPoint, level: f64, worth: u32) {
        if self.list.len() >= SPARKS_MAX
            && let Some(near) = self
                .list
                .iter_mut()
                .min_by(|a, b| distance(a.at, at).total_cmp(&distance(b.at, at)))
        {
            near.worth += worth;
            return;
        }
        self.list.push(Spark {
            at,
            was: at,
            leap: (at, at),
            level,
            worth,
            age: 0,
            pull: 0.0,
        });
    }

    /// Lets a tick go by with the player at `hero`, drawing sparks from `magnet` columns; tells what it took in.
    pub fn step(&mut self, hero: GridPoint, level: f64, magnet: f64) -> u32 {
        let mut taken = 0;
        self.list.retain_mut(|spark| {
            spark.was = spark.at;
            spark.age += 1;
            if spark.age < HANG_TICKS {
                let share = (f64::from(spark.age) / LEAP_TICKS).min(1.0);
                let (from, to) = spark.leap;
                spark.at = GridPoint {
                    x: from.x + (to.x - from.x) * share,
                    y: from.y + (to.y - from.y) * share,
                };
                return true;
            }
            let far = distance(spark.at, hero);
            if spark.pull == 0.0 && far > magnet {
                return true;
            }
            spark.pull = (spark.pull + 0.05).min(0.8);
            if let Some(way) = direction(spark.at, hero) {
                let step = spark.pull.min(far);
                spark.at = GridPoint {
                    x: spark.at.x + way.x * step,
                    y: spark.at.y + way.y * step,
                };
            }
            spark.level += (level - spark.level) * 0.3;
            if distance(spark.at, hero) <= TAKE_RADIUS {
                taken += spark.worth;
                return false;
            }
            true
        });
        taken
    }

    /// Calls every spark to the player, wherever it lies: the end of a raid.
    pub fn call_all(&mut self) {
        for spark in &mut self.list {
            spark.pull = spark.pull.max(0.1);
        }
    }

    /// Forgets every spark.
    pub fn clear(&mut self) {
        self.list.clear();
    }
}

#[cfg(test)]
#[path = "sparks.test.rs"]
mod tests;
