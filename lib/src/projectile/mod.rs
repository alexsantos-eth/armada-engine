//! The shots a swipe throws: reading the swipe, and showing the flight with its sparks and light.

mod aim;
mod ground;
mod view;

pub(crate) use aim::{MouseSwipe, Throw, throw_of};
pub(crate) use ground::floor_at;
pub(crate) use view::Shots;
