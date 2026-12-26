/// The shares of the screen's size the scene is drawn at, from the sharpest to the softest.
pub const SCALE_STEPS: [f32; 3] = [1.0, 0.85, 0.72];

/// A frame longer than this, in milliseconds, missed a refresh of a 60 Hz display.
pub const MISSED_FRAME_MS: f64 = 23.0;

/// A frame this long or longer is a page that was not running, not a slow frame.
pub const HIDDEN_FRAME_MS: f64 = 250.0;

/// Frames watched before the scale is reconsidered: two seconds at 60 fps.
pub const WINDOW_FRAMES: u32 = 120;

/// Missed frames in one window that make the scene one step softer.
pub const MISSES_TO_DROP: u32 = 6;

/// Clean windows in a row before the scene tries one step sharper.
pub const CALM_WINDOWS_TO_RISE: u32 = 6;

/// The most clean windows to wait for after a sharper step was lost again.
pub const MAX_CALM_WINDOWS: u32 = 48;

/// Picks how sharp the scene is drawn from how often the display missed a frame.
#[derive(Clone, Debug)]
pub struct RenderScale {
    /// The index into `SCALE_STEPS` in use.
    level: usize,
    /// Frames seen in the current window.
    frames: u32,
    /// Missed frames in the current window.
    misses: u32,
    /// Clean windows in a row.
    calm_windows: u32,
    /// Clean windows to wait before trying a sharper step.
    calm_needed: u32,
    /// Whether the last step was a try at a sharper scale that has not yet held for a window.
    probing: bool,
}

impl Default for RenderScale {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderScale {
    /// Starts at full sharpness.
    pub fn new() -> Self {
        Self {
            level: 0,
            frames: 0,
            misses: 0,
            calm_windows: 0,
            calm_needed: CALM_WINDOWS_TO_RISE,
            probing: false,
        }
    }

    /// The share of the screen's size the scene is drawn at now.
    pub fn scale(&self) -> f32 {
        SCALE_STEPS[self.level]
    }

    /// Counts a frame of `frame_ms` and returns the scale to draw the next one at.
    pub fn observe(&mut self, frame_ms: f64) -> f32 {
        if frame_ms >= HIDDEN_FRAME_MS {
            return self.scale();
        }
        self.frames += 1;
        if frame_ms > MISSED_FRAME_MS {
            self.misses += 1;
        }
        if self.frames >= WINDOW_FRAMES {
            self.close_window();
        }
        self.scale()
    }

    /// Decides from the finished window whether to go softer, sharper or stay, and starts the next window.
    fn close_window(&mut self) {
        if self.misses >= MISSES_TO_DROP {
            if self.probing {
                self.calm_needed = (self.calm_needed * 2).min(MAX_CALM_WINDOWS);
            }
            self.level = (self.level + 1).min(SCALE_STEPS.len() - 1);
            self.calm_windows = 0;
            self.probing = false;
        } else if self.misses == 0 {
            if self.probing {
                self.probing = false;
                self.calm_needed = CALM_WINDOWS_TO_RISE;
            }
            self.calm_windows += 1;
            if self.calm_windows >= self.calm_needed && self.level > 0 {
                self.level -= 1;
                self.calm_windows = 0;
                self.probing = true;
            }
        } else {
            self.calm_windows = 0;
        }
        self.frames = 0;
        self.misses = 0;
    }
}

#[cfg(test)]
#[path = "render_scale.test.rs"]
mod tests;
