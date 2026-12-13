use super::*;

#[test]
fn a_rarer_pickup_throws_more_sparks() {
    let counts: Vec<usize> = [
        ItemRarity::Common,
        ItemRarity::Uncommon,
        ItemRarity::Rare,
        ItemRarity::Epic,
        ItemRarity::Legendary,
    ]
    .map(spark_count)
    .to_vec();
    assert_eq!(counts, [8, 12, 16, 20, 24]);
}

#[test]
fn sparks_rise_then_burn_out() {
    let mut sparks = PickupSparks::default();
    sparks.burst(ItemRarity::Rare, (3.0, 4.0), 0.5, 0.0);
    assert_eq!(sparks.sparks.len(), 16);
    sparks.update(100.0);
    assert!(sparks.sparks.iter().all(|spark| spark.z > 0.5));
    sparks.update(2000.0);
    assert_eq!(sparks.sparks.len(), 0);
}

#[test]
fn the_air_holds_a_bounded_number() {
    let mut sparks = PickupSparks::default();
    for _ in 0..20 {
        sparks.burst(ItemRarity::Legendary, (0.0, 0.0), 0.0, 0.0);
    }
    assert_eq!(sparks.sparks.len(), MAX_SPARKS);
}

#[test]
fn a_burst_is_drawn_as_voxels() {
    let mut sparks = PickupSparks::default();
    sparks.burst(ItemRarity::Common, (1.0, 1.0), 0.2, 0.0);
    let projection = ProjectionConfig {
        tile_width: 64.0,
        tile_height: 32.0,
        elevation_step: Some(16.0),
        origin_x: 0.0,
        origin_y: 0.0,
    };
    let mut draws = Vec::new();
    sparks.update(200.0);
    let mut emissive = Vec::new();
    sparks.collect(projection, (&mut draws, &mut emissive), 0.0);
    assert!(emissive.is_empty());
    // Each spark and its layers of glow.
    assert_eq!(draws.len(), 8 * (1 + HALO_LAYERS.len()));
}

#[test]
fn at_night_the_sparks_move_to_the_pass_that_shines_over_the_tint() {
    let mut sparks = PickupSparks::default();
    sparks.burst(ItemRarity::Common, (1.0, 1.0), 0.2, 0.0);
    let projection = ProjectionConfig {
        tile_width: 64.0,
        tile_height: 32.0,
        elevation_step: Some(16.0),
        origin_x: 0.0,
        origin_y: 0.0,
    };
    sparks.update(200.0);
    let (mut draws, mut emissive) = (Vec::new(), Vec::new());
    sparks.collect(projection, (&mut draws, &mut emissive), 1.0);
    assert!(draws.is_empty());
    assert_eq!(emissive.len(), 8 * (1 + HALO_LAYERS.len()));
    // At dusk they are in both, so they fade from one pass to the other.
    let (mut draws, mut emissive) = (Vec::new(), Vec::new());
    sparks.collect(projection, (&mut draws, &mut emissive), 0.5);
    assert_eq!(draws.len(), emissive.len());
}
