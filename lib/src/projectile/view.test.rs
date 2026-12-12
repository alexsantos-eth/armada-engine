use super::*;
use iso::projection::GridPoint;

fn flat() -> impl Fn(i32, i32) -> Option<Floor> {
    |_, _| {
        Some(Floor {
            top: 0.0,
            water: false,
        })
    }
}

fn east() -> GridPoint {
    GridPoint { x: 1.0, y: 0.0 }
}

fn run(shots: &mut Shots, ms: f64) {
    let ground = flat();
    let mut left = ms;
    while left > 0.0 {
        shots.advance(16.0, &ground);
        left -= 16.0;
    }
}

#[test]
fn a_throw_makes_a_shot_with_a_lamp() {
    let mut shots = Shots::default();
    assert!(shots.throw([0.5, 0.5, 1.0], east(), 1.0));

    assert_eq!(shots.live(), 1);
    let lamps = shots.lamps();
    assert_eq!(lamps.len(), 1);
    assert!(lamps[0].light > 0.0);
    assert!(lamps[0].steady);
}

#[test]
fn a_second_throw_waits_for_the_cooldown() {
    let mut shots = Shots::default();
    assert!(shots.throw([0.5, 0.5, 1.0], east(), 1.0));
    assert!(!shots.throw([0.5, 0.5, 1.0], east(), 1.0));
    run(&mut shots, COOLDOWN_MS + 20.0);
    assert!(shots.throw([0.5, 0.5, 1.0], east(), 1.0));
    assert_eq!(shots.live(), 2);
}

#[test]
fn a_shot_flies_and_sheds_sparks_on_the_way() {
    let mut shots = Shots::default();
    shots.throw([0.5, 0.5, 1.0], east(), 1.0);
    run(&mut shots, 200.0);

    assert!(shots.sparks() > 0);
    assert!(shots.flights[0].body.at[0] > 1.0);
}

#[test]
fn landing_throws_a_burst_of_sparks() {
    let mut shots = Shots::default();
    shots.throw([0.5, 0.5, 0.2], east(), 0.0);
    let before = shots.sparks();
    run(&mut shots, 700.0);

    assert!(shots.flights[0].body.resting || shots.flights[0].body.at[2] < 0.2);
    assert!(shots.sparks() + before > BURST / 2);
}

#[test]
fn a_shot_goes_out_after_it_lies_still_and_takes_its_light_with_it() {
    let mut shots = Shots::default();
    shots.throw([0.5, 0.5, 0.2], east(), 0.0);
    run(&mut shots, 2000.0);
    let dimmed = shots.lamps();
    assert!(dimmed.is_empty() || dimmed[0].light < SHOT_LIGHT);
    run(&mut shots, 3000.0);

    assert_eq!(shots.live(), 0);
    assert!(shots.lamps().is_empty());
    assert_eq!(shots.sparks(), 0);
}

#[test]
fn only_the_newest_shots_hold_up_a_lamp() {
    let mut shots = Shots::default();
    for _ in 0..5 {
        shots.throw([0.5, 0.5, 1.0], east(), 0.2);
        shots.cooldown_ms = 0.0;
    }

    assert_eq!(shots.live(), 5);
    assert_eq!(shots.lamps().len(), MAX_LAMPS);
}

#[test]
fn the_oldest_shot_gives_way_when_they_are_all_alive() {
    let mut shots = Shots::default();
    for _ in 0..MAX_SHOTS + 3 {
        shots.throw([0.5, 0.5, 1.0], east(), 0.2);
        shots.cooldown_ms = 0.0;
    }

    assert_eq!(shots.live(), MAX_SHOTS);
}

#[test]
fn a_stalled_frame_never_flings_a_shot() {
    let mut shots = Shots::default();
    shots.throw([0.5, 0.5, 1.0], east(), 1.0);
    shots.advance(10_000.0, &flat());

    assert!(shots.flights[0].body.at[0] < 3.0);
}

#[test]
fn the_ember_and_its_sparks_queue_voxels() {
    let mut shots = Shots::default();
    shots.throw([0.5, 0.5, 1.0], east(), 1.0);
    run(&mut shots, 100.0);
    let mut draws = Vec::new();
    shots.collect(
        iso::projection::ProjectionConfig {
            tile_width: 64.0,
            tile_height: 32.0,
            elevation_step: Some(32.0),
            origin_x: 0.0,
            origin_y: 0.0,
        },
        &mut draws,
    );

    assert!(draws.len() >= 2 + shots.sparks());
}
