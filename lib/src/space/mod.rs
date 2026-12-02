//! The space-exploration minigame's client: meshes, shaders, camera, sky, view, controls and the
//! session that ties them to `iso::space`.

mod camera;
mod glow;
mod input;
mod material;
mod mesh_asset;
mod session;
mod sky;
mod thrusters;
mod view;

pub(crate) use session::{SpaceExit, SpaceSession};
