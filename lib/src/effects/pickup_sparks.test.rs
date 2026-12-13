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
    sparks.collect(projection, &mut draws);
    assert_eq!(draws.len(), 8);
}

#[test]
fn the_sparks_glow_until_they_burn_out() {
    let mut sparks = PickupSparks::default();
    assert!(sparks.lamp().is_none());
    sparks.burst(ItemRarity::Epic, (3.0, 4.0), 0.5, 0.0);
    sparks.update(300.0);
    let lamp = sparks.lamp().expect("lit");
    assert!(lamp.steady && lamp.light > 0.0);
    assert_eq!((lamp.x, lamp.y), (3.0, 4.0));
    sparks.update(2000.0);
    assert!(sparks.lamp().is_none());
}

#[test]
fn the_glow_takes_the_colour_of_the_sparks() {
    let mut sparks = PickupSparks::default();
    sparks.burst(ItemRarity::Rare, (0.0, 0.0), 0.5, 0.0);
    let lamp = sparks.lamp().expect("lit");
    assert_eq!(lamp.tint, Some(ItemRarity::Rare.spark_tones()[1]));
}

#[test]
fn the_glow_follows_the_player() {
    let mut sparks = PickupSparks::default();
    sparks.burst(ItemRarity::Common, (3.0, 4.0), 1.0, 0.0);
    sparks.follow((5.0, 6.0), 0.6);
    let lamp = sparks.lamp().expect("lit");
    assert_eq!((lamp.x, lamp.y), (5.0, 6.0));
    assert!((lamp.ground - (0.6 - FIRE_LIGHT_HEIGHT)).abs() < 1e-9);
}

#[test]
fn the_glow_casts_no_shadows() {
    let mut sparks = PickupSparks::default();
    sparks.burst(ItemRarity::Common, (0.0, 0.0), 0.5, 0.0);
    assert!(!sparks.lamp().expect("lit").shadows);
}
