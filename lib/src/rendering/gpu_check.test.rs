use super::*;
use crate::rendering::depth_of_field::{DepthMaterial, DepthTarget};
use crate::rendering::fire_map::FireMap;
use crate::rendering::glow_material::{GlowMaterial, GlowTarget};
use crate::rendering::grade::{GradeMaterial, grade_for};
use crate::rendering::render_target::SceneTarget;
use crate::rendering::scene_material::SceneMaterial;
use futures::FutureExt;
use iso::lighting::BakePhase;

fn one_pixel(color: [u8; 4]) -> Texture2D {
    Texture2D::from_rgba8(1, 1, &color)
}

async fn every_shader_compiles() {
    SceneMaterial::load(&one_pixel([0; 4])).expect("scene");
    GradeMaterial::load().expect("grade");
    DepthMaterial::load().expect("depth");
    GlowMaterial::load().expect("glow");
}

async fn the_scene_target_keeps_what_is_drawn_in_it() {
    let scene = SceneTarget::new(screen_width(), screen_height());
    scene.begin();
    clear_background(Color::new(0.0, 0.0, 0.0, 1.0));
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::new(1.0, 0.0, 0.0, 1.0),
    );
    let depth = DepthTarget::new(screen_width(), screen_height());
    let glow = GlowTarget::new(screen_width(), screen_height());
    scene.present(
        None,
        &grade_for(BakePhase::Day),
        (depth.texture(), (0.0, 0.0)),
        (glow.texture(), false),
        (0.0, [0.0; 4]),
        (&FireMap::new(), false),
    );
    let frame = get_screen_data();
    assert_eq!(
        frame.get_image_data()[100 * frame.width() + 100],
        [255, 0, 0, 255]
    );
}

async fn presenting_through_the_grade_draws_an_opaque_frame() {
    let scene = SceneTarget::new(screen_width(), screen_height());
    scene.begin();
    clear_background(Color::new(0.5, 0.5, 0.5, 1.0));
    let grade = GradeMaterial::load().expect("grade");
    let depth = DepthTarget::new(screen_width(), screen_height());
    let glow = GlowTarget::new(screen_width(), screen_height());
    scene.present(
        Some(&grade),
        &grade_for(BakePhase::Day),
        (depth.texture(), (0.0, 0.0)),
        (glow.texture(), false),
        (0.0, [0.0; 4]),
        (&FireMap::new(), false),
    );
    let frame = get_screen_data();
    let pixel = frame.get_image_data()[100 * frame.width() + 100];
    assert_eq!(pixel[3], 255);
    assert!(pixel[0] > 0 && pixel[1] > 0 && pixel[2] > 0, "{pixel:?}");
}

