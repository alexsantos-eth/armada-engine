//! The look-around camera: the player pans or zooms the world's camera and it springs back with a
//! bounce. Left alone for a few seconds, it also breathes: a very slow, tiny drift.

use macroquad::prelude::*;

/// How far the view may be zoomed out and in.
pub(crate) const MIN_ZOOM: f32 = 0.6;
pub(crate) const MAX_ZOOM: f32 = 2.2;
/// How far the view may be dragged, as a share of the screen's width and height.
pub(crate) const PAN_LIMIT: f32 = 0.3;
/// How long after the last wheel notch the zoom counts as held, in milliseconds.
pub(crate) const WHEEL_HOLD_MS: f64 = 350.0;
/// Natural frequency of the return spring, in radians per second.
const SPRING_RATE: f32 = 13.0;
/// Damping ratio of the return spring: below one it overshoots, which is the bounce.
const SPRING_DAMPING: f32 = 0.62;
/// Damping ratio of the zoom's spring: it bounces as the pan does.
const ZOOM_DAMPING: f32 = 0.62;
/// The longest integration step, in seconds.
const SUBSTEP: f32 = 0.004;
/// The fastest a release may throw the view, in pixels per second.
const MAX_FLING: f32 = 900.0;
/// The fastest a release may throw the zoom, in zoom units per second.
const MAX_ZOOM_FLING: f32 = 1.2;

/// How long the player must leave the game alone before the camera starts to drift, in milliseconds.
pub(crate) const IDLE_DELAY_MS: f64 = 4000.0;
/// How long the drift takes to fade in, in seconds.
const DRIFT_FADE_IN: f32 = 4.0;
/// How long the drift takes to fade out once the player acts again, in seconds.
const DRIFT_FADE_OUT: f32 = 0.5;
/// The drift's reach, as a share of the screen's width and height.
const DRIFT_REACH: (f32, f32) = (0.015, 0.010);
/// The drift's periods along x and y, in seconds: slow and unequal so it never looks like a loop.
const DRIFT_PERIOD: (f32, f32) = (11.0, 15.0);
/// How far the drift breathes the zoom in and out, as a fraction of it.
const DRIFT_ZOOM: f32 = 0.018;
/// The zoom drift's period, in seconds.
const DRIFT_ZOOM_PERIOD: f32 = 9.0;

/// What the player asked of the camera this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CameraInput {
    /// How far the view was dragged this frame, in pixels.
    pub(crate) pan: (f32, f32),
    pub(crate) pan_held: bool,
    /// The factor the zoom is multiplied by this frame.
    pub(crate) zoom_factor: f32,
    pub(crate) zoom_held: bool,
    /// Whether the player is doing nothing at all and no menu or shot covers the game.
    pub(crate) idle: bool,
}

impl Default for CameraInput {
    fn default() -> Self {
        Self {
            pan: (0.0, 0.0),
            pan_held: false,
            zoom_factor: 1.0,
            zoom_held: false,
            idle: false,
        }
    }
}

/// The view's offset and zoom, held while dragged and sprung back to rest on release.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CameraRig {
    offset: (f32, f32),
    velocity: (f32, f32),
    zoom: f32,
    zoom_velocity: f32,
    /// Milliseconds the player has left the game alone.
    quiet_ms: f64,
    /// How much of the drift shows, from 0 to 1.
    drift_gain: f32,
    /// Seconds the drift has run, from the moment it started.
    drift_clock: f32,
}

impl Default for CameraRig {
    fn default() -> Self {
        Self {
            offset: (0.0, 0.0),
            velocity: (0.0, 0.0),
            zoom: 1.0,
            zoom_velocity: 0.0,
            quiet_ms: 0.0,
            drift_gain: 0.0,
            drift_clock: 0.0,
        }
    }
}

/// One step of a damped spring towards `target`.
fn spring(x: f32, v: f32, target: f32, dt: f32, damping: f32) -> (f32, f32) {
    let accel = -SPRING_RATE * SPRING_RATE * (x - target) - 2.0 * damping * SPRING_RATE * v;
    let v = v + accel * dt;
    (x + v * dt, v)
}

/// `x` and `v` sprung towards `target` for `seconds`, settling exactly once they are close.
fn spring_for(
    mut x: f32,
    mut v: f32,
    target: f32,
    seconds: f32,
    rest: f32,
    damping: f32,
) -> (f32, f32) {
    let mut left = seconds;
    while left > 0.0 {
        let dt = left.min(SUBSTEP);
        (x, v) = spring(x, v, target, dt, damping);
        left -= dt;
    }
    if (x - target).abs() < rest && v.abs() < rest * 8.0 {
        return (target, 0.0);
    }
    (x, v)
}

impl CameraRig {
    /// The zoom now, with the idle breathing.
    pub(crate) fn zoom(&self) -> f32 {
        self.zoom * self.drift_zoom()
    }

    /// The offset now, in pixels, with the idle drift. `size` is the screen's.
    pub(crate) fn offset(&self, size: (f32, f32)) -> (f32, f32) {
        let (dx, dy) = self.drift(size);
        (self.offset.0 + dx, self.offset.1 + dy)
    }

    /// The idle drift's offset, in pixels.
    fn drift(&self, size: (f32, f32)) -> (f32, f32) {
        let turn = std::f32::consts::TAU;
        let wave = |period: f32, phase: f32| (self.drift_clock / period * turn + phase).sin();
        (
            self.drift_gain * size.0 * DRIFT_REACH.0 * wave(DRIFT_PERIOD.0, 0.0),
            self.drift_gain * size.1 * DRIFT_REACH.1 * wave(DRIFT_PERIOD.1, 1.3),
        )
    }

