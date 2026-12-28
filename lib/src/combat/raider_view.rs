use std::collections::HashMap;

use iso::combat::{FALL_TICKS, HURT_TICKS, RISE_TICKS, Raider, RaiderAct, RaiderKind};
use iso::projection::GridPoint;

use super::gait::Gait;
use crate::player::body_motion::BodyScale;

/// Ticks a hit has a light raider thrown back, out of the ones it shows.
const FLINCH_TICKS: u32 = 4;
/// Ticks a beaten raider is in the air, and how high it goes, in blocks.
const LAND_TICKS: f64 = 8.0;
const FALL_RISE: f64 = 0.42;

/// How a raider is drawn this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RaiderPose {
    pub(crate) sheet: RaiderSheet,
    pub(crate) facing: usize,
    pub(crate) pose: usize,
    /// How its clay is squashed about its feet.
    pub(crate) scale: BodyScale,
    /// Blocks its feet are over the ground.
    pub(crate) lift: f64,
}

/// The sheet a raider is drawn from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RaiderSheet {
    Walk,
    Strike,
    /// The recoil of a hit, in its first column, and the fall on its back.
    Fall,
}

/// The animation of every raider on show, by id.
#[derive(Debug, Default)]
pub(crate) struct RaiderViews {
    views: HashMap<u64, Gait>,
}

/// The column of the strike sheet `tick` ticks into a blow: guard, wind-up, the hit twice, the way back.
pub(crate) const fn strike_pose(tick: u32) -> usize {
    match tick {
        0..=1 => 0,
        2..=7 => 1,
        8..=9 => 2,
        10..=14 => 3,
        _ => 4,
    }
}

/// The column of the fall sheet `ticks` into a fall: off its feet, over, down and flat.
pub(crate) fn fall_pose(ticks: f64) -> usize {
    match ticks {
        t if t < 2.5 => 1,
        t if t < 5.0 => 2,
        t if t < LAND_TICKS => 3,
        _ => 4,
    }
}

/// Blocks over the ground a raider `ticks` into its fall flies.
fn fall_lift(ticks: f64) -> f64 {
    let share = (ticks / LAND_TICKS).clamp(0.0, 1.0);
    FALL_RISE * 4.0 * share * (1.0 - share)
}

/// How a raider's clay is squashed: it stretches out of the ground, and lands flat and swells to burst.
pub(crate) fn body_scale(raider: &Raider, alpha: f64) -> BodyScale {
    match raider.act {
        RaiderAct::Rising(ticks) => {
            let share = ((f64::from(ticks) + alpha) / f64::from(RISE_TICKS)).clamp(0.0, 1.0);
            let over = (share * std::f64::consts::PI).sin() * 0.18;
            BodyScale {
                x: 1.35 - 0.35 * share - over * 0.5,
                y: (share * (2.0 - share) + over).max(0.05),
            }
        }
        RaiderAct::Falling(ticks) => {
            let past = f64::from(ticks) + alpha - LAND_TICKS;
            let land = (1.0 - past.abs() / 2.0).max(0.0);
            let rest = f64::from(FALL_TICKS) - LAND_TICKS - 2.0;
            let swell = ((past - 2.0) / rest).clamp(0.0, 1.0);
            BodyScale {
                x: 1.0 + 0.16 * land + 0.14 * swell,
                y: 1.0 - 0.2 * land + 0.22 * swell,
            }
        }
        _ => {
            let give = f64::from(raider.hurt) / f64::from(HURT_TICKS);
            BodyScale {
                x: 1.0 + 0.16 * give,
                y: 1.0 - 0.16 * give,
            }
        }
    }
}

impl RaiderViews {
    /// Marks every view unseen; the ones not drawn before [`RaiderViews::finish`] are dropped.
    pub(crate) fn begin(&mut self) {
        for view in self.views.values_mut() {
            view.seen = false;
        }
    }

    /// Takes one frame of `raider`, drawn at `at` and `size` times the player, and answers with its pose.
    pub(crate) fn advance(
        &mut self,
        raider: &Raider,
        at: GridPoint,
        (size, alpha, elapsed_ms): (f64, f64, f64),
    ) -> RaiderPose {
        let gait = self
            .views
            .entry(raider.id)
            .or_insert_with(|| Gait::new(raider.id, raider.heading, at));
        let moved = gait.step(raider.heading, at, elapsed_ms);
        let walking = raider.act == RaiderAct::Chasing && moved > 1e-4;
        let flinches = raider.hurt > HURT_TICKS - FLINCH_TICKS
            && !matches!(raider.kind, RaiderKind::Brute | RaiderKind::King);
        let mut lift = 0.0;
        let (sheet, pose) = match raider.act {
            RaiderAct::Striking(ticks) => (RaiderSheet::Strike, strike_pose(ticks)),
            RaiderAct::Falling(ticks) => {
                let ticks = f64::from(ticks) + alpha;
                lift = fall_lift(ticks);
                (RaiderSheet::Fall, fall_pose(ticks))
            }
            RaiderAct::Chasing if flinches => (RaiderSheet::Fall, 0),
            _ if walking => (RaiderSheet::Walk, gait.stride(moved, size)),
            _ => (RaiderSheet::Walk, 0),
        };
        RaiderPose {
            sheet,
            facing: gait.facing(),
            pose,
            scale: body_scale(raider, alpha),
            lift,
        }
    }

    /// Drops the view of whoever was not drawn since [`RaiderViews::begin`].
    pub(crate) fn finish(&mut self) {
        self.views.retain(|_, view| view.seen);
    }
}

#[cfg(test)]
#[path = "raider_view.test.rs"]
mod tests;
