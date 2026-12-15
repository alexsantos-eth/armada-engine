//! The choice of how to play, over the world the load just made: the world sits blurred behind two
//! buttons (survival or creative) after the loading screen's picture fades away.

use crate::ui::{Mode, ModePicker};

/// How long the loading screen's picture takes to fade into the blurred world, in milliseconds.
pub(crate) const FADE_MS: f32 = 700.0;

/// The mode choice, `elapsed` milliseconds in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ModeChoice {
    elapsed: f32,
    held: bool,
    launched: bool,
    picker: ModePicker,
}

impl ModeChoice {
    pub(crate) fn new() -> Self {
        Self {
            elapsed: 0.0,
            held: false,
            launched: false,
            picker: ModePicker::default(),
        }
    }

    /// The choice as a scripted scene photographs it: faded in, and deaf to the pointer.
    pub(crate) fn held() -> Self {
        Self {
            elapsed: FADE_MS,
            held: true,
            ..Self::new()
        }
    }

    /// Runs a frame of `frame_ms` and lets `read` ask the picker for the pointer; says the
    /// mode the player picked, once. After creative, the buttons stay while the editor opens.
    pub(crate) fn advance(
        &mut self,
        frame_ms: f64,
        read: impl FnOnce(&mut ModePicker) -> Option<Mode>,
    ) -> Option<Mode> {
        self.elapsed = (self.elapsed + frame_ms as f32).min(FADE_MS);
        if self.held || self.launched || self.elapsed < FADE_MS {
            return None;
        }
        let picked = read(&mut self.picker);
        self.launched = picked == Some(Mode::Creative);
        picked
    }

    /// How much of the loading screen's picture is still over the world, from 1 down to 0.
    pub(crate) fn veil(&self) -> f32 {
        let t = (self.elapsed / FADE_MS).clamp(0.0, 1.0);
        1.0 - t * t * (3.0 - 2.0 * t)
    }
}

#[cfg(test)]
#[path = "mode_choice.test.rs"]
mod tests;
