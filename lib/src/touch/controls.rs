//! The touch controls' state machine: one floating stick and its gestures.

use iso::projection::GridPoint;
use macroquad::prelude::*;

use super::layout::TouchLayout;
use super::stick::{clamp_offset, stick_reading};

/// How long the stick must rest in its dead zone before it gathers, in milliseconds.
pub(crate) const HOLD_MS: f64 = 300.0;

/// The longest a second finger may stay down and still be a swipe (a throw), in milliseconds.
pub(crate) const SWIPE_MS: f64 = 350.0;
/// How far the second finger must travel from where it landed to be a swipe, in pixels.
pub(crate) const SWIPE_MIN_PX: f32 = 36.0;
/// How long a second finger must stay put before it counts as a held jump, in milliseconds.
pub(crate) const JUMP_DECIDE_MS: f64 = 90.0;

/// The lifecycle phase of one touch, mirroring macroquad's `TouchPhase` without it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RawTouchPhase {
    Started,
    Stationary,
    Moved,
    Ended,
    Cancelled,
}

/// One touch as the state machine sees it, in screen pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RawTouch {
    pub(crate) id: u64,
    pub(crate) phase: RawTouchPhase,
    pub(crate) x: f32,
    pub(crate) y: f32,
}

/// What the touch controls produced this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct TouchFrame {
    pub(crate) walk: GridPoint,
    pub(crate) magnitude: f64,
    pub(crate) run: bool,
    pub(crate) jump_pressed: bool,
    /// Whether a jump touch is still down: true on the frame it fires too.
    pub(crate) jump_held: bool,
    pub(crate) gather_held: bool,
}

/// Where the stick is drawn this frame and what it is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StickView {
    pub(crate) center: (f32, f32),
    pub(crate) knob: (f32, f32),
    pub(crate) radius: f32,
    pub(crate) knob_radius: f32,
    pub(crate) active: bool,
    pub(crate) run: bool,
    pub(crate) gathering: bool,
}

/// What two fingers asked of the camera this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CameraGesture {
    /// Whether two fingers are down on the camera.
    pub(crate) active: bool,
    /// How far their midpoint moved this frame, in pixels.
    pub(crate) pan: (f32, f32),
    /// The ratio of their distance now to last frame.
    pub(crate) pinch: f32,
}

impl Default for CameraGesture {
    fn default() -> Self {
        Self {
            active: false,
            pan: (0.0, 0.0),
            pinch: 1.0,
        }
    }
}

/// The two fingers that hold the camera.
#[derive(Clone, Copy, Debug)]
struct Pinch {
    ids: (u64, u64),
    mid: (f32, f32),
    dist: f32,
    /// Where and when the second finger landed, in case it turns out to be a swipe.
    second_start: (f32, f32),
    second_ms: f64,
    /// The stick the first finger held, given back if the second finger swipes.
    stick: Stick,
}

/// The second finger while the stick pushes: a tap or a short rest jumps, a swipe throws.
#[derive(Clone, Copy, Debug)]
struct Second {
    id: u64,
    start: (f32, f32),
    started_ms: f64,
    swiping: bool,
    jumped: bool,
}

/// The finger that drives the stick.
#[derive(Clone, Copy, Debug)]
struct Stick {
    id: u64,
    center: (f32, f32),
    finger: (f32, f32),
    still_since_ms: f64,
}

/// The touch controls: visibility, the stick finger, the jump touches and the inventory block.
pub(crate) struct TouchControls {
    visible: bool,
    stick: Option<Stick>,
    run_active: bool,
    gathering: bool,
    /// The id of the touch that fired the jump while it is down, so the jump can be held.
    jump_touch: Option<u64>,
    /// The inventory button's rect: touches inside it neither jump nor place the stick.
    jump_block: Option<Rect>,
    /// Rectangles of other menus on screen: touches inside neither jump nor place the stick.
    ui_blocks: Vec<Rect>,
    /// The two fingers dragging or pinching the camera, once a second finger lands on an idle stick.
    pinch: Option<Pinch>,
    camera: CameraGesture,
    /// The offset of a flick that has just ended, from where the finger landed to where it left,
    /// until the game takes it.
    flicked: Option<(f32, f32)>,
    second: Option<Second>,
}

