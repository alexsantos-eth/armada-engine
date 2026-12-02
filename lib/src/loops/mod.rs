//! The frame loop: the order of a frame, and nothing else.

mod clock;
mod frame_loop;
mod space_loop;

pub(crate) use frame_loop::run;
pub(crate) use space_loop::{run as run_space, run_scripted as run_space_scripted};
