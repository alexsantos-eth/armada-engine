use super::ailments::{Ailment, Ailments, DAZE_SLOWS, VENOM_SLOWS};
use super::catalog::{RaiderDef, RaiderKind};
use super::field::ArenaMap;
use super::waves::{tempo_of, toughness_of};
use crate::grid::WorldCoord;
use crate::projection::GridPoint;
use crate::time::TICKS_PER_SECOND;

/// Ticks a raider takes to push itself out of the ground.
pub const RISE_TICKS: u32 = 14;
/// Ticks a beaten raider flies back and lies before its clay bursts.
pub const FALL_TICKS: u32 = 13;
/// Ticks a strike takes, and the one its blow lands on.
pub const STRIKE_TICKS: u32 = 18;
pub const STRIKE_LANDS: u32 = 10;
/// Ticks a raider catches its breath after a strike.
pub const STRIKE_REST: u32 = 12;
/// Ticks a hit shows on a raider.
pub const HURT_TICKS: u32 = 7;
/// What the shove of the last blow is multiplied by, and the least columns it throws the beaten.
const FALL_THROW: (f64, f64) = (3.0, 0.75);
/// What the ticks of a daze on the king are divided by.
const KING_STEADY: u32 = 3;
/// How much more than the player a dazed raider staggers.
const STAGGER: f64 = 2.2;
/// Levels a raider's feet climb or drop a tick when its column changes.
const LEVEL_STEP: f64 = 0.16;

/// What a raider is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RaiderAct {
    /// Pushing itself out of the ground, this many ticks in.
    Rising(u32),
    /// On its way to the nearest prey.
    Chasing,
    /// Swinging at what it reached, this many ticks in.
    Striking(u32),
    /// Beaten, this many ticks in.
    Falling(u32),
}

/// One raider.
#[derive(Clone, Debug, PartialEq)]
pub struct Raider {
    pub id: u64,
    pub kind: RaiderKind,
    pub at: GridPoint,
    /// Where it was the tick before, for the drawing between two ticks.
    pub was: GridPoint,
    /// The level of its feet, now and the tick before.
    pub level: f64,
    pub level_was: f64,
    /// Where it looks, as a direction over the ground.
    pub heading: GridPoint,
    pub health: f64,
    pub full_health: f64,
    /// What its speed is multiplied by: later raids come faster.
    pub tempo: f64,
    pub act: RaiderAct,
    /// Ticks until it can strike again.
    pub rest: u32,
    /// Ticks the last hit still shows.
    pub hurt: u32,
    /// The share of its speed it has lost and for how many ticks.
    pub slow: (f64, u32),
    /// What burns, poisons or dazes it.
    pub ails: Ailments,
    /// The last ailment that bit it and the health nobody was told of yet.
    pub bitten: (Option<Ailment>, f64),
    /// Ticks until the circling balls of fire can hit it again.
    pub spun: u32,
    /// The shove of the last hit, spent over the next ticks.
    pub shove: GridPoint,
}

/// The column a point belongs to.
pub fn column_of(at: GridPoint) -> WorldCoord {
    WorldCoord {
        x: at.x.round() as i32,
        y: at.y.round() as i32,
    }
}

/// How far apart two points are.
pub fn distance(a: GridPoint, b: GridPoint) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// The direction from `from` to `to`, one long, or `None` when they are the same point.
pub fn direction(from: GridPoint, to: GridPoint) -> Option<GridPoint> {
    let far = distance(from, to);
    (far > 1e-6).then(|| GridPoint {
        x: (to.x - from.x) / far,
        y: (to.y - from.y) / far,
    })
}

/// `way` turned by `angle` radians.
pub fn turned(way: GridPoint, angle: f64) -> GridPoint {
    let (sin, cos) = angle.sin_cos();
    GridPoint {
        x: way.x * cos - way.y * sin,
        y: way.x * sin + way.y * cos,
    }
}

impl Raider {
    /// A raider of `def` coming out of the ground on `cell`, as tough and fast as raid `wave` makes it.
    pub fn risen(id: u64, def: &RaiderDef, cell: WorldCoord, level: i32, wave: u32) -> Self {
        let at = GridPoint {
            x: f64::from(cell.x),
            y: f64::from(cell.y),
        };
        let health = def.health * toughness_of(wave);
        Self {
            id,
            kind: def.id,
            at,
            was: at,
            level: f64::from(level),
            level_was: f64::from(level),
            heading: GridPoint { x: 1.0, y: 1.0 },
            health,
            full_health: health,
            tempo: tempo_of(wave),
            act: RaiderAct::Rising(0),
            rest: 0,
            hurt: 0,
            slow: (0.0, 0),
            ails: Ailments::default(),
            bitten: (None, 0.0),
            spun: 0,
            shove: GridPoint { x: 0.0, y: 0.0 },
        }
    }

    /// Whether it can still be hit and fight back.
    pub fn stands(&self) -> bool {
        !matches!(self.act, RaiderAct::Falling(_))
    }

    /// The share of its health it has left.
    pub fn share(&self) -> f64 {
        (self.health / self.full_health).clamp(0.0, 1.0)
    }

    /// Where it is drawn `alpha` of the way between the last tick and this one, and its level.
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

