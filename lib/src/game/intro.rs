//! The opening shot: the world fades in from the loading screen's picture while the camera pulls
//! back from the crashed ship and the monkey, with the controls and the HUD away.

/// How long the shot lasts, in milliseconds.
pub(crate) const DURATION_MS: f32 = 5200.0;

/// How long the fade from the loading screen's picture takes.
pub(crate) const FADE_MS: f32 = 1200.0;

/// How far in the camera starts, as a share of its normal zoom.
pub(crate) const START_ZOOM: f32 = 1.9;

/// The widest the shot starts, on a screen too narrow to hold the monkey and the ship closer.
const MIN_START_ZOOM: f32 = 0.75;

/// How long the shot runs before a tap can cut it short, and how much faster it runs after one.
const SKIP_AFTER_MS: f32 = 900.0;
const SKIP_SPEED: f32 = 3.0;

/// The opening shot, `elapsed` milliseconds in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Intro {
    elapsed: f32,
    held: bool,
    start_zoom: f32,
}

impl Intro {
    pub(crate) fn new() -> Self {
        Self {
            elapsed: 0.0,
            held: false,
            start_zoom: START_ZOOM,
        }
    }

    /// The shot stopped `elapsed` milliseconds in, as a scripted scene photographs it.
    pub(crate) fn held(elapsed: f32) -> Self {
        Self {
            elapsed: elapsed.clamp(0.0, DURATION_MS),
            held: true,
            start_zoom: START_ZOOM,
        }
    }

    /// Keeps the starting zoom no closer than `fit`, the zoom at which the monkey and the ship
    /// still both fit on screen (a narrow screen starts wider than the normal view and pushes in).
    pub(crate) fn fit(&mut self, fit: f32) {
        self.start_zoom = START_ZOOM.min(fit).max(MIN_START_ZOOM);
    }

    /// Runs the shot a frame of `frame_ms`; a tap after the first moments runs it faster.
    pub(crate) fn advance(&mut self, frame_ms: f64, tapped: bool) {
        if self.held {
            return;
        }
        let speed = if tapped && self.elapsed >= SKIP_AFTER_MS {
            SKIP_SPEED
        } else {
            1.0
        };
        self.elapsed = (self.elapsed + frame_ms as f32 * speed).min(DURATION_MS);
    }

    pub(crate) fn is_done(&self) -> bool {
        !self.held && self.elapsed >= DURATION_MS
    }

    /// The camera's zoom over its normal one: starts close and settles with an ease-out.
    pub(crate) fn zoom_factor(&self) -> f32 {
        let left = 1.0 - (self.elapsed / DURATION_MS).clamp(0.0, 1.0);
        1.0 + (self.start_zoom - 1.0) * left * left * left
    }

    /// How far the camera still sits between the monkey and the ship rather than on the monkey,
    /// from 1 down to 0, a little slower than the zoom.
    pub(crate) fn framing(&self) -> f32 {
        let left = 1.0 - (self.elapsed / DURATION_MS).clamp(0.0, 1.0);
        left * left
    }

    /// How much of the loading screen's picture is still over the world, from 1 down to 0.
    pub(crate) fn veil(&self) -> f32 {
        let t = (self.elapsed / FADE_MS).clamp(0.0, 1.0);
        1.0 - t * t * (3.0 - 2.0 * t)
    }
}

#[cfg(test)]
#[path = "intro.test.rs"]
mod tests;
