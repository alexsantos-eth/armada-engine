//! Carrying a scene's flight through space out: the ship staged, the steering and the action
//! button held by the script, and the shots and report written.

use std::path::PathBuf;

use iso::testbed::{Scene, SceneSpace, stage_space};

use crate::space::{SpaceExit, SpaceSession};
use crate::testbed::drive::conclude;
use crate::testbed::run::ScriptRun;

/// The fixed step a scripted frame counts as, in milliseconds, as in the world.
pub(crate) const FRAME_MS: f64 = iso::simulation::STEP_MS;

/// What a scripted frame of the flight came to.
#[derive(Debug, PartialEq)]
pub(crate) enum Turn {
    /// The frame is stepped: draw it and write these shots.
    Frame(Vec<String>),
    /// The ship landed; the rest of the script goes on in the world.
    Landed(SpaceExit),
    /// The script is over, in space.
    Over,
}

/// What the script's frame came to once the flight stepped: `exit` is the landing it caused, if
/// any, and a pressed `land` that caused none is reported through the second value.
fn turn_after(
    exit: Option<SpaceExit>,
    land: bool,
    shots: Vec<String>,
) -> (Turn, Option<&'static str>) {
    match exit {
        Some(exit) => (Turn::Landed(exit), None),
        None => (
            Turn::Frame(shots),
            land.then_some("land did nothing: no planet or gate is in range"),
        ),
    }
}

/// Opens the flight `setup` describes: the touch controls, the system, the clock and the ship.
pub(crate) fn begin_space(
    session: &mut SpaceSession,
    scene: &Scene,
    setup: &SceneSpace,
    out: PathBuf,
) -> ScriptRun {
    let mut run = ScriptRun::new(scene, out);
    session.set_touch(scene.touch);
    let mut notes = Vec::new();
    session.stage(|state| notes = stage_space(state, setup));
    for note in notes {
        run.note(note);
    }
    println!(
        "scene: space, system {}, {} step(s), shots to write: {}",
        setup.system + 1,
        scene.steps.len(),
        super::run::shots_asked(scene).join(", ")
    );
    run
}

/// Takes the next frame of the script: steps the flight with what the script holds.
pub(crate) fn advance_space(session: &mut SpaceSession, run: &mut ScriptRun) -> Turn {
    let frame = run.frame(true);
    if frame.done {
        let mut report = run.report(None, Vec::new(), iso::lighting::BakePhase::Day);
        report.phase = "space".to_owned();
        report.space = Some(session.report());
        conclude(run, &report);
        return Turn::Over;
    }
    let exit = session.update_with(FRAME_MS, frame.ship, frame.land);
    let (turn, note) = turn_after(exit, frame.land, frame.shots);
    if let Some(note) = note {
        run.note(note.to_owned());
    }
    turn
}

#[cfg(test)]
#[path = "space_drive.test.rs"]
mod tests;
