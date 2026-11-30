//! Running the game from a scene file instead of from a person at the keyboard.

mod drive;
mod input;
mod run;
mod scene_file;

pub(crate) use drive::{advance, begin, write_shots};
pub(crate) use input::ScriptInput;
pub(crate) use run::ScriptRun;
pub(crate) use scene_file::{load_scene, out_dir, scene_path};
