use super::*;

#[test]
fn zones_are_deterministic_and_stay_inside_their_zone() {
    let mut found = 0;
    for zx in -20..20 {
        for zy in -20..20 {
            assert_eq!(shaft_of_zone(zx, zy), shaft_of_zone(zx, zy));
            if let Some(shaft) = shaft_of_zone(zx, zy) {
                found += 1;
                let (left, top) = (f64::from(zx * ZONE_TILES), f64::from(zy * ZONE_TILES));
                assert!(shaft.x > left + 0.4 && shaft.x < left + f64::from(ZONE_TILES) - 0.5);
                assert!(shaft.y > top + 0.4 && shaft.y < top + f64::from(ZONE_TILES) - 0.5);
                assert!((0.7..=1.0).contains(&shaft.length));
            }
        }
    }
    let share = f64::from(found) / 1600.0;
    assert!((0.3..0.55).contains(&share), "share {share}");
}

#[test]
fn shafts_around_cover_the_reach_and_follow_the_cell() {
    let near = shafts_around(0, 0);
    assert!(!near.is_empty());
    let far = shafts_around(10_000, -10_000);
    assert_ne!(near, far);
    let span = f64::from((REACH_ZONES + 1) * ZONE_TILES);
    assert!(near.iter().all(|s| s.x.abs() <= span && s.y.abs() <= span));
}

#[test]
fn strength_follows_the_phase() {
    assert_eq!(strength_for(BakePhase::Dawn), 1.0);
    assert!(strength_for(BakePhase::Day) < strength_for(BakePhase::Dawn));
    assert!(strength_for(BakePhase::Day) > 0.0);
    assert_eq!(strength_for(BakePhase::Sunset), 0.0);
    assert_eq!(strength_for(BakePhase::Night), 0.0);
}

#[test]
fn strength_approaches_without_overshooting() {
    assert_eq!(approach(0.0, 1.0, 500.0), 0.4);
    assert_eq!(approach(0.9, 1.0, 500.0), 1.0);
    assert_eq!(approach(1.0, 0.0, 2000.0), 0.0);
    assert_eq!(approach(0.5, 0.5, 100.0), 0.5);
}

#[test]
fn shafts_lean_away_from_the_sides_the_sun_pulls_to() {
    let dawn = lean_for(vec3(0.3287, 0.7716, 0.5446));
    let day = lean_for(vec3(0.6049, 0.1562, 0.7809));
    assert!(dawn < 0.0 && day > 0.0);
    assert!(lean_for(vec3(5.0, -5.0, 0.0)) <= LEAN);
}

#[test]
fn breathing_stays_between_its_bounds() {
    let shaft =
        shaft_of_zone((0..50).find(|z| shaft_of_zone(*z, 0).is_some()).unwrap(), 0).unwrap();
    for step in 0..200 {
        let b = breath(&shaft, f64::from(step) * 0.37);
        assert!((0.7..=1.0).contains(&b));
    }
}
