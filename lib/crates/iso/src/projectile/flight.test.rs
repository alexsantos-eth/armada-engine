use super::*;

fn flat(top: f64) -> impl Fn(i32, i32) -> Option<Floor> {
    move |_, _| Some(Floor { top, water: false })
}

fn east() -> GridPoint {
    GridPoint { x: 1.0, y: 0.0 }
}

#[test]
fn power_scales_the_speed_between_the_range() {
    let weak = launch_velocity(east(), 0.0);
    let strong = launch_velocity(east(), 1.0);
    assert_eq!(weak[0], SPEED_RANGE.0);
    assert_eq!(strong[0], SPEED_RANGE.1);
    assert_eq!(weak[2], LOFT);
    assert_eq!(strong[2], LOFT);
}

#[test]
fn power_outside_the_range_or_not_a_number_is_clamped() {
    assert_eq!(launch_velocity(east(), 5.0)[0], SPEED_RANGE.1);
    assert_eq!(launch_velocity(east(), -1.0)[0], SPEED_RANGE.0);
    assert_eq!(launch_velocity(east(), f64::NAN)[0], SPEED_RANGE.0);
}

#[test]
fn a_shot_arcs_up_and_comes_down_on_the_ground() {
    let ground = flat(0.0);
    let mut shot = Flight::thrown([0.5, 0.5, 1.0], east(), 1.0);
    let mut peak: f64 = 1.0;
    let mut landed = None;
    for _ in 0..600 {
        let hit = shot.step(&ground);
        peak = peak.max(shot.body.at[2]);
        if hit.is_some() && landed.is_none() {
            landed = hit;
        }
    }
    assert!(peak > 1.5);
    assert_eq!(landed, Some(Impact::Ground));
    assert!(shot.body.at[0] > 3.0);
    assert!(shot.body.resting);
}

#[test]
fn a_taller_column_turns_the_shot_back() {
    let wall = |x: i32, _| {
        Some(Floor {
            top: if x >= 3 { 6.0 } else { 0.0 },
            water: false,
        })
    };
    let mut shot = Flight::thrown([1.5, 0.5, 0.2], east(), 1.0);
    let mut hits = Vec::new();
    for _ in 0..600 {
        if let Some(hit) = shot.step(&wall) {
            hits.push(hit);
        }
    }
    assert!(hits.contains(&Impact::Wall));
    assert!(shot.body.at[0] < 3.0);
}

#[test]
fn a_shot_that_lies_still_goes_out_after_its_ember() {
    let ground = flat(0.0);
    let mut shot = Flight::thrown([0.5, 0.5, 0.0], east(), 0.0);
    while !shot.body.resting {
        shot.step(&ground);
    }
    assert!(!shot.spent());
    assert_eq!(shot.glow(), 1.0);
    let steps = (EMBER_MS / (FALL_STEP * 1000.0)).ceil() as usize + 1;
    for _ in 0..steps / 2 {
        shot.step(&ground);
    }
    assert!(shot.glow() < 1.0 && shot.glow() > 0.0);
    for _ in 0..steps {
        shot.step(&ground);
    }
    assert!(shot.spent());
    assert_eq!(shot.glow(), 0.0);
}

#[test]
fn a_shot_into_water_stops_with_a_ground_impact() {
    let sea = |_, _| {
        Some(Floor {
            top: 0.0,
            water: true,
        })
    };
    let mut shot = Flight::thrown([0.5, 0.5, 0.5], east(), 0.5);
    let mut landed = false;
    for _ in 0..600 {
        landed |= shot.step(&sea) == Some(Impact::Ground);
    }
    assert!(landed);
    assert!(shot.body.afloat);
}
