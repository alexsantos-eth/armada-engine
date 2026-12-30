use super::*;

const SCREEN: (f32, f32) = (960.0, 960.0);
const TILE: (f32, f32) = (100.0, 50.0);

fn fades() -> Vec<Fade> {
    (0..STEPS)
        .map(|step| Fade::at(step as f32 / (STEPS - 1) as f32))
        .collect()
}

fn lamp(x: f32, y: f32) -> FireLight {
    FireLight {
        x,
        y,
        intensity: 0.3,
        radius: 3.2,
    }
}

fn index(x: f32, y: f32) -> usize {
    let texel = SCREEN.0 / FIRE_MAP_SIDE as f32;
    (y / texel) as usize * FIRE_MAP_SIDE + (x / texel) as usize
}

#[test]
fn no_light_reads_as_exactly_none() {
    assert_eq!(aim_texel(Vec3::ZERO), [128, 128, 128, 255]);
    assert_eq!(glow_texel(Vec3::ZERO), [0, 0, 0, 255]);
}

#[test]
fn a_texel_gives_back_the_light_it_was_written_with() {
    let aim = vec3(0.21, -0.3, 0.11);
    let texel = aim_texel(aim);
    for (byte, value) in texel.iter().zip(aim.to_array()) {
        let read = (f32::from(*byte) - 128.0) / 127.0 * AIM_RANGE;
        assert!((read - value).abs() < 0.003, "{read} {value}");
    }
}

/// A face right-down on screen (`+x`) looks at a fire on its right, and turns its back on one on its left.
#[test]
fn only_the_side_that_looks_at_the_fire_is_lit() {
    let field = aim_field(&[lamp(480.0, 480.0)], SCREEN, TILE, &fades());

    let left_of_it = field[index(400.0, 480.0)];
    let right_of_it = field[index(560.0, 480.0)];

    assert!(left_of_it.x > 0.05, "{left_of_it}");
    assert!(right_of_it.x < -0.05, "{right_of_it}");
}

#[test]
fn the_light_stops_at_the_lamps_reach() {
    let lamps = [lamp(480.0, 480.0)];
    let reach = 3.2 * TILE.0 * std::f32::consts::FRAC_1_SQRT_2;

    let aim = aim_field(&lamps, SCREEN, TILE, &fades());
    let glow = glow_field(&lamps, SCREEN, TILE, 0.3, &fades());

    assert!(glow[index(480.0 + reach * 0.8, 480.0)].x > 0.0);
    assert_eq!(aim[index(480.0 + reach + 20.0, 480.0)], Vec3::ZERO);
    assert_eq!(glow[index(480.0 + reach + 20.0, 480.0)], Vec3::ZERO);
}

/// Two fires side by side never glow brighter than the stronger one.
#[test]
fn the_glow_of_two_fires_is_the_strongest_and_not_their_sum() {
    let one = glow_field(&[lamp(480.0, 480.0)], SCREEN, TILE, 0.3, &fades());
    let two = glow_field(
        &[lamp(480.0, 480.0), lamp(480.0, 480.0)],
        SCREEN,
        TILE,
        0.3,
        &fades(),
    );

    assert_eq!(one, two);
}

#[test]
fn a_fire_off_the_screen_paints_only_what_it_reaches() {
    let field = aim_field(&[lamp(-40.0, -40.0)], SCREEN, TILE, &fades());
    assert_ne!(field[0], Vec3::ZERO);
    let far = aim_field(&[lamp(-4000.0, 9000.0)], SCREEN, TILE, &fades());
    assert!(far.iter().all(|aim| *aim == Vec3::ZERO));
}

/// The shaders undo the ranges with constants of their own.
#[test]
fn the_shaders_read_the_maps_with_the_ranges_they_are_written_with() {
    let scene = include_str!("scene_material.rs");
    let grade = include_str!("grade.rs");
    assert!(scene.contains(&format!("const float AIM_RANGE = {AIM_RANGE:?};")));
    assert!(grade.contains(&format!("const float WASH_RANGE = {WASH_RANGE:?};")));
    assert!(grade.contains(&format!("const float BLOOM_RANGE = {BLOOM_RANGE:?};")));
}
