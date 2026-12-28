//! Tests for how the figures of the fight turn and walk.

use super::*;

const EAST: GridPoint = GridPoint { x: 1.0, y: -1.0 };
const SOUTH: GridPoint = GridPoint { x: 1.0, y: 1.0 };

fn at(x: f64) -> GridPoint {
    GridPoint { x, y: 0.0 }
}

#[test]
fn a_whole_stride_goes_through_every_column_once() {
    let mut gait = Gait::new(8, EAST, at(0.0));
    let poses: Vec<usize> = (0..WALK_POSES)
        .map(|_| gait.stride(STRIDE / WALK_POSES as f64 + 1e-9, 1.0))
        .collect();
    assert_eq!(poses, [2, 3, 4, 5, 6, 7, 8, 1]);
    let mut big = Gait::new(8, EAST, at(0.0));
    assert_eq!(big.stride(STRIDE / 2.0, 2.0), 3);
}

#[test]
fn it_tells_how_far_it_went_and_turns_with_time() {
    let mut gait = Gait::new(8, EAST, at(0.0));
    assert_eq!(gait.facing(), 0);
    assert!((gait.step(SOUTH, at(0.5), TURN_MS) - 0.5).abs() < 1e-9);
    assert_eq!(gait.facing(), 1);
    assert_eq!(gait.step(SOUTH, at(0.5), 0.0), 0.0);
    assert_eq!(gait.facing(), 1);
    gait.step(SOUTH, at(0.5), TURN_MS * 40.0);
    assert_eq!(gait.facing(), facing_of(SOUTH) as usize);
}
