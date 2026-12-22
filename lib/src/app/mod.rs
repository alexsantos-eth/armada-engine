mod bootstrap;
#[cfg(not(target_arch = "wasm32"))]
mod bundle;
mod language;

#[cfg(test)]
pub(crate) use bootstrap::run_scene;
pub(crate) use bootstrap::{run, window_conf};
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use bundle::{asset_path, save_path};
pub(crate) use language::init as init_language;
