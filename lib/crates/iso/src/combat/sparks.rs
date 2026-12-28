use super::raider::{direction, distance};
use crate::projection::GridPoint;

/// The most sparks on the ground; past it the newest melt into the nearest one.
pub const SPARKS_MAX: usize = 90;
/// How close a spark has to come to be taken in.
const TAKE_RADIUS: f64 = 0.35;
/// Ticks a spark hangs where it fell before anything draws it.
const HANG_TICKS: u32 = 8;

/// The experience a fallen raider leaves behind.
#[derive(Clone, Debug, PartialEq)]
pub struct Spark {
    pub at: GridPoint,
    pub was: GridPoint,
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
}

impl Sparks {
    /// Every spark on the ground.
    pub fn list(&self) -> &[Spark] {
        &self.list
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
