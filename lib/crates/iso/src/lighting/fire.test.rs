use super::*;

#[test]
fn the_shadow_falls_away_from_the_fire() {
    let east = fire_projection((6.5, 4.5), (4.5, 4.5)).unwrap();
    assert!(east.dir_x > 0.99 && east.dir_y.abs() < 0.06);
    let north = fire_projection((4.5, 2.5), (4.5, 4.5)).unwrap();
    assert!(north.dir_y < -0.99 && north.dir_x.abs() < 0.06);
}

#[test]
fn a_nearer_caster_throws_a_longer_shadow() {
    let near = fire_projection((5.5, 4.5), (4.5, 4.5)).unwrap();
    let far = fire_projection((7.5, 4.5), (4.5, 4.5)).unwrap();
    assert!(near.stretch > far.stretch);
    assert!(near.stretch <= MAX_STRETCH + 1e-9 && far.stretch >= MIN_STRETCH - 1e-9);
}

#[test]
fn nothing_past_the_reach_is_shaded() {
    assert!(fire_projection((4.5 + FIRE_SHADOW_REACH + 0.1, 4.5), (4.5, 4.5)).is_none());
}

#[test]
fn a_caster_on_the_fire_does_not_blow_up() {
    let on = fire_projection((4.5, 4.5), (4.5, 4.5)).unwrap();
    assert!(on.dir_x.is_finite() && on.dir_y.is_finite() && on.stretch <= MAX_STRETCH);
}

#[test]
fn close_directions_round_to_the_same_step() {
    let a = fire_projection((6.5, 4.5), (4.5, 4.5)).unwrap();
    let b = fire_projection((6.5, 4.52), (4.5, 4.5)).unwrap();
    assert_eq!((a.dir_x, a.dir_y), (b.dir_x, b.dir_y));
}

#[test]
fn the_strength_fades_to_nothing_at_the_edge() {
    assert!((fire_shadow_strength(0.0) - 1.0).abs() < 1e-9);
    assert_eq!(fire_shadow_strength(FIRE_SHADOW_REACH), 0.0);
    assert!(fire_shadow_strength(1.0) > fire_shadow_strength(2.0));
}
