use super::*;

#[test]
fn a_scene_with_nothing_in_it_opens_the_streamed_world_and_takes_one_shot() {
    let scene = Scene::parse("{}").expect("an empty object is a scene");

    assert_eq!(scene.extras.world, SceneWorld::Procedural);
    assert_eq!(scene.seed, None);
    assert_eq!(scene.out, "shots");
    assert_eq!(scene.max_frames, 600);
    assert_eq!(
        scene.steps,
        [SceneStep::Settle, SceneStep::Shot("scene.png".to_owned())]
    );
}

#[test]
fn a_scene_shows_the_player_and_the_wisp_unless_it_hides_them() {
    let shown = Scene::parse("{}").expect("an empty object is a scene");
    let hidden = Scene::parse(r#"{"hidePlayer": true, "hideWisp": true}"#)
        .expect("hidePlayer and hideWisp are fields");

    assert!(!shown.extras.hide_player && !shown.extras.hide_wisp);
    assert!(hidden.extras.hide_player && hidden.extras.hide_wisp);
}

#[test]
fn a_blank_world_is_named_in_lowercase() {
    let scene = Scene::parse(r#"{"world": "blank"}"#).expect("blank is a world");

    assert_eq!(scene.extras.world, SceneWorld::Blank);
}

#[test]
fn every_phase_of_the_day_names_its_bake() {
    let scene = Scene::parse(r#"{"phase": "sunset"}"#)
        .expect("sunset is a phase")
        .phase;

    assert_eq!(scene, Some(ScenePhase::Sunset));
    assert_eq!(ScenePhase::Dawn.bake(), BakePhase::Dawn);
    assert_eq!(ScenePhase::Day.bake(), BakePhase::Day);
    assert_eq!(ScenePhase::Sunset.bake(), BakePhase::Sunset);
    assert_eq!(ScenePhase::Night.bake(), BakePhase::Night);
}

#[test]
fn the_edits_read_as_the_brushs_own_tools() {
    let scene = Scene::parse(
        r#"{"edits": [
            {"raise": {"at": [1, 2], "times": 3}},
            {"lower": {"at": [1, 3]}},
            {"surface": {"at": [2, 2], "material": "sand"}},
            {"tint": {"at": [2, 3], "zone": 1}},
            {"top": {"at": [2, 4], "variant": 2}},
            {"place": {"at": [3, 3], "blueprint": "tree", "turned": true}},
            {"erase": {"at": [4, 4]}}
        ]}"#,
    )
    .expect("the seven tools parse");

    assert_eq!(
        scene.edits,
        vec![
            SceneEdit::Raise {
                at: [1, 2],
                times: 3
            },
            SceneEdit::Lower {
                at: [1, 3],
                times: 1
            },
            SceneEdit::Surface {
                at: [2, 2],
                material: TerrainMaterial::Sand
            },
            SceneEdit::Tint {
                at: [2, 3],
                zone: 1
            },
            SceneEdit::Top {
                at: [2, 4],
                variant: Some(2)
            },
            SceneEdit::Place {
                at: [3, 3],
                blueprint: "tree".to_owned(),
                turned: true
            },
            SceneEdit::Erase { at: [4, 4] },
        ]
    );
}

#[test]
fn an_edit_answers_its_cell_and_how_many_strokes_it_takes() {
    let raise = SceneEdit::Raise {
        at: [5, 6],
        times: 4,
    };
    let erase = SceneEdit::Erase { at: [7, 8] };

    assert_eq!(raise.at(), [5, 6]);
    assert_eq!(raise.times(), 4);
    assert_eq!(erase.at(), [7, 8]);
    assert_eq!(erase.times(), 1);
}

#[test]
fn a_top_without_a_variant_leaves_the_plain_block() {
    let scene =
        Scene::parse(r#"{"edits": [{"top": {"at": [0, 0]}}]}"#).expect("variant is optional");

    assert_eq!(
        scene.edits,
        vec![SceneEdit::Top {
            at: [0, 0],
            variant: None
        }]
    );
}

#[test]
fn the_steps_read_as_words_where_they_carry_nothing() {
    let scene = Scene::parse(
        r#"{"steps": [
            "settle",
            "jump",
            "jetpack",
            {"wait": {"frames": 5}},
            {"gather": {"frames": 30}},
            {"walk": {"dir": [1, 0], "frames": 40, "run": true}},
            {"teleport": [8, 9]},
            {"phase": "night"},
            {"edit": {"erase": {"at": [1, 1]}}},
            {"shot": "antes.png"}
        ]}"#,
    )
    .expect("every step parses");

    assert_eq!(
        scene.steps,
        vec![
            SceneStep::Settle,
            SceneStep::Jump,
            SceneStep::Act(SceneAct::Jetpack),
            SceneStep::Wait { frames: 5 },
            SceneStep::Act(SceneAct::Gather { frames: 30 }),
            SceneStep::Walk {
                dir: [1.0, 0.0],
                frames: 40,
                run: true
            },
            SceneStep::Teleport([8, 9]),
            SceneStep::Phase(ScenePhase::Night),
            SceneStep::Edit(SceneEdit::Erase { at: [1, 1] }),
            SceneStep::Shot("antes.png".to_owned()),
        ]
    );
}

