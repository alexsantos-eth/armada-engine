//! Tests for the wisp's bursts of heat.

use super::*;

const PROJECTION: ProjectionConfig = ProjectionConfig {
    tile_width: 128.0,
    tile_height: 64.0,
    elevation_step: Some(64.0),
    origin_x: 0.0,
    origin_y: 0.0,
};

fn embers(ms: f64) -> (Vec<SpriteDraw>, Vec<SpriteDraw>) {
    let mut blasts = Blasts::default();
    blasts.burst(GridPoint { x: 2.0, y: 3.0 }, 1.0, 2.0);
    blasts.advance(ms);
    let (mut draws, mut glows) = (Vec::new(), Vec::new());
    blasts.collect(PROJECTION, (&mut draws, &mut glows), 1.0);
    (draws, glows)
}

#[test]
fn a_burst_throws_a_ring_of_embers_with_one_light() {
    let (draws, glows) = embers(100.0);
    assert_eq!(draws.len(), EMBERS);
    assert_eq!(glows.len(), 1);
}

#[test]
fn a_spent_burst_leaves_nothing() {
    let (draws, glows) = embers(BLAST_MS);
    assert!(draws.is_empty() && glows.is_empty());
}

#[test]
fn by_day_the_light_is_drawn_with_the_scene() {
    let mut blasts = Blasts::default();
    blasts.burst(GridPoint { x: 0.0, y: 0.0 }, 0.0, 1.5);
    let (mut draws, mut glows) = (Vec::new(), Vec::new());
    blasts.collect(PROJECTION, (&mut draws, &mut glows), 0.0);
    assert_eq!(draws.len(), EMBERS + 1);
    assert!(glows.is_empty());
}
