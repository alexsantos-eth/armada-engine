use super::*;
use crate::projection::GridPoint;
use crate::testbed::scene::{Scene, ScenePhase, SceneStep, SceneTrade};

/// A run of steps, whose frames come sorted for the client.
struct Script(engine::Script<ArmadaScenes>);

impl Script {
    fn frame(&mut self, lit: bool) -> ScriptFrame {
        self.0.frame(lit).into()
    }

    fn frames(&self) -> u32 {
        self.0.frames()
    }
}

/// A run of `steps` with room to spare.
fn script(steps: Vec<SceneStep>) -> Script {
    Script(engine::Script::new(steps, 1000))
}

#[test]
fn a_walk_holds_its_direction_for_as_many_frames_as_it_asks() {
    let mut run = script(vec![SceneStep::Walk {
        dir: [3.0, 4.0],
        frames: 2,
        run: true,
    }]);

    let first = run.frame(true);
    assert!((first.input.walk.x - 0.6).abs() < 1e-9);
    assert!((first.input.walk.y - 0.8).abs() < 1e-9);
    assert!(first.input.run);
    assert!(!first.done);

    let second = run.frame(true);
    assert!((second.input.walk.x - 0.6).abs() < 1e-9);
    assert!(!second.done);

    assert!(run.frame(true).done);
    assert_eq!(run.frames(), 2);
}

#[test]
fn a_jump_is_one_frame_of_the_jump_key() {
    let mut run = script(vec![SceneStep::Jump, SceneStep::Jump]);

    let first = run.frame(true);
    assert!(first.input.jump_pressed);
    assert!(first.input.jump_held);

    let second = run.frame(true);
    assert!(second.input.jump_pressed);

    assert!(run.frame(true).done);
    assert_eq!(run.frames(), 2);
}

#[test]
fn the_jetpack_step_presses_the_key_that_straps_it_on() {
    let frame = script(vec![SceneStep::Act(SceneAct::Jetpack)]).frame(true);

    assert!(frame.input.jetpack_pressed);
    assert!(!frame.input.jump_pressed);
}

#[test]
fn a_gather_holds_the_gather_key_for_its_frames() {
    let mut run = script(vec![SceneStep::Act(SceneAct::Gather { frames: 2 })]);

    for _ in 0..2 {
        let frame = run.frame(true);
        assert!(frame.input.gather_held);
        assert_eq!(frame.input.walk, GridPoint::default());
    }
    assert!(run.frame(true).done);
}

#[test]
fn the_steps_that_only_change_the_world_are_taken_in_the_same_frame() {
    let mut run = script(vec![
        SceneStep::Phase(ScenePhase::Night),
        SceneStep::Teleport([4, 5]),
        SceneStep::Edit(crate::testbed::scene::SceneEdit::Erase { at: [1, 1] }),
        SceneStep::Wait { frames: 1 },
    ]);

    let frame = run.frame(true);

    assert_eq!(frame.phase, Some(BakePhase::Night));
    assert_eq!(frame.teleport, Some([4, 5]));
    assert_eq!(frame.edits.len(), 1);
    assert_eq!(run.frames(), 1);
}

#[test]
fn a_shot_right_after_a_gather_keeps_the_key_held() {
    let mut run = script(vec![
        SceneStep::Act(SceneAct::Gather { frames: 1 }),
        SceneStep::Shot("a.png".to_owned()),
        SceneStep::Wait { frames: 1 },
        SceneStep::Shot("b.png".to_owned()),
    ]);
    assert!(run.frame(true).input.gather_held);
    let shot = run.frame(true);
    assert_eq!(shot.shots, vec!["a.png".to_owned()]);
    assert!(shot.input.gather_held);
    assert!(!run.frame(true).input.gather_held);
    assert!(!run.frame(true).input.gather_held);
}

