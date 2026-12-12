//! The on-screen touch controls: one floating analog stick that moves, gathers and jumps.

mod controls;
mod layout;
mod platform;
mod stick;

pub(crate) use controls::{CameraGesture, RawTouch, RawTouchPhase, StickView, TouchControls};
pub(crate) use platform::{
    audio_unlocked, coarse_pointer, intro_finished, intro_ready, intro_start, loading_done,
    reveal_intro,
};