    /// Takes `damage` from something at `from`, which shoves it `push` columns away; tells if it fell.
    pub fn hit(&mut self, damage: f64, from: GridPoint, push: f64) -> bool {
        if !self.stands() {
            return false;
        }
        self.health -= damage;
        self.hurt = HURT_TICKS;
        if let Some(away) = direction(from, self.at) {
            self.shove = GridPoint {
                x: away.x * push,
                y: away.y * push,
            };
        }
        if self.health > 0.0 {
            return false;
        }
        self.topple(from, push);
        true
    }

    /// Goes down thrown away from `from`, on its back.
    fn topple(&mut self, from: GridPoint, push: f64) {
        self.act = RaiderAct::Falling(0);
        if let Some(away) = direction(from, self.at) {
            let far = (push * FALL_THROW.0).max(FALL_THROW.1);
            self.shove = GridPoint {
                x: away.x * far,
                y: away.y * far,
            };
            self.heading = GridPoint {
                x: -away.x,
                y: -away.y,
            };
        }
    }

    /// Leaves `ailment` on it, `bite` health a bite for `ticks`; tells whether it is new on it.
    pub fn afflict(&mut self, ailment: Ailment, bite: f64, ticks: u32) -> bool {
        if !self.stands() {
            return false;
        }
        let daze = ailment == Ailment::Daze;
        let ticks = if daze && self.kind == RaiderKind::King {
            ticks / KING_STEADY
        } else {
            ticks
        };
        let new = self.ails.catch(ailment, bite, ticks);
        if new && daze && matches!(self.act, RaiderAct::Striking(_)) {
            self.act = RaiderAct::Chasing;
        }
        new
    }

    /// Whether it is too dazed to strike.
    pub const fn reels(&self) -> bool {
        self.ails.has(Ailment::Daze)
    }

    /// Lets its ailments bite if it is time; tells whether that beat it.
    pub fn suffer(&mut self) -> bool {
        let shown = self.ails.shown();
        let taken = self.ails.step();
        if taken <= 0.0 || !self.stands() {
            return false;
        }
        self.health -= taken;
        self.bitten = (shown, self.bitten.1 + taken);
        if self.health > 0.0 {
            return false;
        }
        let ahead = GridPoint {
            x: self.at.x + self.heading.x,
            y: self.at.y + self.heading.y,
        };
        self.topple(ahead, 0.0);
        true
    }

    /// The whole points its ailments have taken since the last time, and the one that shows.
    pub fn tell_bites(&mut self) -> Option<(Ailment, f64)> {
        let whole = self.bitten.1.floor();
        let ailment = self.bitten.0.filter(|_| whole >= 1.0)?;
        self.bitten.1 -= whole;
        Some((ailment, whole))
    }

    /// Slows it down by `share` of its speed for `ticks`; the strongest slow holds.
    pub fn slow_down(&mut self, share: f64, ticks: u32) {
        if self.slow.1 == 0 || share >= self.slow.0 {
            self.slow = (share, ticks);
        }
    }

    /// Columns it covers this tick.
    pub fn pace(&self, def: &RaiderDef) -> f64 {
        let mut slowed = if self.slow.1 > 0 { self.slow.0 } else { 0.0 };
        for (ailment, share) in [(Ailment::Venom, VENOM_SLOWS), (Ailment::Daze, DAZE_SLOWS)] {
            if self.ails.has(ailment) {
                slowed = slowed.max(share);
            }
        }
        def.speed * self.tempo / TICKS_PER_SECOND as f64 * (1.0 - slowed)
    }

    /// Lets one tick of its timers go by, spends its shove and settles its feet on the ground.
    pub fn age(&mut self, map: &ArenaMap) {
        self.was = self.at;
        self.level_was = self.level;
        self.rest = self.rest.saturating_sub(1);
        self.hurt = self.hurt.saturating_sub(1);
        self.spun = self.spun.saturating_sub(1);
        self.slow.1 = self.slow.1.saturating_sub(1);
        let shove = self.shove;
        self.shove = GridPoint {
            x: shove.x * 0.5,
            y: shove.y * 0.5,
        };
        self.push_by(map, shove.x * 0.5, shove.y * 0.5);
        if let Some(level) = map.level(column_of(self.at)) {
            let gap = f64::from(level) - self.level;
            self.level += gap.clamp(-LEVEL_STEP, LEVEL_STEP);
        }
    }

    /// Moves it by `(dx, dy)`, sliding along whatever closes the way.
    pub fn push_by(&mut self, map: &ArenaMap, dx: f64, dy: f64) {
        if let Some(to) = map.slide((self.at, self.level), (dx, dy)) {
            self.at = to;
        }
    }

    /// Walks one tick towards `goal`, aside when dazed, and looks that way.
    pub fn walk(&mut self, map: &ArenaMap, def: &RaiderDef, goal: GridPoint) {
        let Some(way) = direction(self.at, goal) else {
            return;
        };
        let way = turned(way, self.ails.sway(self.id as f64) * STAGGER);
        self.heading = GridPoint {
            x: self.heading.x * 0.7 + way.x * 0.3,
            y: self.heading.y * 0.7 + way.y * 0.3,
        };
        let pace = self.pace(def).min(distance(self.at, goal));
        self.push_by(map, way.x * pace, way.y * pace);
    }
}

#[cfg(test)]
#[path = "raider.test.rs"]
mod tests;
