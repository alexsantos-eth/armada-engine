use super::*;

const ANCHOR: Anchor = Anchor {
    x: 10.0,
    y: 10.0,
    head: 0.8,
};

fn run(wisp: &mut Wisp, frames: usize) {
    for _ in 0..frames {
        wisp.update(16.0, ANCHOR);
    }
}

#[test]
fn it_appears_by_the_player_and_stays_close() {
    let mut wisp = Wisp::default();
    run(&mut wisp, 600);
    let (x, y, z) = wisp.position();
    assert!((x - ANCHOR.x).hypot(y - ANCHOR.y) < 1.6);
    assert!(z > ANCHOR.head - 0.2 && z < ANCHOR.head + 0.9);
}

#[test]
fn it_mostly_trails_behind_a_walking_player() {
    let mut wisp = Wisp::default();
    let mut calm = 0;
    let frames = 1500;
    for i in 0..frames {
        let anchor = Anchor {
            x: 10.0 + 0.02 * f64::from(i),
            ..ANCHOR
        };
        wisp.update(16.0, anchor);
        if !wisp.darting() && !wisp.circling() {
            assert!(wisp.position().0 < anchor.x + 0.3 || i < 60);
            calm += 1;
        }
    }
    assert!(calm * 100 > frames * 70);
}

#[test]
fn now_and_then_it_circles_or_darts_and_sheds_sparks() {
    let mut wisp = Wisp::default();
    let (mut laps, mut darts) = (0, 0);
    let (mut was_lap, mut was_dart) = (false, false);
    for _ in 0..6000 {
        wisp.update(16.0, ANCHOR);
        laps += i32::from(wisp.circling() && !was_lap);
        darts += i32::from(wisp.darting() && !was_dart);
        was_lap = wisp.circling();
        was_dart = wisp.darting();
    }
    assert!(laps >= 2 && darts >= 1);
    assert!(wisp.live() <= MAX_SPARKS);
}

#[test]
fn it_follows_a_player_who_runs_away() {
    let mut wisp = Wisp::default();
    run(&mut wisp, 10);
    let far = Anchor { x: 30.0, ..ANCHOR };
    for _ in 0..300 {
        wisp.update(16.0, far);
    }
    assert!((wisp.position().0 - 30.0).abs() < 1.6);
}

#[test]
fn a_stalled_frame_does_not_fling_it() {
    let mut wisp = Wisp::default();
    run(&mut wisp, 10);
    wisp.update(5000.0, ANCHOR);
    assert!((wisp.position().0 - ANCHOR.x).abs() < 2.0);
}

#[test]
fn it_lights_brighter_when_it_darts() {
    let mut wisp = Wisp::default();
    let mut best = 0.0f32;
    for _ in 0..3000 {
        wisp.update(16.0, ANCHOR);
        best = best.max(wisp.lamp().light);
    }
    assert!(best > WISP_LIGHT * 1.2);
}