#[test]
fn only_the_steps_that_let_time_pass_or_capture_end_their_frame() {
    assert!(SceneStep::Jump.takes_time());
    assert!(SceneStep::Act(SceneAct::Jetpack).takes_time());
    assert!(SceneStep::Act(SceneAct::Gather { frames: 1 }).takes_time());
    assert!(SceneStep::Wait { frames: 1 }.takes_time());
    assert!(
        SceneStep::Walk {
            dir: [1.0, 0.0],
            frames: 1,
            run: false
        }
        .takes_time()
    );
    assert!(SceneStep::Shot("a.png".to_owned()).takes_time());
    assert!(!SceneStep::Settle.takes_time());
    assert!(!SceneStep::Teleport([0, 0]).takes_time());
    assert!(!SceneStep::Phase(ScenePhase::Day).takes_time());
    assert!(!SceneStep::Edit(SceneEdit::Erase { at: [0, 0] }).takes_time());
}

#[test]
fn a_shot_that_is_not_a_plain_png_name_is_refused_before_any_frame() {
    let refused = Scene::parse(r#"{"steps": [{"shot": "../escape.png"}]}"#)
        .expect_err("an escaping name is refused");

    assert!(refused.contains("escape.png"), "{refused}");
}

#[test]
fn an_edit_that_repeats_zero_times_is_refused() {
    let refused = Scene::parse(r#"{"edits": [{"raise": {"at": [1, 1], "times": 0}}]}"#)
        .expect_err("zero strokes is refused");

    assert!(refused.contains("zero times"), "{refused}");
}

#[test]
fn a_run_of_no_frames_is_refused() {
    let refused =
        Scene::parse(r#"{"maxFrames": 0}"#).expect_err("a run has to have at least one frame");

    assert!(refused.contains("maxFrames"), "{refused}");
}

#[test]
fn a_field_the_scene_does_not_have_is_refused_instead_of_ignored() {
    let refused = Scene::parse(r#"{"wrold": "blank"}"#).expect_err("a typo is refused");

    assert!(refused.contains("wrold"), "{refused}");
}

#[test]
fn a_scene_reads_its_window_zoom_centre_and_output() {
    let scene = Scene::parse(
        r#"{"window": [1280, 720], "zoom": 1.5, "centre": [-120, -72],
            "seed": 7, "player": [1, 2], "out": "capturas", "maxFrames": 120}"#,
    )
    .expect("the whole header parses");

    assert_eq!(scene.window, Some([1280, 720]));
    assert_eq!(scene.zoom, Some(1.5));
    assert_eq!(scene.extras.centre, Some([-120, -72]));
    assert_eq!(scene.seed, Some(7));
    assert_eq!(scene.player, Some([1, 2]));
    assert_eq!(scene.out, "capturas");
    assert_eq!(scene.max_frames, 120);
}

#[test]
fn a_scene_can_carry_items_hold_coins_and_visit_the_shop() {
    let scene = Scene::parse(
        r#"{
            "carry": [{ "item": "wood", "amount": 9 }],
            "wallet": 40,
            "steps": [{ "trade": "open" }, { "trade": "confirm" }, { "shot": "a.png" }]
        }"#,
    )
    .unwrap();
    assert_eq!(scene.extras.wallet, 40);
    assert_eq!(scene.extras.carry[0].item, "wood");
    assert_eq!(
        scene.steps[0],
        SceneStep::Act(SceneAct::Trade(SceneTrade::Open))
    );
    assert!(!SceneStep::Act(SceneAct::Trade(SceneTrade::Close)).takes_time());
    assert!(Scene::parse(r#"{ "steps": [{ "trade": "haggle" }] }"#).is_err());
}

#[test]
fn a_scene_can_hold_a_phone_and_open_its_inventory_panel() {
    use crate::testbed::scene::ScenePack;
    let scene = Scene::parse(
        r#"{ "touch": true, "steps": [{ "pack": "open" }, { "pack": "tools" }, { "shot": "a.png" }] }"#,
    )
    .unwrap();
    assert!(scene.extras.touch);
    assert_eq!(
        scene.steps[0],
        SceneStep::Act(SceneAct::Pack(ScenePack::Open))
    );
    assert_eq!(
        scene.steps[1],
        SceneStep::Act(SceneAct::Pack(ScenePack::Tools))
    );
    assert!(!SceneStep::Act(SceneAct::Pack(ScenePack::Close)).takes_time());
    assert!(!Scene::parse("{}").unwrap().extras.touch);
    assert!(Scene::parse(r#"{ "steps": [{ "pack": "shake" }] }"#).is_err());
}

#[test]
fn a_space_header_and_the_flight_steps_parse() {
    let scene = Scene::parse(
        r#"{
            "space": { "system": 2, "ship": [1, 2, 3], "facing": [0.5, 0.1], "t": 12.0, "approach": true, "planet": 1 },
            "steps": [
                { "fly": { "yaw": 0.5, "boost": true, "frames": 30 } },
                "land",
                { "shot": "a.png" }
            ]
        }"#,
    )
    .unwrap();
    let space = scene.extras.space.unwrap();
    assert_eq!(space.system, 2);
    assert_eq!(space.ship, Some([1.0, 2.0, 3.0]));
    assert_eq!(space.facing, Some([0.5, 0.1]));
    assert_eq!(space.t, 12.0);
    assert!(space.approach && !space.gate);
    assert_eq!(space.planet, 1);
    assert_eq!(
        scene.steps[0],
        SceneStep::Act(SceneAct::Fly(SceneFly {
            yaw: 0.5,
            pitch: 0.0,
            boost: true,
            frames: 30
        }))
    );
    assert_eq!(scene.steps[1], SceneStep::Act(SceneAct::Land));
}

#[test]
fn a_scene_without_a_space_header_runs_in_the_world() {
    assert_eq!(Scene::parse("{}").unwrap().extras.space, None);
}

#[test]
fn a_space_header_with_an_unknown_field_is_refused() {
    assert!(Scene::parse(r#"{ "space": { "plant": 1 } }"#).is_err());
}

#[test]
fn the_flight_steps_end_their_frame() {
    assert!(SceneStep::Act(SceneAct::Land).takes_time());
    assert!(
        SceneStep::Act(SceneAct::Fly(SceneFly {
            frames: 1,
            ..SceneFly::default()
        }))
        .takes_time()
    );
}

#[test]
fn a_scene_can_open_and_close_the_minimap() {
    use crate::testbed::scene::SceneMinimap;
    let scene =
        Scene::parse(r#"{ "steps": [{ "minimap": "open" }, { "minimap": "close" }] }"#).unwrap();
    assert_eq!(
        scene.steps[0],
        SceneStep::Act(SceneAct::Minimap(SceneMinimap::Open))
    );
    assert_eq!(
        scene.steps[1],
        SceneStep::Act(SceneAct::Minimap(SceneMinimap::Close))
    );
    assert!(!SceneStep::Act(SceneAct::Minimap(SceneMinimap::Open)).takes_time());
    assert!(Scene::parse(r#"{ "steps": [{ "minimap": "zoom" }] }"#).is_err());
}

#[test]
fn a_scene_can_open_and_close_the_day_dial() {
    use crate::testbed::scene::SceneClock;
    let scene =
        Scene::parse(r#"{ "steps": [{ "clock": "open" }, { "clock": "close" }] }"#).unwrap();
    assert_eq!(
        scene.steps[0],
        SceneStep::Act(SceneAct::Clock(SceneClock::Open))
    );
    assert_eq!(
        scene.steps[1],
        SceneStep::Act(SceneAct::Clock(SceneClock::Close))
    );
    assert!(!SceneStep::Act(SceneAct::Clock(SceneClock::Open)).takes_time());
    assert!(Scene::parse(r#"{ "steps": [{ "clock": "spin" }] }"#).is_err());
}

#[test]
fn a_scene_can_hand_the_player_extra_tools() {
    let scene =
        Scene::parse(r#"{ "tools": ["bone_axe"], "steps": [{ "shot": "a.png" }] }"#).unwrap();
    assert_eq!(scene.extras.tools, ["bone_axe"]);
}

#[test]
fn a_scene_draws_with_the_full_artwork_unless_it_asks_for_the_lite_one() {
    assert!(!Scene::parse("{}").unwrap().extras.lite);
    assert!(Scene::parse(r#"{"lite": true}"#).unwrap().extras.lite);
}

#[test]
fn a_scene_shows_a_blow_by_its_name() {
    let scene = Scene::parse(r#"{"steps": [{"raid": {"show": {"blow": "storm", "at": [3, 4]}}}]}"#)
        .expect("storm is a blow");

    assert_eq!(
        scene.steps,
        [SceneStep::Act(SceneAct::Raid(SceneRaid::Show {
            blow: SceneBlow::Storm,
            at: [3, 4],
        }))]
    );
}
