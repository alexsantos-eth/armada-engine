use super::*;
use iso_engine::gpu::check;
use iso_engine::presentation::{FrameLook, GradeConfig, GradeMaterial, SceneTarget};
use macroquad::prelude::*;

async fn every_shader_compiles() {
    GradeMaterial::load(
        GradeConfig::DEFAULT,
        &crate::rendering::ailment_lens::effect(),
    )
    .expect("grade");
}

/// A daze waves the view but keeps a flat scene flat, and a burn lights its edges up.
async fn an_ailment_shows_only_when_it_is_felt() {
    let grade = Box::leak(Box::new(
        GradeMaterial::load(
            GradeConfig::DEFAULT,
            &crate::rendering::ailment_lens::effect(),
        )
        .expect("grade"),
    ));
    let mut edges = Vec::new();
    for burn in [0.0, 1.0] {
        let scene = SceneTarget::new(screen_width(), screen_height());
        scene.begin();
        clear_background(Color::new(0.5, 0.5, 0.5, 1.0));
        grade.set_effect(
            crate::rendering::ailment_lens::AILS,
            vec4(burn, 0.0, 1.0, 2.0),
        );
        scene.present(Some(grade), &FrameLook::default());
        let frame = get_screen_data();
        let middle = frame.get_pixel(frame.width() as u32 / 2, frame.height() as u32 / 2);
        assert!((middle.r - 0.5).abs() < 0.01, "{middle:?}");
        edges.push(frame.get_pixel(2, frame.height() as u32 / 2).r);
    }
    assert!(edges[1] > edges[0] + 0.05, "{edges:?}");
}

/// Plays the scene file `name` of `scenes/` end to end, as `--scene` does, writing into a
/// scratch folder; the run is over when its last step is done.
async fn play(name: &str) {
    let path = std::path::Path::new("scenes").join(format!("{name}.json"));
    let mut scene = crate::testbed::SceneFile::read(&path)
        .expect("the scene loads")
        .scene;
    let out = std::env::temp_dir().join(format!("armada-gpu-{}-{name}", std::process::id()));
    scene.out = out.display().to_string();
    crate::app::run_scene(Some(crate::testbed::SceneFile::new(&path, scene))).await;
    assert!(out.join("report.json").exists(), "{name} wrote no report");
    let _ = std::fs::remove_dir_all(out);
}

/// Plays every scene file: slow, so only when `ARMADA_ALL_SCENES` is set (to measure coverage).
async fn every_scene_plays() {
    if std::env::var_os("ARMADA_ALL_SCENES").is_none() {
        return;
    }
    let mut names: Vec<String> = std::fs::read_dir("scenes")
        .unwrap()
        .filter_map(|e| {
            e.ok()?
                .path()
                .file_stem()
                .map(|n| n.to_string_lossy().into_owned())
        })
        .collect();
    names.sort();
    for name in names {
        println!("scene {name}");
        play(&name).await;
    }
}

