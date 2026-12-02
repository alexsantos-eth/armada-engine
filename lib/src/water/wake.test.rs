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

#[test]
fn the_far_end_of_the_trail_fades_without_hopping_when_a_point_is_dropped() {
    let mut wake = Wake::default();
    swim(&mut wake, 200, 0.06);
    let mut before = wake.points();
    let mut worst = 0.0f32;
    for i in 200..400 {
        wake.advance(16.0, Some((i as f32 * 0.06, 0.0)));
        let now = wake.points();
        // A point moves one slot down the trail when a new one is dropped: follow it by position.
        for point in &now[1..] {
            if let Some(old) = before[1..].iter().find(|o| (o[0] - point[0]).abs() < 1e-3) {
                worst = worst.max((point[2] - old[2]).abs());
            }
        }
        before = now;
    }
    assert!(worst < 0.06, "the tail hopped by {worst}");
}
