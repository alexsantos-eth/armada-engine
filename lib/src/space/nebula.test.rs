//! Tests for the nebula behind the loading planet: its clock, its aspect and the quad it fills.

use super::*;

#[test]
fn the_clock_wraps_and_survives_a_broken_time() {
    assert_eq!(clock(12.5), 12.5);
    assert!((clock(CLOCK_WRAP + 3.0) - 3.0).abs() < 1e-3);
    assert_eq!(clock(f64::NAN), 0.0);
    assert_eq!(clock(f64::INFINITY), 0.0);
    assert!(clock(-1.0) >= 0.0);
}

#[test]
fn the_aspect_is_width_over_height_or_one_when_degenerate() {
    assert!((aspect(1600.0, 900.0) - 16.0 / 9.0).abs() < 1e-6);
    assert_eq!(aspect(100.0, 0.0), 1.0);
    assert_eq!(aspect(0.0, 100.0), 1.0);
    assert_eq!(aspect(f32::NAN, 10.0), 1.0);
}

#[test]
fn the_quad_covers_the_screen_with_uvs_from_corner_to_corner() {
    let mesh = quad(800.0, 600.0);
    assert_eq!(mesh.indices, vec![0, 1, 2, 0, 2, 3]);
    let far = &mesh.vertices[2];
    assert_eq!(far.position, vec3(800.0, 600.0, 0.0));
    assert_eq!(far.uv, vec2(1.0, 1.0));
    assert_eq!(mesh.vertices[0].uv, Vec2::ZERO);
    assert!(mesh.texture.is_none());
}

#[test]
fn the_shader_reads_the_uniforms_the_material_declares() {
    for name in ["Time", "Aspect", "Height"] {
        assert!(FRAGMENT.contains(&format!("uniform float {name};")));
    }
    assert!(VERTEX.contains("varying vec2 uv;") && FRAGMENT.contains("varying vec2 uv;"));
}

#[test]
fn the_pass_is_opaque_and_declares_the_clock_and_the_aspect() {
    let params = params();
    assert!(params.pipeline_params.color_blend.is_none());
    let names: Vec<_> = params.uniforms.iter().map(|u| u.name.as_str()).collect();
    assert_eq!(names, ["Time", "Aspect", "Height", "Pan"]);
    assert!(params.textures.is_empty());
}

#[test]
fn the_heading_turns_towards_the_cameras_right() {
    assert!(heading(vec3(0.0, 0.0, 1.0)).abs() < 1e-6);
    assert!(heading(vec3(-1.0, 0.0, 0.0)) > 1.5);
}

#[test]
fn a_full_turn_keeps_adding_up_instead_of_jumping_back() {
    let pi = std::f32::consts::PI;
    let total = unwrap_turn(3.0, 3.0, -3.0);
    assert!((total - (2.0 * pi - 3.0)).abs() < 1e-4, "{total}");
    assert!((unwrap_turn(1.0, 0.2, 0.5) - 1.3).abs() < 1e-6);
}

#[test]
fn the_sky_slides_a_screen_height_per_field_of_view() {
    let pan = pan_for(0.5, vec3(0.0, 0.0, 1.0), 0.5, 600.0);
    assert!((pan.x - 600.0).abs() < 1e-3 && pan.y.abs() < 1e-3);
    let up = pan_for(0.0, vec3(0.0, 1.0, 1.0), 1.0, 100.0);
    assert!((up.y - 100.0 * std::f32::consts::FRAC_PI_4).abs() < 1e-3);
}
