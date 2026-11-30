//! The frame loop: the order of a frame, and nothing else.

mod clock;
mod frame_loop;

pub(crate) use frame_loop::run;
