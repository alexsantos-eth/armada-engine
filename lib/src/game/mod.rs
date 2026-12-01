//! The game domain: world composition, boot, per-frame update and scene assembly.

pub(crate) mod config;
mod frame;
pub(crate) mod grass_view;
pub(crate) mod ground;
mod scene;
pub(crate) mod shop;
mod soundscape;
mod state;

pub(crate) use state::Game;
