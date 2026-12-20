use super::*;

fn projection() -> ProjectionConfig {
    ProjectionConfig {
        tile_width: 64.0,
        tile_height: 32.0,
        elevation_step: Some(16.0),
        origin_x: 0.0,
        origin_y: 0.0,
    }
}

#[test]
fn leafy_trees_dapple_and_bare_ones_do_not() {
    for kind in [
        "tree",
        "ground_pine",
        "tundra_fir",
        "grove_birch_x",
        "palm_tall",
    ] {
        assert!(has_canopy(kind), "{kind}");
    }
    for kind in [
        "dead_tree",
        "ground_bare_birch",
        "palm_sprout",
        "rock_small",
        "bush",
    ] {
        assert!(!has_canopy(kind), "{kind}");
    }
}

#[test]
fn the_dapples_show_under_a_sun_and_not_in_the_dark() {
    assert_eq!(strength_for(BakePhase::Day), 1.0);
    assert!(strength_for(BakePhase::Dawn) < 1.0);
    assert_eq!(strength_for(BakePhase::Night), 0.0);
}

#[test]
fn the_patch_lies_down_the_shadow_and_no_farther_than_its_cap() {
    let canopy = Canopy {
        x: 5.5,
        y: 5.5,
        ground: 0.0,
    };
    let (x, y) = patch_centre(canopy, (1.0, 0.0), 1.0);
    assert!(x > 5.5 && (y - 5.5).abs() < 1e-9);
    let (far, _) = patch_centre(canopy, (1.0, 0.0), 40.0);
    assert!((far - 5.5 - MAX_REACH).abs() < 1e-9);
}

#[test]
fn every_dapple_stays_inside_its_cell() {
    for time in [0.0, 750.0, 4000.0] {
        let spots = dapples((10.5, 10.5), time);
        assert!(!spots.is_empty());
        for spot in &spots {
            assert!((EDGE..=1.0 - EDGE).contains(&spot.at.0));
            assert!((EDGE..=1.0 - EDGE).contains(&spot.at.1));
            assert!(spot.level > 0.0 && spot.level <= 1.0);
        }
    }
}

#[test]
fn the_dapples_twinkle_over_time() {
    let level = |time: f64| dapples((3.5, 3.5), time)[0].level;
    assert!((level(0.0) - level(900.0)).abs() > 1e-4);
}

#[test]
fn dapples_are_queued_on_dry_ground_by_day_only() {
    let canopies = [Canopy {
        x: 2.5,
        y: 2.5,
        ground: 0.0,
    }];
    let ground = |_: i32, _: i32| Some(0.0);
    let mut draws = Vec::new();
    collect(
        &canopies,
        ((1.0, 0.0), 1.0, 1.0),
        0.0,
        projection(),
        &ground,
        &mut draws,
    );
    assert!(!draws.is_empty());
    let mut dark = Vec::new();
    collect(
        &canopies,
        ((1.0, 0.0), 1.0, 0.0),
        0.0,
        projection(),
        &ground,
        &mut dark,
    );
    assert!(dark.is_empty());
    let water = |_: i32, _: i32| None;
    let mut wet = Vec::new();
    collect(
        &canopies,
        ((1.0, 0.0), 1.0, 1.0),
        0.0,
        projection(),
        &water,
        &mut wet,
    );
    assert!(wet.is_empty());
}
