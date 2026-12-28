use std::collections::HashMap;

use iso::combat::{Helper, HelperAct, WORK_LANDS, WORK_TICKS};
use iso::projection::GridPoint;

use super::gait::Gait;

/// The column of the trade's sheet the work lands on, and the last one.
const LANDING_POSE: usize = 2;
const LAST_POSE: usize = 4;

/// How a helper is drawn this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct HelperPose {
    /// Whether it is drawn from the sheet of its trade and not from the walk.
    pub(crate) works: bool,
    pub(crate) facing: usize,
    pub(crate) pose: usize,
}

/// The animation of every helper on show, by id.
#[derive(Debug, Default)]
pub(crate) struct HelperViews {
    views: HashMap<u64, Gait>,
}

/// The column of the sheet of its trade `ticks` into the work: wind-up, the throw or the hit, the way back.
pub(crate) fn work_pose(ticks: u32) -> usize {
    if ticks < WORK_LANDS {
        return (ticks as usize * LANDING_POSE) / WORK_LANDS as usize;
    }
    let after = (ticks - WORK_LANDS) as usize * (LAST_POSE - LANDING_POSE + 1);
    (LANDING_POSE + after / (WORK_TICKS - WORK_LANDS + 1) as usize).min(LAST_POSE)
}

impl HelperViews {
    /// Takes one frame of `helper`, drawn at `at` and `size` times the player, and answers with its pose.
    pub(crate) fn advance(
        &mut self,
        helper: &Helper,
        at: GridPoint,
        (size, elapsed_ms): (f64, f64),
    ) -> HelperPose {
        let gait = self
            .views
            .entry(helper.id)
            .or_insert_with(|| Gait::new(helper.id, helper.heading, at));
        let moved = gait.step(helper.heading, at, elapsed_ms);
        let (works, pose) = match helper.act {
            HelperAct::Working(ticks) => (true, work_pose(ticks)),
            HelperAct::Following if moved > 1e-4 => (false, gait.stride(moved, size)),
            HelperAct::Following => (false, 0),
        };
        HelperPose {
            works,
            facing: gait.facing(),
            pose,
        }
    }

    /// Drops the view of whoever is not among `helpers` any more.
    pub(crate) fn keep(&mut self, helpers: &[Helper]) {
        self.views
            .retain(|id, _| helpers.iter().any(|helper| helper.id == *id));
    }
}

#[cfg(test)]
#[path = "helper_view.test.rs"]
mod tests;
