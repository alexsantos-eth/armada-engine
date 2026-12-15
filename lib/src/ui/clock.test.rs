//! Tests for painting the day dial's sky.

use super::*;
use iso::lighting::BakePhase;

const SKY: [[u8; 3]; 7] = [
    [200, 0, 0],
    [0, 200, 0],
    [0, 0, 200],
    [200, 200, 0],
    [200, 0, 200],
    [0, 200, 200],
    [100, 100, 100],
];

fn pixel(bytes: &[u8], col: usize, row: usize) -> [u8; 4] {
    let at = (row * SIDE + col) * 4;
    bytes[at..at + 4].try_into().unwrap()
}

#[test]
fn the_corners_are_clear_and_the_middle_is_painted() {
    let bytes = paint(&SKY, BakePhase::Day);
    assert_eq!(bytes.len(), SIDE * SIDE * 4);
    assert_eq!(pixel(&bytes, 0, 0)[3], 0);
    assert_eq!(pixel(&bytes, SIDE - 1, SIDE - 1)[3], 0);
    assert_eq!(pixel(&bytes, SIDE / 2, SIDE / 4)[3], 255);
}

#[test]
fn noon_is_on_top_and_midnight_at_the_bottom() {
    let bytes = paint(&SKY, BakePhase::Day);
    let top = pixel(&bytes, SIDE / 2, SIDE / 4);
    assert_eq!(top[..3], [0, 0, 200], "the day's blue under noon");
    let bottom = pixel(&bytes, SIDE / 2, SIDE * 3 / 4);
    assert_eq!(bottom[..3], [60, 60, 60], "the dimmed night under midnight");
}

#[test]
fn the_dawn_is_on_the_left_and_the_sunset_on_the_right() {
    let bytes = paint(&SKY, BakePhase::Dawn);
    let left = pixel(&bytes, SIDE / 4 - 6, SIDE / 2 - 2);
    assert_eq!(left[..3], [200, 0, 0], "the ruling dawn keeps its colour");
    let right = pixel(&bytes, SIDE * 3 / 4 + 6, SIDE / 2 - 2);
    assert_eq!(right[..3], [120, 0, 120], "the sunset dims");
}

#[test]
fn only_the_ruling_phase_keeps_its_full_colour() {
    for (index, phase) in PHASES.iter().enumerate() {
        let bytes = paint(&SKY, *phase);
        let full = SKY[index];
        let found = bytes
            .chunks(4)
            .filter(|px| px[3] == 255 && px[..3] == full)
            .count();
        assert!(found > 100, "{phase:?} shows {found} full pixels");
    }
}
