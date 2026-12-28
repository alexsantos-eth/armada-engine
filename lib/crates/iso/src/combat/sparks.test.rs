//! Tests for the experience on the ground.

use super::*;

const HERE: GridPoint = GridPoint { x: 0.0, y: 0.0 };

fn far(x: f64) -> GridPoint {
    GridPoint { x, y: 0.0 }
}

fn gather(sparks: &mut Sparks, ticks: usize) -> u32 {
    (0..ticks).map(|_| sparks.step(HERE, 0.0, 2.0)).sum()
}

#[test]
fn a_spark_hangs_and_then_flies_to_a_player_nearby() {
    let mut sparks = Sparks::default();
    sparks.drop(far(1.5), 1.0, 3);
    assert_eq!(gather(&mut sparks, 7), 0);
    assert_eq!(sparks.list()[0].at, far(1.5));
    assert_eq!(gather(&mut sparks, 40), 3);
    assert!(sparks.list().is_empty());
}

#[test]
fn a_spark_far_away_waits_until_it_is_called() {
    let mut sparks = Sparks::default();
    sparks.drop(far(9.0), 0.0, 1);
    assert_eq!(gather(&mut sparks, 100), 0);
    sparks.call_all();
    assert_eq!(gather(&mut sparks, 100), 1);
}

#[test]
fn a_full_ground_melts_the_newest_into_the_nearest() {
    let mut sparks = Sparks::default();
    for at in 0..SPARKS_MAX {
        sparks.drop(far(10.0 + at as f64), 0.0, 1);
    }
    sparks.drop(far(12.2), 0.0, 5);
    assert_eq!(sparks.list().len(), SPARKS_MAX);
    assert_eq!(sparks.list()[2].worth, 6);
    sparks.clear();
    assert!(sparks.list().is_empty());
}
