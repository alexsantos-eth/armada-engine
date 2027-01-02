//! Tests for the spikes of light of a blow.

use super::*;

const PROJECTION: ProjectionConfig = ProjectionConfig {
    tile_width: 128.0,
    tile_height: 64.0,
    elevation_step: Some(64.0),
    origin_x: 0.0,
    origin_y: 0.0,
};

/// How many draws `flare` queues.
fn queued(flare: &Flare) -> usize {
    let mut glows = Vec::new();
    flare.collect(AirPoint::default(), PROJECTION, &mut glows);
    glows.len()
}

#[test]
fn a_flare_opens_with_a_heart_and_an_edge_to_each_spike_and_goes_out() {
    let mut flare = Flare::new((9, (1, 2)), 0.5, 200.0, &mut Scatter::new(3));
    assert_eq!(queued(&flare), 18);
    assert!(flare.advance(100.0) && queued(&flare) > 0);
    assert!(!flare.advance(100.0));
    assert_eq!(queued(&flare), 0);
}

#[test]
fn fewer_spikes_are_thicker() {
    let wide = |count: usize| {
        let all = spikes(count, &mut Scatter::new(3));
        all.iter().map(|one| one.wide).sum::<f64>() / count as f64
    };
    assert!(wide(8) > 1.6 * wide(17));
}
