use std::collections::HashMap;

use iso::combat::{Helper, HelperAct, WORK_LANDS, WORK_TICKS};
use iso::player::physics::{
    PlayerRenderPosition, get_player_climb_progress, get_player_jump_phase, is_player_skidding,
};
use iso::projection::GridPoint;
use iso::scene_order::PlayerSheet;

use crate::player::body_motion::{BodyMoment, BodyMotion, BodyScale};
use crate::player::player_view::{PlayerAnimation, PlayerMoment, PlayerSheets};

/// The column of the trade's sheet the work lands on, and the last one.
const LANDING_POSE: usize = 2;
const LAST_POSE: usize = 4;
/// How many facings the player's animation tells apart.
const FACINGS: usize = iso::player::PLAYER_FACINGS.len();

/// How a helper is drawn this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct HelperPose {
    /// The sheet of the player's own it is posed after; `None` draws it at its trade.
    pub(crate) sheet: Option<PlayerSheet>,
    pub(crate) facing: usize,
    pub(crate) pose: usize,
    /// How its body is squashed by a jump or a landing.
    pub(crate) scale: BodyScale,
}

/// The animation of one helper between frames, the very one of the player, and where it was drawn.
#[derive(Clone, Copy, Debug)]
struct HelperView {
    animation: PlayerAnimation,
    body: BodyMotion,
    drawn_at: GridPoint,
}

/// The animation of every helper on show, by id.
#[derive(Debug, Default)]
pub(crate) struct HelperViews {
    views: HashMap<u64, HelperView>,
}

/// The column of the sheet of its trade `ticks` into the work: wind-up, the throw or the hit, the way back.
pub(crate) fn work_pose(ticks: u32) -> usize {
    if ticks < WORK_LANDS {
        return (ticks as usize * LANDING_POSE) / WORK_LANDS as usize;
    }
    let after = (ticks - WORK_LANDS) as usize * (LAST_POSE - LANDING_POSE + 1);
    (LANDING_POSE + after / (WORK_TICKS - WORK_LANDS + 1) as usize).min(LAST_POSE)
}

/// The row of a sheet of `rows` facings that shows `facing`, one of the player's.
pub(crate) const fn row_of(facing: usize, rows: usize) -> usize {
    facing * rows / FACINGS
}

impl HelperViews {
    /// Takes one frame of `helper`, drawn at `shown` and `alpha` of the way between two ticks.
    pub(crate) fn advance(
        &mut self,
        helper: &Helper,
        (shown, alpha): (PlayerRenderPosition, f64),
        (sheets, elapsed_ms): (PlayerSheets, f64),
    ) -> HelperPose {
        let at = GridPoint {
            x: shown.x,
            y: shown.y,
        };
        let view = self.views.entry(helper.id).or_insert_with(|| HelperView {
            animation: PlayerAnimation::default(),
            body: BodyMotion::default(),
            drawn_at: at,
        });
        let moved = (at.x - view.drawn_at.x).hypot(at.y - view.drawn_at.y);
        view.drawn_at = at;
        let body = &helper.body;
        let climbing = get_player_climb_progress(body, alpha);
        let posed = view.animation.advance(
            PlayerMoment {
                climbing,
                motion: body.motion,
                direction: body
                    .climb
                    .as_ref()
                    .map_or(helper.heading, |climb| climb.direction),
                moved,
                jump_phase: get_player_jump_phase(body),
                flip: None,
                elapsed_ms,
                gather: None,
            },
            sheets,
        );
        let (velocity, before) = (body.velocity, body.previous.velocity);
        let stance = view.body.advance(BodyMoment {
            motion: body.motion,
            speed: velocity.x.hypot(velocity.y),
            velocity,
            acceleration: GridPoint {
                x: velocity.x - before.x,
                y: velocity.y - before.y,
            },
            skidding: is_player_skidding(body),
            walked: view.animation.walked(),
            vertical_speed: body.vertical_speed,
            climbing,
            elapsed_ms,
            jumps: body.feedback.jumps,
            landings: body.feedback.landings,
            impact: body.feedback.impact,
        });
        let (sheet, pose) = match helper.act {
            HelperAct::Working(ticks) => (None, work_pose(ticks)),
            HelperAct::Following => (Some(posed.sheet), posed.pose),
        };
        HelperPose {
            sheet,
            facing: posed.facing,
            pose,
            scale: stance.scale,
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
