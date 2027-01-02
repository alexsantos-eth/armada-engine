mod config;
mod platform;

pub(crate) use config::{TOUCH, touch_controls};
pub(crate) use platform::{audio_unlocked, coarse_pointer, loading_done, open_maker};