const STICK_FILL: Color = Color::from_rgba(255, 255, 255, 28);
const STICK_RING: Color = Color::from_rgba(255, 255, 255, 110);
const KNOB_IDLE: Color = Color::from_rgba(255, 255, 255, 170);
const KNOB_RUN: Color = Color::from_rgba(255, 150, 60, 220);

impl TouchControls {
    /// `coarse_pointer` is the platform hint (false on the desktop); the first touch flips it on
    /// for the rest of the process.
    pub(crate) fn new(coarse_pointer: bool) -> Self {
        Self {
            visible: coarse_pointer,
            stick: None,
            run_active: false,
            gathering: false,
            jump_touch: None,
            jump_block: None,
            ui_blocks: Vec::new(),
            pinch: None,
            camera: CameraGesture::default(),
            flicked: None,
            second: None,
        }
    }

    /// The swipe that ended since the last call, if any: the second finger travelled at least
    /// [`SWIPE_MIN_PX`] and lifted within [`SWIPE_MS`]. The offset, in screen pixels, runs from where
    /// it landed to where it left.
    pub(crate) fn take_flick(&mut self) -> Option<(f32, f32)> {
        self.flicked.take()
    }

    /// What two fingers asked of the camera in the last update.
    pub(crate) fn camera_gesture(&self) -> CameraGesture {
        self.camera
    }

