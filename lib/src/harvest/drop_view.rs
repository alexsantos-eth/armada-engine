//! How a heap on the ground is shown: tossed out of what dropped it in a short arc, then bobbing
//! over its shadow until it is picked up.

use std::collections::{HashMap, VecDeque};

use iso::drops::Drop;
use iso::projection::GridPoint;

/// Real milliseconds a heap flies from what dropped it to where it lands.
pub(crate) const TOSS_MS: f64 = 380.0;
/// Blocks the toss rises at its top.
pub(crate) const TOSS_HEIGHT: f64 = 0.6;
/// Blocks a landed heap bobs up to.
pub(crate) const BOB_LIFT: f64 = 0.08;
/// Real milliseconds of one bob.
pub(crate) const BOB_MS: f64 = 1400.0;
/// Blocks a floating voxel piece hovers above the ground: the toss ends at this height.
pub(crate) const PIECE_HOVER: f64 = 0.3;

/// Frames of trail a heap the magnet draws in leaves behind it, for a middling piece.
pub(crate) const TRAIL_LEN: usize = 3;
/// Most frames of trail a heap keeps, for the biggest pieces.
pub(crate) const TRAIL_MAX: usize = 7;
/// Ink size (root of width times height, in tile widths) of a piece that leaves [`TRAIL_LEN`].
pub(crate) const PIECE_SIZE: f64 = 0.15;

/// How strong the trail of a piece of ink size `size` is: `1.0` for a middling piece, more for the
/// pieces of big things.
pub(crate) fn trail_weight(size: f64) -> f64 {
    if size.is_finite() {
        (size / PIECE_SIZE).clamp(0.6, 2.0)
    } else {
        1.0
    }
}

/// Where a heap is drawn: its point on the ground and how far above it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DropPose {
    pub(crate) at: GridPoint,
    pub(crate) lift: f64,
}

/// The pose of `drop` `age_ms` after it was dropped.
pub(crate) fn toss(age_ms: f64, drop: &Drop) -> DropPose {
    if age_ms < TOSS_MS {
        let t = (age_ms / TOSS_MS).max(0.0);
        return DropPose {
            at: GridPoint {
                x: drop.from.x + (drop.at.x - drop.from.x) * t,
                y: drop.from.y + (drop.at.y - drop.from.y) * t,
            },
            lift: 4.0 * TOSS_HEIGHT * t * (1.0 - t)
                + (drop.from_elevation - drop.elevation) * (1.0 - t)
                + PIECE_HOVER * t,
        };
    }
    let phase = (drop.id % 7) as f64 / 7.0;
    let wave = ((age_ms - TOSS_MS) / BOB_MS + phase) * std::f64::consts::TAU;
    DropPose {
        at: drop.at,
        lift: PIECE_HOVER + BOB_LIFT * (0.5 - 0.5 * wave.cos()),
    }
}

/// How long each heap on show has been on the ground, in real milliseconds.
#[derive(Clone, Debug, Default)]
pub(crate) struct DropViews {
    ages: HashMap<u64, f64>,
    /// Where each heap that is moving on the ground was, newest first, with its elevation.
    trails: HashMap<u64, VecDeque<(GridPoint, f64)>>,
    /// Where each landed heap is drawn: it chases the simulation's place by real time, so what the
    /// magnet moves in fixed ticks glides on screen instead of hopping.
    shown: HashMap<u64, (GridPoint, f64)>,
}

/// Real milliseconds a drawn heap takes to close most of the gap to its simulated place.
pub(crate) const GLIDE_MS: f64 = 45.0;

impl DropViews {
    /// Views of heaps that were already lying there (a save reopened): none of them flies in.
    pub(crate) fn landed(drops: &[Drop]) -> Self {
        Self {
            ages: drops.iter().map(|drop| (drop.id, TOSS_MS)).collect(),
            trails: HashMap::new(),
            shown: HashMap::new(),
        }
    }

    /// Ages the heaps in `drops` by `elapsed_ms`; a new one starts its toss, a gone one is
    /// forgotten.
    pub(crate) fn advance(&mut self, elapsed_ms: f64, drops: &[Drop]) -> usize {
        self.ages
            .retain(|id, _| drops.iter().any(|drop| drop.id == *id));
        self.trails
            .retain(|id, _| drops.iter().any(|drop| drop.id == *id));
        self.shown
            .retain(|id, _| drops.iter().any(|drop| drop.id == *id));
        let mut landed = 0;
        for drop in drops {
            let age = self.ages.entry(drop.id).or_insert(-elapsed_ms);
            let before = *age;
            *age += elapsed_ms.max(0.0);
            if before < TOSS_MS && *age >= TOSS_MS {
                landed += 1;
            }
            if before >= TOSS_MS {
                let share = 1.0 - (-elapsed_ms.max(0.0) / GLIDE_MS).exp();
                let seen = self
                    .shown
                    .entry(drop.id)
                    .or_insert((drop.at, drop.elevation));
                seen.0.x += (drop.at.x - seen.0.x) * share;
                seen.0.y += (drop.at.y - seen.0.y) * share;
                seen.1 += (drop.elevation - seen.1) * share;
                let (at, elevation) = *seen;
                self.follow(drop.id, at, elevation);
            }
        }
        landed
    }

    /// Notes where a landed heap is: while the magnet moves it the trail grows, and once it rests
    /// the trail drains.
    fn follow(&mut self, id: u64, now: GridPoint, elevation: f64) {
        let keep = TRAIL_MAX + 1;
        let trail = self.trails.entry(id).or_default();
        let moved = trail
            .front()
            .is_none_or(|(at, _)| (at.x - now.x).hypot(at.y - now.y) > 1e-3);
        if moved {
            trail.push_front((now, elevation));
            trail.truncate(keep);
        } else {
            trail.pop_back();
        }
    }

    /// Where a landed `drop` is drawn, and at what elevation: its simulated place, glided to.
    pub(crate) fn shown(&self, drop: &Drop) -> (GridPoint, f64) {
        self.shown
            .get(&drop.id)
            .copied()
            .unwrap_or((drop.at, drop.elevation))
    }

    /// Where heap `id` just was, newest first, excluding where it is now: the ghosts of its trail.
    pub(crate) fn trail(&self, id: u64) -> impl Iterator<Item = &(GridPoint, f64)> {
        self.trails
            .get(&id)
            .into_iter()
            .flat_map(|trail| trail.iter().skip(1))
    }

    /// How long heap `id` has been on the ground; `0.0` for one it does not hold.
    pub(crate) fn age(&self, id: u64) -> f64 {
        self.ages.get(&id).copied().unwrap_or(0.0)
    }
}

#[cfg(test)]
#[path = "drop_view.test.rs"]
mod tests;
