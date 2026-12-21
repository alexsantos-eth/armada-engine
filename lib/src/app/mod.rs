//! The app domain: the client's composition root (window and boot) and the macOS `.app` bundle
//! layout (where assets and saves live inside one).

mod bootstrap;
#[cfg(not(target_arch = "wasm32"))]
mod bundle;
mod language;

pub(crate) use bootstrap::{run, run_scene, window_conf};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use bundle::{asset_path, save_path};
pub(crate) use language::init as init_language;