#[test]
fn shop_steps_ride_along_with_the_frame_that_takes_the_next_step() {
    let mut run = script(vec![
        SceneStep::Act(SceneAct::Trade(SceneTrade::Open)),
        SceneStep::Act(SceneAct::Trade(SceneTrade::Buy)),
        SceneStep::Shot("shop.png".to_owned()),
    ]);

    let frame = run.frame(true);
    assert_eq!(frame.trade, [SceneTrade::Open, SceneTrade::Buy]);
    assert_eq!(frame.shots, ["shop.png"]);
    assert!(run.frame(true).done);
}

#[test]
fn minimap_steps_ride_along_with_the_frame_that_takes_the_next_step() {
    use crate::testbed::scene::SceneMinimap;
    let mut run = script(vec![
        SceneStep::Act(SceneAct::Minimap(SceneMinimap::Open)),
        SceneStep::Shot("map.png".to_owned()),
    ]);

    let frame = run.frame(true);
    assert_eq!(frame.minimap, [SceneMinimap::Open]);
    assert_eq!(frame.shots, ["map.png"]);
}

#[test]
fn inventory_panel_steps_ride_along_with_the_frame_that_takes_the_next_step() {
    use crate::testbed::scene::ScenePack;
    let mut run = script(vec![
        SceneStep::Act(SceneAct::Pack(ScenePack::Open)),
        SceneStep::Act(SceneAct::Pack(ScenePack::Tools)),
        SceneStep::Shot("pack.png".to_owned()),
    ]);

    let frame = run.frame(true);
    assert_eq!(frame.pack, [ScenePack::Open, ScenePack::Tools]);
    assert_eq!(frame.shots, ["pack.png"]);
}

#[test]
fn fly_holds_the_steering_for_its_frames_then_moves_on() {
    use crate::testbed::scene::SceneFly;
    let mut run = script(vec![
        SceneStep::Act(SceneAct::Fly(SceneFly {
            yaw: 0.5,
            pitch: -0.25,
            boost: true,
            frames: 2,
        })),
        SceneStep::Wait { frames: 1 },
    ]);

    for _ in 0..2 {
        let frame = run.frame(true);
        assert_eq!(
            (frame.ship.yaw, frame.ship.pitch, frame.ship.boost),
            (0.5, -0.25, true)
        );
    }
    let frame = run.frame(true);
    assert!(!frame.ship.boost && !frame.land);
    assert_eq!(run.frames(), 3);
}

#[test]
fn land_presses_the_action_for_one_frame() {
    let mut run = script(vec![
        SceneStep::Act(SceneAct::Land),
        SceneStep::Shot("w.png".to_owned()),
    ]);

    let frame = run.frame(true);
    assert!(frame.land);
    assert!(frame.shots.is_empty());
    let frame = run.frame(true);
    assert!(!frame.land);
    assert_eq!(frame.shots, ["w.png"]);
}

#[test]
fn clock_steps_ride_along_with_the_frame_that_takes_the_next_step() {
    use crate::testbed::scene::SceneClock;
    let mut run = script(vec![
        SceneStep::Act(SceneAct::Clock(SceneClock::Open)),
        SceneStep::Shot("dial.png".to_owned()),
    ]);

    let frame = run.frame(true);
    assert_eq!(frame.clock, [SceneClock::Open]);
    assert_eq!(frame.shots, ["dial.png"]);
}

#[test]
fn the_steps_about_raids_share_the_frame_of_the_next_one() {
    use crate::testbed::scene::{ScenePack, SceneRaid};
    let scene = Scene::parse(
        r#"{"steps": [
            {"raid": {"start": {"wave": 5}}},
            {"raid": {"build": {"kind": "beacon", "at": [1, 2]}}},
            {"raid": {"upgrade": {"upgrade": "orbit"}}},
            {"pack": "build"},
            {"wait": {"frames": 1}}
        ]}"#,
    )
    .unwrap();
    let mut run = script(scene.steps);
    let frame = run.frame(true);
    assert_eq!(frame.raid.len(), 3);
    assert_eq!(frame.raid[0], SceneRaid::Start { wave: 5 });
    assert_eq!(
        frame.raid[1],
        SceneRaid::Build {
            kind: crate::combat::StructureKind::Beacon,
            at: [1, 2],
            level: 1
        }
    );
    assert_eq!(frame.pack, [ScenePack::Build]);
}
