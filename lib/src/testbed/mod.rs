//! Running the game from a scene file instead of from a person at the keyboard.

mod drive;
mod input;
mod run;
mod scene_file;
mod space_drive;

pub(crate) use drive::{advance, begin, begin_with, write_run_shots, write_shots};
pub(crate) use input::ScriptInput;
pub(crate) use run::ScriptRun;
pub(crate) use scene_file::{load_scene, out_dir, scene_path};
pub(crate) use space_drive::{Turn, advance_space, begin_space};
