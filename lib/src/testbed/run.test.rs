use std::path::PathBuf;

use super::*;
use iso::testbed::{Scene, ScenePhase, player_of};

/// A folder of its own for a test.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("armada-run-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn run(name: &str, json: &str) -> ScriptRun {
    let scene = Scene::parse(json).expect("the scene parses");
    ScriptRun::new(&SceneFile::new(&scratch(name).join("scene.json"), scene))
}

#[test]
fn every_phase_has_the_name_a_scene_calls_it_by() {
    assert_eq!(phase_name(BakePhase::Dawn), "dawn");
    assert_eq!(phase_name(BakePhase::Morning), "morning");
    assert_eq!(phase_name(BakePhase::Day), "day");
    assert_eq!(phase_name(BakePhase::Afternoon), "afternoon");
    assert_eq!(phase_name(BakePhase::Dusk), "dusk");
    assert_eq!(phase_name(BakePhase::Sunset), "sunset");
    assert_eq!(phase_name(BakePhase::Night), "night");
    assert_eq!(phase_name(ScenePhase::Night.bake()), "night");
}

#[test]
fn a_finished_run_reports_every_step_it_took() {
    let mut run = run("steps", r#"{"steps": ["jump", "jetpack"]}"#);
    assert!(run.frame(true).input.jump_pressed);
    assert!(run.frame(true).input.jetpack_pressed);
    assert!(run.frame(true).done);

    let report = run.report(Some(player_of(1.0, 2.0, 0.0)), Vec::new(), "day");

    assert_eq!((report.frames, report.steps_taken, report.steps), (2, 2, 2));
    assert_eq!(report.phase, "day");
    assert_eq!(report.player.map(|player| player.cell), Some([1, 2]));
    assert!(report.notes.is_empty(), "{:?}", report.notes);
}

#[test]
fn a_run_that_stopped_early_says_which_step_it_was_on() {
    let mut run = run("early", r#"{"steps": ["settle", "jump"], "maxFrames": 1}"#);
    run.frame(false);
    assert!(run.frame(false).done);

    let report = run.report(None, Vec::new(), "day");

    assert_eq!(report.steps_taken, 0);
    assert!(
        report.notes[0].contains("step 1 of 2"),
        "{:?}",
        report.notes
    );
}

#[test]
fn what_the_client_notes_reaches_the_report() {
    let mut run = run("notes", "{}");
    run.note("the atlas has no tree");
    run.keep_shots(&["../escape.png".to_owned()]);

    let report = run.report(None, Vec::new(), "day");

    assert_eq!(report.notes[0], "the atlas has no tree");
    assert!(report.notes[1].contains("escape.png"), "{:?}", report.notes);
    assert!(report.shots.is_empty());
}

#[test]
fn the_report_goes_where_the_scene_says() {
    let run = run("report", r#"{"out": "pictures"}"#);
    let report = run.report(None, Vec::new(), "dusk");
    run.conclude(&report);
    let folder = scratch_of(&run);
    let written = std::fs::read_to_string(folder.join("pictures/report.json"));
    assert!(written.expect("it is there").contains("dusk"));
    std::fs::remove_dir_all(&folder).expect("it was there");

    std::fs::write(&folder, "in the way").expect("it is written");
    run.conclude(&report);
    std::fs::remove_file(folder).expect("it is still a file");
}

/// The folder of the test that `run` belongs to.
fn scratch_of(run: &ScriptRun) -> PathBuf {
    let folder = run.file.out().parent().expect("a folder");
    folder.to_owned()
}
