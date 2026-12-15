//! The opening shot: the world fades in from the loading screen's picture while the camera starts
//! very far out and closes in, step by step, to its normal zoom, with the controls and the HUD away.

/// How long the shot lasts, in milliseconds.
pub(crate) const DURATION_MS: f32 = 2000.0;

/// How long the fade from the loading screen's picture takes.
pub(crate) const FADE_MS: f32 = 1200.0;

/// How far out the camera starts, as a share of its normal zoom.
pub(crate) const START_ZOOM: f32 = 0.6;

/// How long the blur the mode choice left over the world takes to clear, from the shot's start.
pub(crate) const BLUR_MS: f32 = 1400.0;

/// How long the shot runs before a tap can cut it short, and how much faster it runs after one.
const SKIP_AFTER_MS: f32 = 900.0;
const SKIP_SPEED: f32 = 3.0;

/// The opening shot, `elapsed` milliseconds in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Intro {
    elapsed: f32,
    held: bool,
}

impl Intro {
    pub(crate) fn new() -> Self {
        Self {
            elapsed: 0.0,
            held: false,
        }
    }

    /// The shot stopped `elapsed` milliseconds in, as a scripted scene photographs it.
    pub(crate) fn held(elapsed: f32) -> Self {
        Self {
            elapsed: elapsed.clamp(0.0, DURATION_MS),
            held: true,
        }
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

    /// The camera's zoom over its normal one: starts far out and closes in, evenly in scale
    /// and easing out as it nears the normal view.
    pub(crate) fn zoom_factor(&self) -> f32 {
        let left = 1.0 - (self.elapsed / DURATION_MS).clamp(0.0, 1.0);
        START_ZOOM.powf(left * left)
    }

    /// How much of the mode choice's blur is still on the world, from 1 down to 0: it clears
    /// smoothly as the camera closes in. A held shot carries none.
    pub(crate) fn blur_share(&self) -> f32 {
        if self.held {
            return 0.0;
        }
        let t = (self.elapsed / BLUR_MS).clamp(0.0, 1.0);
        1.0 - t * t * (3.0 - 2.0 * t)
    }

    /// How much of the loading screen's picture is still over the world, from 1 down to 0.
    pub(crate) fn veil(&self) -> f32 {
        if !self.held {
            return 0.0;
        }
        let t = (self.elapsed / FADE_MS).clamp(0.0, 1.0);
        1.0 - t * t * (3.0 - 2.0 * t)
    }
}

#[cfg(test)]
#[path = "intro.test.rs"]
mod tests;
