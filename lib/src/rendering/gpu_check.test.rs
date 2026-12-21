use super::*;
use crate::rendering::depth_of_field::{DepthMaterial, DepthTarget};
use crate::rendering::glow_material::{GlowMaterial, GlowTarget};
use crate::rendering::grade::{GradeMaterial, grade_for};
use crate::rendering::render_target::SceneTarget;
use crate::rendering::scene_material::SceneMaterial;
use iso::lighting::BakePhase;

fn one_pixel(color: [u8; 4]) -> Texture2D {
    Texture2D::from_rgba8(1, 1, &color)
}

fn every_shader_compiles() {
    SceneMaterial::load(&one_pixel([0; 4]), one_pixel([128, 128, 255, 255])).expect("scene");
    GradeMaterial::load().expect("grade");
    DepthMaterial::load().expect("depth");
    GlowMaterial::load().expect("glow");
}

fn the_scene_target_keeps_what_is_drawn_in_it() {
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
        0.0,
        (&[], (1.0, 1.0)),
    );
    let frame = get_screen_data();
    assert_eq!(
        frame.get_image_data()[100 * frame.width() + 100],
        [255, 0, 0, 255]
    );
}

fn presenting_through_the_grade_draws_an_opaque_frame() {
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
        0.0,
        (&[], (1.0, 1.0)),
    );
    let frame = get_screen_data();
    let pixel = frame.get_image_data()[100 * frame.width() + 100];
    assert_eq!(pixel[3], 255);
    assert!(pixel[0] > 0 && pixel[1] > 0 && pixel[2] > 0, "{pixel:?}");
}

#[test]
fn gpu_checks_run_on_a_real_opengl_context() {
    run_suite(
        "rendering::gpu_check::tests::gpu_checks_run_on_a_real_opengl_context",
        &[
            ("every shader compiles", every_shader_compiles),
            (
                "the scene target keeps what is drawn in it",
                the_scene_target_keeps_what_is_drawn_in_it,
            ),
            (
                "presenting through the grade draws an opaque frame",
                presenting_through_the_grade_draws_an_opaque_frame,
            ),
        ],
    );
}
