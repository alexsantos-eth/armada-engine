use std::collections::HashMap;

use iso::combat::{FALL_TICKS, HURT_TICKS, RISE_TICKS, Raider, RaiderAct};
use iso::player::physics::get_player_facing;
use iso::projection::GridPoint;

use crate::player::body_motion::BodyScale;

/// Facings a sheet draws, and the real milliseconds a raider takes to turn one of them.
const FACINGS: i32 = 16;
const TURN_MS: f64 = 34.0;
/// Columns a raider of the player's size covers in a whole walk cycle.
const STRIDE: f64 = 1.15;
/// Columns of the walk sheet after the standing one.
const WALK_POSES: usize = 8;

/// How a raider is drawn this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RaiderPose {
    /// Whether it is drawn from the strike sheet instead of the walk one.
    pub(crate) striking: bool,
    pub(crate) facing: usize,
    pub(crate) pose: usize,
    /// How its clay is squashed about its feet.
    pub(crate) scale: BodyScale,
}

#[derive(Clone, Copy, Debug)]
struct View {
    facing: i32,
    turning_ms: f64,
    walked: f64,
    drawn_at: GridPoint,
    seen: bool,
}

/// The animation of every raider on show, by id.
#[derive(Debug, Default)]
pub(crate) struct RaiderViews {
    views: HashMap<u64, View>,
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

/// How the clay of a raider is squashed: it stretches out of the ground, gives under a hit and flattens as it falls.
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
            let share = ((f64::from(ticks) + alpha) / f64::from(FALL_TICKS)).clamp(0.0, 1.0);
            BodyScale {
                x: 1.0 + 0.45 * share,
                y: (1.0 - share * share).max(0.05),
            }
        }
        _ => {
            let give = f64::from(raider.hurt) / f64::from(HURT_TICKS);
            BodyScale {
                x: 1.0 + 0.1 * give,
                y: 1.0 - 0.1 * give,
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
        let heading = get_player_facing(raider.heading).unwrap_or(0) as i32;
        let view = self.views.entry(raider.id).or_insert(View {
            facing: heading,
            turning_ms: 0.0,
            walked: (raider.id % 8) as f64 * STRIDE / 8.0,
            drawn_at: at,
            seen: true,
        });
        let moved = (at.x - view.drawn_at.x).hypot(at.y - view.drawn_at.y);
        view.drawn_at = at;
        view.seen = true;
        view.turn(heading, elapsed_ms);
        let walking = raider.act == RaiderAct::Chasing && moved > 1e-4;
        if walking {
            view.walked += moved / size;
        }
        let (striking, pose) = match raider.act {
            RaiderAct::Striking(ticks) => (true, strike_pose(ticks)),
            _ if walking => {
                let share = (view.walked / STRIDE).fract();
                let step = (share * WALK_POSES as f64) as usize;
                (false, 1 + step.min(WALK_POSES - 1))
            }
            _ => (false, 0),
        };
        RaiderPose {
            striking,
            facing: view.facing as usize,
            pose,
            scale: body_scale(raider, alpha),
        }
    }

    /// Drops the view of whoever was not drawn since [`RaiderViews::begin`].
    pub(crate) fn finish(&mut self) {
        self.views.retain(|_, view| view.seen);
    }
}

impl View {
    /// Turns towards `target` by the shorter way round, one facing every [`TURN_MS`].
    fn turn(&mut self, target: i32, elapsed_ms: f64) {
        if self.facing == target {
            self.turning_ms = 0.0;
            return;
        }
        self.turning_ms += elapsed_ms.max(0.0);
        let steps = (self.turning_ms / TURN_MS).floor();
        self.turning_ms -= steps * TURN_MS;
        let apart = (target - self.facing + FACINGS / 2).rem_euclid(FACINGS) - FACINGS / 2;
        let step = (steps as i32).min(apart.abs()) * apart.signum();
        self.facing = (self.facing + step).rem_euclid(FACINGS);
    }
}

#[cfg(test)]
#[path = "raider_view.test.rs"]
mod tests;
