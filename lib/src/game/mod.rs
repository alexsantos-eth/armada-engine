//! The game domain: world composition, boot, per-frame update and scene assembly.

mod camera_rig;
pub(crate) mod config;
mod frame;
pub(crate) mod ground;
mod intro;
mod mode_choice;
pub(crate) mod scene;
pub(crate) mod shop;
mod soundscape;
mod soundscape_ground;
mod state;

pub(crate) use state::{Game, client_path};
