use super::*;

fn swim(wake: &mut Wake, frames: usize, step: f32) {
    for i in 0..frames {
        wake.advance(16.0, Some((i as f32 * step, 0.0)));
    }
}

#[test]
fn a_swimmer_floating_still_stirs_a_small_ring_and_leaves_no_trail() {
    let mut wake = Wake::default();
    swim(&mut wake, 60, 0.0);

    let points = wake.points();
    assert!(points[0][2] > 0.3 && points[0][2] < 0.4);
    assert!(points[1..].iter().all(|p| p[2] == 0.0));
}

#[test]
fn swimming_fast_strengthens_the_wake_and_leaves_a_trail_behind() {
    let mut wake = Wake::default();
    swim(&mut wake, 120, 0.06);

    let points = wake.points();
    assert!(points[0][2] > 0.8);
    assert!(points[1][2] > 0.0 && points[1][0] <= points[0][0]);
    assert!(points[1][0] > points[2][0]);
}

#[test]
fn the_wake_dies_away_once_the_player_leaves_the_water() {
    let mut wake = Wake::default();
    swim(&mut wake, 120, 0.06);

    for _ in 0..400 {
        wake.advance(16.0, None);
    }

    assert!(wake.points().iter().all(|p| p[2] == 0.0));
}
