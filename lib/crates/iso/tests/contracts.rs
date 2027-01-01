use iso::scene_order::{
    JumpPhase, JumpPoses, PlayerFrame, PlayerFrameInput, PlayerSheet, climb_pose, idle_pose,
    jump_pose, select_player_frame, walk_pose,
};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("./contracts.json")).expect("contract fixture is valid JSON")
}

fn integer(value: &Value) -> i32 {
    value.as_i64().expect("integer fixture") as i32
}

fn number(value: &Value) -> f64 {
    value.as_f64().expect("numeric fixture")
}

#[test]
fn player_pose_columns_match_contract_fixture() {
    let fixture = fixture();
    let frames = &fixture["framePoses"];
    let walk = &frames["walk"];
    for (distance, expected) in walk["distances"]
        .as_array()
        .unwrap()
        .iter()
        .zip(walk["expected"].as_array().unwrap())
    {
        assert_eq!(
            walk_pose(
                number(distance),
                integer(&walk["frames"]),
                number(&walk["stride"])
            ),
            integer(expected)
        );
    }
    let idle = &frames["idle"];
    for (ms, expected) in idle["milliseconds"]
        .as_array()
        .unwrap()
        .iter()
        .zip(idle["expected"].as_array().unwrap())
    {
        assert_eq!(
            idle_pose(
                number(ms),
                integer(&idle["frames"]),
                number(&idle["period"])
            ),
            integer(expected)
        );
    }
    let climb = &frames["climb"];
    for (progress, expected) in climb["progress"]
        .as_array()
        .unwrap()
        .iter()
        .zip(climb["expected"].as_array().unwrap())
    {
        assert_eq!(
            climb_pose(number(progress), integer(&climb["frames"])),
            integer(expected)
        );
    }
    let jump = &frames["jump"];
    let poses = &jump["poses"];
    let poses = JumpPoses {
        takeoff: integer(&poses["takeoff"]),
        rise: integer(&poses["rise"]),
        apex: integer(&poses["apex"]),
        fall: integer(&poses["fall"]),
        landing: integer(&poses["landing"]),
    };
    for (phase, expected) in jump["phases"]
        .as_array()
        .unwrap()
        .iter()
        .zip(jump["expected"].as_array().unwrap())
    {
        let phase = match phase.as_str().unwrap() {
            "ground" => JumpPhase::Ground,
            "takeoff" => JumpPhase::Takeoff,
            "rise" => JumpPhase::Rise,
            "apex" => JumpPhase::Apex,
            "fall" => JumpPhase::Fall,
            "landing" => JumpPhase::Landing,
            other => panic!("unexpected jump phase: {other}"),
        };
        assert_eq!(
            jump_pose(phase, poses),
            expected.as_i64().map(|value| value as i32)
        );
    }
}

#[test]
fn player_sheet_selection_matches_contract_fixture() {
    let fixture = fixture();
    let poses = &fixture["framePoses"];
    for sample in fixture["frameSelection"].as_array().unwrap() {
        let has = |name: &str| sample[name].as_bool().unwrap();
        let frame = select_player_frame(PlayerFrameInput {
            walk_frames: integer(&poses["walk"]["frames"]),
            walk_stride: number(&poses["walk"]["stride"]),
            climb_frames: has("hasClimb").then(|| integer(&poses["climb"]["frames"])),
            idle: has("hasIdle").then(|| {
                (
                    integer(&poses["idle"]["frames"]),
                    number(&poses["idle"]["period"]),
                )
            }),
            jump_pose: has("hasJump")
                .then(|| sample["jumpPose"].as_i64().map(|value| value as i32))
                .flatten(),
            climbing: sample["climbing"].as_f64(),
            walking: sample["walking"].as_bool().unwrap(),
            flying: sample["flying"].as_bool().unwrap(),
            walked: sample["walked"].as_f64().unwrap(),
            stood_ms: sample["stoodMs"].as_f64().unwrap(),
            air_pose: sample["airPose"].as_i64().map(|value| value as i32),
            swim: None,
            flip: None,
            gather: None,
        });
        let expected = &sample["expected"];
        let sheet = match expected["sheet"].as_str().unwrap() {
            "walk" => PlayerSheet::Walk,
            "climb" => PlayerSheet::Climb,
            "jump" => PlayerSheet::Jump,
            "idle" => PlayerSheet::Idle,
            "swim" => PlayerSheet::Swim,
            other => panic!("unexpected player sheet: {other}"),
        };
        assert_eq!(
            frame,
            PlayerFrame {
                sheet,
                pose: integer(&expected["pose"])
            },
            "{}",
            sample["id"].as_str().unwrap()
        );
    }
}