/// Plays the scene file `name` of `scenes/` end to end, as `--scene` does, writing into a
/// scratch folder; the run is over when its last step is done.
async fn play(name: &str) {
    let path = std::path::Path::new("scenes").join(format!("{name}.json"));
    let mut scene = crate::testbed::load_scene(&path).expect("the scene loads");
    let out = std::env::temp_dir().join(format!("armada-gpu-{}-{name}", std::process::id()));
    scene.out = out.display().to_string();
    crate::app::run_scene(Some((path, scene))).await;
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
    run_suite(
        "rendering::gpu_check::tests::gpu_checks_run_on_a_real_opengl_context",
        &[
            ("every shader compiles", || {
                every_shader_compiles().boxed_local()
            }),
            ("the scene target keeps what is drawn in it", || {
                the_scene_target_keeps_what_is_drawn_in_it().boxed_local()
            }),
            ("presenting through the grade draws an opaque frame", || {
                presenting_through_the_grade_draws_an_opaque_frame().boxed_local()
            }),
            ("every scene plays", || every_scene_plays().boxed_local()),
            ("the spawn scene plays", || play("pr-spawn").boxed_local()),
            ("the shop scene plays", || {
                play("i18n-shop-es").boxed_local()
            }),
            ("the smithy scene plays", || play("pr-smithy").boxed_local()),
            ("the pack scene plays", || play("pr-pack").boxed_local()),
            ("the raid scene plays", || play("pr-raid").boxed_local()),
            ("the raid feel scene plays", || {
                play("pr-raid-feel").boxed_local()
            }),
            ("the raid arsenal scene plays", || {
                play("pr-raid-arsenal").boxed_local()
            }),
            ("the raid ailments scene plays", || {
                play("pr-raid-ailments").boxed_local()
            }),
            ("the placing scene plays", || {
                play("pr-raid-placing").boxed_local()
            }),
            ("the free building scene plays", || {
                play("pr-free-building").boxed_local()
            }),
            ("the build shelves scene plays", || {
                play("pr-build-shelves").boxed_local()
            }),
            ("the first steps scene plays", || {
                play("pr-first-steps").boxed_local()
            }),
            ("the touch guide scene plays", || {
                play("pr-touch-guide").boxed_local()
            }),
            ("the keys guide scene plays", || {
                play("pr-keys-guide").boxed_local()
            }),
            ("the owned buttons scene plays", || {
                play("pr-owned-buttons").boxed_local()
            }),
            ("the ship haven scene plays", || {
                play("pr-ship-haven").boxed_local()
            }),
            ("the build news scene plays", || {
                play("pr-build-news").boxed_local()
            }),
            ("the raid trail scene plays", || {
                play("pr-raid-trail").boxed_local()
            }),
            ("the raid camp scene plays", || {
                play("pr-raid-camp").boxed_local()
            }),
            ("the loose items scene plays", || {
                play("pr-loose-items").boxed_local()
            }),
            ("the raid menus scene plays", || {
                play("pr-raid-menus").boxed_local()
            }),
            ("the minimap scene plays", || {
                play("pr-minimap").boxed_local()
            }),
            ("the maker scene plays", || {
                play("pr-maker-world").boxed_local()
            }),
            ("the maker settings scene plays", || {
                play("pr-maker-settings").boxed_local()
            }),
            ("the space cruise scene plays", || {
                play("pr-space-cruise").boxed_local()
            }),
            ("the pr-campfire-light scene plays", || {
                play("pr-campfire-light").boxed_local()
            }),
            ("the pr-harvest scene plays", || {
                play("pr-harvest").boxed_local()
            }),
            ("the pr-loading-screen scene plays", || {
                play("pr-loading-screen").boxed_local()
            }),
            ("the controls scene plays", || {
                play("pr-controls").boxed_local()
            }),
            ("the pr-intro-open scene plays", || {
                play("pr-intro-open").boxed_local()
            }),
            ("the pr-space-touch scene plays", || {
                play("pr-space-touch").boxed_local()
            }),
            ("the pr-space-gate scene plays", || {
                play("pr-space-gate").boxed_local()
            }),
            ("the pr-space-belt scene plays", || {
                play("pr-space-belt").boxed_local()
            }),
            ("the pr-maker-seeded scene plays", || {
                play("pr-maker-seeded").boxed_local()
            }),
            ("the pr-maker-placing scene plays", || {
                play("pr-maker-placing").boxed_local()
            }),
            ("the pr-maker-placing-line scene plays", || {
                play("pr-maker-placing-line").boxed_local()
            }),
            ("the pr-maker-phone-tools scene plays", || {
                play("pr-maker-phone-tools").boxed_local()
            }),
            ("the pr-shop-narrow scene plays", || {
                play("pr-shop-narrow").boxed_local()
            }),
            ("the pr-chop-tools scene plays", || {
                play("pr-chop-tools").boxed_local()
            }),
            ("the pr-night-glow scene plays", || {
                play("pr-night-glow").boxed_local()
            }),
            ("the pr-crashed-ship scene plays", || {
                play("pr-crashed-ship").boxed_local()
            }),
            ("the space landing scene plays", || {
                play("pr-space-land").boxed_local()
            }),
        ],
    );
}