    /// The idle drift's zoom factor.
    fn drift_zoom(&self) -> f32 {
        let turn = std::f32::consts::TAU;
        1.0 + self.drift_gain * DRIFT_ZOOM * (self.drift_clock / DRIFT_ZOOM_PERIOD * turn).sin()
    }

    /// Whether the view is where the player left it: not dragged, not springing back.
    fn settled(&self) -> bool {
        self.offset.0.abs() < 0.5 && self.offset.1.abs() < 0.5 && (self.zoom - 1.0).abs() < 0.002
    }

    /// Lets the drift in after `IDLE_DELAY_MS` of calm and eases it out the moment the player acts.
    fn breathe(&mut self, input: CameraInput, frame_ms: f64, seconds: f32) {
        let calm = input.idle && !input.pan_held && !input.zoom_held && self.settled();
        self.quiet_ms = if calm { self.quiet_ms + frame_ms } else { 0.0 };
        let (target, fade) = if self.quiet_ms >= IDLE_DELAY_MS {
            (1.0, DRIFT_FADE_IN)
        } else {
            (0.0, DRIFT_FADE_OUT)
        };
        let reach = (seconds / fade).min(1.0);
        let eased = self.drift_gain + (target - self.drift_gain) * reach;
        self.drift_gain = if target == 0.0 && eased < 0.01 {
            0.0
        } else {
            eased
        };
        if self.drift_gain == 0.0 {
            self.drift_clock = 0.0;
        } else {
            self.drift_clock += seconds;
        }
    }

    /// Advances the view `frame_ms` with `input` on a screen of `size` pixels.
    pub(crate) fn step(&mut self, input: CameraInput, frame_ms: f64, size: (f32, f32)) {
        let seconds = (frame_ms as f32 / 1000.0).clamp(0.0, 0.05);
        let limit = (size.0 * PAN_LIMIT, size.1 * PAN_LIMIT);
        self.breathe(input, frame_ms, seconds);
        if input.pan_held {
            let before = self.offset;
            self.offset = (
                (before.0 + input.pan.0).clamp(-limit.0, limit.0),
                (before.1 + input.pan.1).clamp(-limit.1, limit.1),
            );
            let per_second = |moved: f32| {
                if seconds > 0.0 {
                    (moved / seconds).clamp(-MAX_FLING, MAX_FLING)
                } else {
                    0.0
                }
            };
            self.velocity = (
                per_second(self.offset.0 - before.0),
                per_second(self.offset.1 - before.1),
            );
        } else {
            let (x, vx) = spring_for(
                self.offset.0,
                self.velocity.0,
                0.0,
                seconds,
                0.05,
                SPRING_DAMPING,
            );
            let (y, vy) = spring_for(
                self.offset.1,
                self.velocity.1,
                0.0,
                seconds,
                0.05,
                SPRING_DAMPING,
            );
            self.offset = (x, y);
            self.velocity = (vx, vy);
        }
        if input.zoom_held {
            let before = self.zoom;
            self.zoom = (before * input.zoom_factor).clamp(MIN_ZOOM, MAX_ZOOM);
            self.zoom_velocity = if seconds > 0.0 {
                ((self.zoom - before) / seconds).clamp(-MAX_ZOOM_FLING, MAX_ZOOM_FLING)
            } else {
                0.0
            };
        } else {
            let (zoom, velocity) = spring_for(
                self.zoom,
                self.zoom_velocity,
                1.0,
                seconds,
                0.0005,
                ZOOM_DAMPING,
            );
            self.zoom = zoom;
            self.zoom_velocity = velocity;
        }
    }
}

/// What the pointer did on the last frame, to tell a new drag from a continued one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct LookInput {
    mouse: Option<(f32, f32)>,
    wheel_ms: Option<f64>,
}

impl LookInput {
    /// The camera's input from the mouse (right or middle drag, wheel) and the two-finger gesture.
    pub(crate) fn read(
        &mut self,
        gesture: crate::touch::CameraGesture,
        frame_ms: f64,
    ) -> CameraInput {
        let mut input = CameraInput::default();
        let dragging =
            is_mouse_button_down(MouseButton::Right) || is_mouse_button_down(MouseButton::Middle);
        let (x, y) = mouse_position();
        if let Some((px, py)) = self.mouse.filter(|_| dragging) {
            input.pan = (x - px, y - py);
        }
        input.pan_held = dragging;
        self.mouse = dragging.then_some((x, y));

        let wheel = mouse_wheel().1;
        if wheel != 0.0 {
            input.zoom_factor = wheel_factor(wheel);
            self.wheel_ms = Some(0.0);
        } else if let Some(idle) = self.wheel_ms.as_mut() {
            *idle += frame_ms;
            if *idle > WHEEL_HOLD_MS {
                self.wheel_ms = None;
            }
        }
        input.zoom_held = self.wheel_ms.is_some();

        if gesture.active {
            input.pan = (input.pan.0 + gesture.pan.0, input.pan.1 + gesture.pan.1);
            input.pan_held = true;
            input.zoom_factor *= gesture.pinch;
            input.zoom_held = true;
        }
        input
    }
}

/// The zoom factor one frame of wheel travel asks for.
pub(crate) fn wheel_factor(wheel: f32) -> f32 {
    (wheel.clamp(-1.0, 1.0) * 0.09).exp()
}

#[cfg(test)]
#[path = "camera_rig.test.rs"]
mod tests;