#[test]
fn gpu_checks_run_on_a_real_opengl_context() {
    SUITE.run(
        "rendering::gpu_check::tests::gpu_checks_run_on_a_real_opengl_context",
        &[
            ("every shader compiles", || check(every_shader_compiles())),
            ("an ailment shows only when it is felt", || {
                check(an_ailment_shows_only_when_it_is_felt())
            }),
            ("every scene plays", || check(every_scene_plays())),
            ("the spawn scene plays", || check(play("pr-spawn"))),
            ("the shop scene plays", || check(play("i18n-shop-es"))),
            ("the smithy scene plays", || check(play("pr-smithy"))),
            ("the pack scene plays", || check(play("pr-pack"))),
            ("the raid scene plays", || check(play("pr-raid"))),
            ("the raid feel scene plays", || check(play("pr-raid-feel"))),
            ("the explosions scene plays", || {
                check(play("pr-explosions"))
            }),
            ("the blows scene plays", || check(play("pr-blows"))),
            ("the damage numbers scene plays", || {
                check(play("pr-damage-numbers"))
            }),
            ("the raid arsenal scene plays", || {
                check(play("pr-raid-arsenal"))
            }),
            ("the raid ailments scene plays", || {
                check(play("pr-raid-ailments"))
            }),
            ("the placing scene plays", || check(play("pr-raid-placing"))),
            ("the free building scene plays", || {
                check(play("pr-free-building"))
            }),
            ("the build shelves scene plays", || {
                check(play("pr-build-shelves"))
            }),
            ("the first steps scene plays", || {
                check(play("pr-first-steps"))
            }),
            ("the touch guide scene plays", || {
                check(play("pr-touch-guide"))
            }),
            ("the keys guide scene plays", || {
                check(play("pr-keys-guide"))
            }),
            ("the collect guide scene plays", || {
                check(play("pr-collect-guide"))
            }),
            ("the tower guide scene plays", || {
                check(play("pr-tower-guide"))
            }),
            ("the upgrade guide scene plays", || {
                check(play("pr-upgrade-guide"))
            }),
            ("the pack leave guide scene plays", || {
                check(play("pr-pack-leave-guide"))
            }),
            ("the shop leave guide scene plays", || {
                check(play("pr-shop-leave-guide"))
            }),
            ("the compass guide scene plays", || {
                check(play("pr-compass-guide"))
            }),
            ("the clock guide scene plays", || {
                check(play("pr-clock-guide"))
            }),
            ("the owned buttons scene plays", || {
                check(play("pr-owned-buttons"))
            }),
            ("the ship haven scene plays", || {
                check(play("pr-ship-haven"))
            }),
            ("the build news scene plays", || {
                check(play("pr-build-news"))
            }),
            ("the raid trail scene plays", || {
                check(play("pr-raid-trail"))
            }),
            ("the raid camp scene plays", || check(play("pr-raid-camp"))),
            ("the loose items scene plays", || {
                check(play("pr-loose-items"))
            }),
            ("the raid menus scene plays", || {
                check(play("pr-raid-menus"))
            }),
            ("the minimap scene plays", || check(play("pr-minimap"))),
            ("the maker scene plays", || check(play("pr-maker-world"))),
            ("the maker settings scene plays", || {
                check(play("pr-maker-settings"))
            }),
            ("the space cruise scene plays", || {
                check(play("pr-space-cruise"))
            }),
            ("the pr-campfire-light scene plays", || {
                check(play("pr-campfire-light"))
            }),
            ("the pr-harvest scene plays", || check(play("pr-harvest"))),
            ("the pr-loading-screen scene plays", || {
                check(play("pr-loading-screen"))
            }),
            ("the controls scene plays", || check(play("pr-controls"))),
            ("the pr-intro-open scene plays", || {
                check(play("pr-intro-open"))
            }),
            ("the pr-space-touch scene plays", || {
                check(play("pr-space-touch"))
            }),
            ("the pr-space-gate scene plays", || {
                check(play("pr-space-gate"))
            }),
            ("the pr-space-belt scene plays", || {
                check(play("pr-space-belt"))
            }),
            ("the pr-maker-seeded scene plays", || {
                check(play("pr-maker-seeded"))
            }),
            ("the pr-maker-placing scene plays", || {
                check(play("pr-maker-placing"))
            }),
            ("the pr-maker-placing-line scene plays", || {
                check(play("pr-maker-placing-line"))
            }),
            ("the pr-maker-phone-tools scene plays", || {
                check(play("pr-maker-phone-tools"))
            }),
            ("the pr-shop-narrow scene plays", || {
                check(play("pr-shop-narrow"))
            }),
            ("the pr-chop-tools scene plays", || {
                check(play("pr-chop-tools"))
            }),
            ("the pr-night-glow scene plays", || {
                check(play("pr-night-glow"))
            }),
            ("the pr-crashed-ship scene plays", || {
                check(play("pr-crashed-ship"))
            }),
            ("the space landing scene plays", || {
                check(play("pr-space-land"))
            }),
        ],
    );
}
