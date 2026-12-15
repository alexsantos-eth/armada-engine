//! Tests for the trophy's place and spin.

use super::*;

#[test]
fn the_trophy_stands_a_fixed_offset_from_the_spawn() {
    let cell = trophy_cell(WorldCoord { x: 10, y: 20 });
    assert_eq!(cell, WorldCoord { x: 11, y: 20 });
}

#[test]
fn the_spin_runs_through_every_frame_and_wraps() {
    let frames = 24;
    assert_eq!(spin_frame(0.0, frames), 0);
    assert_eq!(spin_frame(TURN_MS / 2.0, frames), 12);
    assert_eq!(spin_frame(TURN_MS - 1.0, frames), 23);
    assert_eq!(spin_frame(TURN_MS, frames), 0);
    assert_eq!(spin_frame(TURN_MS * 3.5, frames), 12);
}

#[test]
fn a_sheet_with_no_frames_shows_the_first() {
    assert_eq!(spin_frame(1234.0, 0), 0);
}

#[test]
fn time_before_the_start_still_picks_a_frame() {
    assert!(spin_frame(-100.0, 24) < 24);
}
