//! Tests for the numbers of the damage raiders take.

use super::*;
use crate::combat::fx::over;

const VIEW: ProjectionConfig = ProjectionConfig {
    tile_width: 100.0,
    tile_height: 50.0,
    elevation_step: Some(40.0),
    origin_x: 400.0,
    origin_y: 300.0,
};

fn head() -> AirPoint {
    over(GridPoint { x: 2.0, y: 1.0 }, 1.0)
}

#[test]
fn a_number_pops_climbs_and_goes_away() {
    let mut numbers = Numbers::default();
    numbers.add(1, head(), 5.0, Tone::Blow);
    let start = numbers.laid(VIEW)[0].clone();
    assert_eq!(start.text, "5");
    assert!(start.scale < 0.5);
    numbers.advance(82.0);
    let popped = numbers.laid(VIEW)[0].clone();
    assert!(popped.scale > 1.3, "{}", popped.scale);
    assert!(popped.middle.1 < start.middle.1);
    numbers.advance(200.0);
    let rest = numbers.laid(VIEW)[0].clone();
    assert!((rest.scale - 1.0).abs() < 1e-3);
    numbers.advance(350.0);
    let leaving = numbers.laid(VIEW)[0].clone();
    assert!(leaving.scale > 0.0 && leaving.scale < 0.5);
    numbers.advance(100.0);
    assert!(numbers.laid(VIEW).is_empty());
}

#[test]
fn hits_at_once_add_up_and_the_next_ones_go_apart() {
    let mut numbers = Numbers::default();
    numbers.add(1, head(), 5.0, Tone::Blow);
    numbers.add(1, head(), 4.4, Tone::Blow);
    numbers.add(2, head(), 3.0, Tone::Blow);
    numbers.add(1, head(), 1.0, Tone::Bite(Ailment::Burn));
    let texts: Vec<String> = numbers.laid(VIEW).into_iter().map(|one| one.text).collect();
    assert_eq!(texts, ["1", "9", "3"], "bites under the blows");
    numbers.advance(SAME_MS);
    numbers.add(1, head(), 5.0, Tone::Blow);
    numbers.advance(150.0);
    let laid = numbers.laid(VIEW);
    assert_eq!(laid.len(), 4);
    assert!((laid[1].middle.0 - laid[3].middle.0).abs() > 4.0);
}

#[test]
fn the_least_important_number_makes_room() {
    let mut numbers = Numbers::default();
    numbers.add(0, head(), 30.0, Tone::Critical);
    numbers.add(1, head(), 1.0, Tone::Bite(Ailment::Venom));
    for id in 2..60 {
        numbers.add(id, head(), 5.0, Tone::Blow);
    }
    let laid = numbers.laid(VIEW);
    assert_eq!(laid.len(), NUMBERS_MAX);
    assert_eq!(laid[NUMBERS_MAX - 1].tone, Tone::Critical, "drawn last");
    assert!(!laid.iter().any(|one| matches!(one.tone, Tone::Bite(_))));
}

#[test]
fn a_scratch_still_tells_one() {
    let mut numbers = Numbers::default();
    numbers.add(1, head(), 0.2, Tone::Blow);
    assert_eq!(numbers.laid(VIEW)[0].text, "1");
}
