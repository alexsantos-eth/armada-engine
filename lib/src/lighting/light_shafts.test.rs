use super::*;

#[test]
fn strength_follows_the_phase() {
    assert!(strength_for(BakePhase::Dawn) > 0.0);
    assert!(strength_for(BakePhase::Dawn) < 1.0 && strength_for(BakePhase::Day) < 1.0);
    assert!(strength_for(BakePhase::Day) > 0.0);
    assert!(strength_for(BakePhase::Morning) > 0.0 && strength_for(BakePhase::Afternoon) > 0.0);
    assert_eq!(strength_for(BakePhase::Dusk), 0.0);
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
    let shaft = Shaft {
        x: 0.0,
        y: 0.0,
        width: 2.0,
        length: 1.0,
        phase: 0.3,
    };
    for step in 0..200 {
        let b = breath(&shaft, f64::from(step) * 0.37);
        assert!((0.7..=1.0).contains(&b));
    }
}

#[test]
fn hashes_differ_between_blocks() {
    assert_ne!(zone_hash(0, 0), zone_hash(5, 0));
    assert_eq!(zone_hash(3, 4), zone_hash(3, 4));
}

fn shipped_field() -> WorldSettlements {
    let entities: iso::entities::EntityCatalog =
        serde_json::from_str(include_str!("../../data/entities.json")).expect("entities");
    let biomes = iso::biomes::parse_biomes(include_str!("../../data/biomes.json"), &entities)
        .expect("biomes");
    let wfc = iso::entities::wfc::parse_wfc(
        include_str!("../../data/wfc.json"),
        &entities,
        Some(&biomes),
    )
    .expect("wfc");
    let catalog = iso::settlements::parse_settlements(
        include_str!("../../data/settlements.json"),
        &entities,
        &wfc,
    )
    .expect("settlements");
    WorldSettlements::new(7, &catalog)
}

#[test]
fn shafts_stay_inside_villages_at_most_three_each() {
    let field = shipped_field();
    let spacing = field.catalog().spacing;
    let mut villages = 0;
    for site_y in -3..3 {
        for site_x in -3..3 {
            let found = (site_y * spacing..(site_y + 1) * spacing)
                .step_by(3)
                .find_map(|y| {
                    (site_x * spacing..(site_x + 1) * spacing)
                        .step_by(3)
                        .find_map(|x| field.settlement_at(x, y))
                });
            let Some(village) = found else { continue };
            villages += 1;
            let shafts = village_shafts(&village);
            assert!(!shafts.is_empty() && shafts.len() <= MAX_PER_VILLAGE);
            assert_eq!(shafts, village_shafts(&village));
            for shaft in shafts {
                assert!(
                    field
                        .settlement_at(shaft.x as i32, shaft.y as i32)
                        .is_some()
                );
            }
        }
    }
    assert!(villages > 0, "no village found");
}

#[test]
fn shafts_around_a_village_include_its_own_once() {
    let field = shipped_field();
    let spacing = field.catalog().spacing;
    let village = (0..spacing)
        .step_by(3)
        .find_map(|y| {
            (0..spacing)
                .step_by(3)
                .find_map(|x| field.settlement_at(x, y))
        })
        .expect("a village in the first site");
    let own = village_shafts(&village);
    let around = shafts_around(&field, village.center.x, village.center.y);
    for shaft in &own {
        assert_eq!(around.iter().filter(|other| *other == shaft).count(), 1);
    }
}

#[test]
fn the_smooth_step_runs_from_zero_to_one_and_holds_outside() {
    assert_eq!(smooth(0.0, 1.0, -1.0), 0.0);
    assert_eq!(smooth(0.0, 1.0, 2.0), 1.0);
    assert!((smooth(0.0, 1.0, 0.5) - 0.5).abs() < 1e-6);
}

#[test]
fn the_light_takes_its_alpha_from_the_caller() {
    assert_eq!(colour(0.25).a, 0.25);
}