    /// Follows the two camera fingers; false once either has lifted.
    fn follow_pinch(&mut self, touches: &[RawTouch], now_ms: f64) -> bool {
        let Some(pinch) = self.pinch else {
            return false;
        };
        let find = |id: u64| {
            touches.iter().find(|t| {
                t.id == id && !matches!(t.phase, RawTouchPhase::Ended | RawTouchPhase::Cancelled)
            })
        };
        let (Some(a), Some(b)) = (find(pinch.ids.0), find(pinch.ids.1)) else {
            self.pinch = None;
            let ended = touches.iter().find(|t| t.id == pinch.ids.1);
            if let (Some(first), Some(second)) = (find(pinch.ids.0), ended)
                && let Some(offset) =
                    swipe_offset(pinch.second_start, pinch.second_ms, second, now_ms)
            {
                self.flicked = Some(offset);
                self.stick = Some(Stick {
                    finger: (first.x, first.y),
                    ..pinch.stick
                });
            }
            return false;
        };
        let mid = ((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
        let dist = (a.x - b.x).hypot(a.y - b.y).max(1.0);
        self.camera = CameraGesture {
            active: true,
            pan: (mid.0 - pinch.mid.0, mid.1 - pinch.mid.1),
            pinch: dist / pinch.dist,
        };
        self.pinch = Some(Pinch { mid, dist, ..pinch });
        true
    }

    /// Hands the stick finger and a second finger that landed on the idle stick to the camera.
    fn begin_pinch(&mut self, layout: &TouchLayout, touches: &[RawTouch], now_ms: f64) {
        let Some(stick) = self.stick else {
            return;
        };
        let Some(first) = touches.iter().find(|t| t.id == stick.id) else {
            return;
        };
        let idle = stick_reading(
            f64::from(first.x - stick.center.0),
            f64::from(first.y - stick.center.1),
            f64::from(layout.radius),
            false,
        )
        .magnitude
            == 0.0;
        let second = touches.iter().find(|t| {
            t.phase == RawTouchPhase::Started && t.id != stick.id && !self.jump_blocked(t)
        });
        let (true, Some(second)) = (idle, second) else {
            return;
        };
        self.stick = None;
        self.run_active = false;
        self.gathering = false;
        self.pinch = Some(Pinch {
            second_start: (second.x, second.y),
            second_ms: now_ms,
            stick,
            ids: (first.id, second.id),
            mid: ((first.x + second.x) / 2.0, (first.y + second.y) / 2.0),
            dist: (first.x - second.x).hypot(first.y - second.y).max(1.0),
        });
    }

    /// Whether the controls are shown: either the platform reports a coarse pointer, or the player
    /// has touched the screen at least once.
    pub(crate) fn visible(&self) -> bool {
        self.visible
    }

    /// The rect the game paints the inventory button in: a touch inside it neither jumps nor places
    /// the stick — the game's inventory toggle is what it is for.
    pub(crate) fn set_jump_block(&mut self, rect: Option<Rect>) {
        self.jump_block = rect;
    }

    /// The rectangles of the menus drawn over the game (the editor's): touches inside them belong
    /// to the menu, never to the stick.
    pub(crate) fn set_ui_blocks(&mut self, blocks: Vec<Rect>) {
        self.ui_blocks = blocks;
    }

    /// Whether `touch` lands on the inventory button's rect or on a menu.
    fn jump_blocked(&self, touch: &RawTouch) -> bool {
        let at = Vec2::new(touch.x, touch.y);
        self.jump_block.is_some_and(|rect| rect.contains(at))
            || self.ui_blocks.iter().any(|rect| rect.contains(at))
    }

    /// Advances the controls with this frame's touches at `now_ms` and returns what they ask for.
    pub(crate) fn update(
        &mut self,
        width: f32,
        height: f32,
        touches: &[RawTouch],
        now_ms: f64,
    ) -> TouchFrame {
        let layout = TouchLayout::new(width, height);
        if !touches.is_empty() {
            self.visible = true;
        }

        self.camera = CameraGesture::default();
        if self.follow_pinch(touches, now_ms) {
            self.run_active = false;
            self.gathering = false;
            return TouchFrame::default();
        }
        let mut jump_pressed = false;
        if self.stick.is_none()
            && self.pinch.is_none()
            && let Some(touch) = touches.iter().find(|t| t.phase == RawTouchPhase::Started)
            && !self.jump_blocked(touch)
        {
            self.stick = Some(Stick {
                id: touch.id,
                center: (touch.x, touch.y),
                finger: (touch.x, touch.y),
                still_since_ms: now_ms,
            });
        }

        self.begin_pinch(&layout, touches, now_ms);
        let Some(mut stick) = self.stick else {
            self.second = None;
            self.run_active = false;
            self.gathering = false;
            return TouchFrame {
                jump_held: self.jump_held(touches),
                ..TouchFrame::default()
            };
        };
        let live = touches.iter().find(|t| {
            t.id == stick.id && !matches!(t.phase, RawTouchPhase::Ended | RawTouchPhase::Cancelled)
        });
        let Some(touch) = live else {
            self.second = None;
            self.stick = None;
            self.run_active = false;
            self.gathering = false;
            return TouchFrame {
                jump_held: self.jump_held(touches),
                ..TouchFrame::default()
            };
        };

        stick.finger = (touch.x, touch.y);
        let pushed = stick_reading(
            f64::from(stick.finger.0 - stick.center.0),
            f64::from(stick.finger.1 - stick.center.1),
            f64::from(layout.radius),
            self.run_active,
        );
        let tapped = self.follow_second(touches, now_ms);
        jump_pressed |= tapped;
        if pushed.magnitude > 0.0 {
            stick.still_since_ms = now_ms;
            if self.second.is_none()
                && let Some(touch) = touches.iter().find(|t| {
                    t.phase == RawTouchPhase::Started && t.id != stick.id && !self.jump_blocked(t)
                })
            {
                self.second = Some(Second {
                    id: touch.id,
                    start: (touch.x, touch.y),
                    started_ms: now_ms,
                    swiping: false,
                    jumped: false,
                });
            }
        }

        let gathering = now_ms - stick.still_since_ms >= HOLD_MS;
        self.stick = Some(stick);
        self.run_active = pushed.run;
        self.gathering = gathering;
        TouchFrame {
            walk: pushed.walk,
            magnitude: pushed.magnitude,
            run: pushed.run,
            jump_pressed,
            jump_held: self.jump_held(touches) || tapped,
            gather_held: gathering,
        }
    }

    /// Follows the second finger of a pushed stick: a tap, or a rest of [`JUMP_DECIDE_MS`], is a
    /// jump; travelling [`SWIPE_MIN_PX`] makes it a swipe, which throws when it lifts. Returns
    /// whether a jump fires this frame.
    fn follow_second(&mut self, touches: &[RawTouch], now_ms: f64) -> bool {
        let Some(mut second) = self.second else {
            return false;
        };
        let touch = touches.iter().find(|t| t.id == second.id);
        let live =
            touch.filter(|t| !matches!(t.phase, RawTouchPhase::Ended | RawTouchPhase::Cancelled));
        let at = touch.map_or(second.start, |t| (t.x, t.y));
        let travelled = (at.0 - second.start.0).hypot(at.1 - second.start.1);
        let mut jump = false;
        if live.is_some() {
            second.swiping |= travelled >= SWIPE_MIN_PX;
            if !second.swiping && !second.jumped && now_ms - second.started_ms >= JUMP_DECIDE_MS {
                second.jumped = true;
                self.jump_touch = Some(second.id);
                jump = true;
            }
            self.second = Some(second);
            return jump;
        }
        self.second = None;
        let cancelled = touch.is_some_and(|t| t.phase == RawTouchPhase::Cancelled);
        if second.swiping || travelled >= SWIPE_MIN_PX {
            if !cancelled
                && let Some(offset) = swipe_offset(
                    second.start,
                    second.started_ms,
                    touch.unwrap_or(&RawTouch {
                        id: second.id,
                        phase: RawTouchPhase::Ended,
                        x: at.0,
                        y: at.1,
                    }),
                    now_ms,
                )
            {
                self.flicked = Some(offset);
            }
        } else if !second.jumped && !cancelled {
            self.jump_touch = Some(second.id);
            jump = true;
        }
        jump
    }

    /// Whether the jump touch fired by the controls is still down.
    fn jump_held(&self, touches: &[RawTouch]) -> bool {
        self.jump_touch.is_some_and(|id| {
            touches.iter().any(|t| {
                t.id == id && !matches!(t.phase, RawTouchPhase::Ended | RawTouchPhase::Cancelled)
            })
        })
    }

    /// Where the stick is drawn: under the finger while one is down, resting in the corner
    /// otherwise.
    pub(crate) fn view(&self, width: f32, height: f32) -> StickView {
        let layout = TouchLayout::new(width, height);
        let (center, knob, active) = match self.stick {
            Some(stick) => {
                let (dx, dy) = (
                    stick.finger.0 - stick.center.0,
                    stick.finger.1 - stick.center.1,
                );
                let (kx, ky) = clamp_offset(f64::from(dx), f64::from(dy), f64::from(layout.radius));
                (
                    stick.center,
                    (stick.center.0 + kx as f32, stick.center.1 + ky as f32),
                    true,
                )
            }
            None => (layout.rest, layout.rest, false),
        };
        StickView {
            center,
            knob,
            radius: layout.radius,
            knob_radius: layout.knob_radius,
            active,
            run: self.run_active,
            gathering: self.gathering,
        }
    }

    /// Paints the plain stick, for when the UI kit is missing.
    pub(crate) fn draw(&self) {
        if !self.visible {
            return;
        }
        let view = self.view(screen_width(), screen_height());
        if !view.active {
            return;
        }
        let (cx, cy) = view.center;
        draw_circle(cx, cy, view.radius, STICK_FILL);
        draw_circle_lines(cx, cy, view.radius, 2.0, STICK_RING);
        let knob = if view.run { KNOB_RUN } else { KNOB_IDLE };
        draw_circle(view.knob.0, view.knob.1, view.knob_radius, knob);
    }
}

/// The offset of a swipe of `touch` that landed at `start` at `started_ms`, if it travelled far
/// enough and was quick enough.
fn swipe_offset(
    start: (f32, f32),
    started_ms: f64,
    touch: &RawTouch,
    now_ms: f64,
) -> Option<(f32, f32)> {
    let offset = (touch.x - start.0, touch.y - start.1);
    let quick = now_ms - started_ms <= SWIPE_MS;
    (quick && offset.0.hypot(offset.1) >= SWIPE_MIN_PX).then_some(offset)
}

#[cfg(test)]
#[path = "controls.test.rs"]
mod tests;
