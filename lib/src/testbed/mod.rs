mod drive;
mod input;
mod run;
mod space_drive;

pub(crate) use drive::{advance, begin, begin_with, write_run_shots, write_shots};
pub(crate) use input::ScriptInput;
pub(crate) use run::ScriptRun;
pub(crate) use space_drive::{Turn, advance_space, begin_space};

/// A scene of this game and the file it came from.
pub(crate) type SceneFile = iso_engine::testbed::SceneFile<iso::testbed::ArmadaScenes>;
