use super::*;
use crate::assets::sprites::DrawKind;

fn projection() -> ProjectionConfig {
    ProjectionConfig {
        tile_width: 64.0,
        tile_height: 32.0,
        elevation_step: Some(16.0),
        origin_x: 100.0,
        origin_y: 100.0,
    }
}

fn plant() -> BioGlow {
    BioGlow {
        at: FireSpot {
            x: 3.5,
            y: 4.5,
            ground: 1.0,
            light: 0.0,
            steady: true,
        },
        glow: *of("mushrooms").expect("mushrooms glow"),
    }
}

#[test]
fn the_shipped_catalogue_parses_and_names_the_mushrooms() {
    let table = parse(include_str!("../../data/glows.json")).expect("valid");
    assert!(table.contains_key("mushrooms"));
    assert!(of("rock_small").is_none());
}

#[test]
fn a_bad_tone_or_strength_is_refused() {
    assert!(parse(r#"{"a":{"tone":"zz","radius":1,"strength":0.5,"lift":0}}"#).is_err());
    assert!(parse(r#"{"a":{"tone":"ffffff","radius":1,"strength":2,"lift":0}}"#).is_err());
    assert!(parse("not json").is_err());
}

#[test]
fn nothing_glows_by_day() {
    let mut emissive = Vec::new();
    collect(&[plant()], projection(), 0.0, &mut emissive, 0.0);
    assert!(emissive.is_empty());
}

#[test]
fn a_plant_gives_a_pool_on_the_ground_and_a_heart() {
    let mut emissive = Vec::new();
    collect(&[plant()], projection(), 0.0, &mut emissive, 1.0);
    assert_eq!(emissive.len(), 2);
    assert!(
        emissive
            .iter()
            .all(|draw| matches!(draw.kind, DrawKind::Glow { .. }))
    );
}

#[test]
fn the_breath_stays_between_its_bounds_and_differs_between_plants() {
    let a = plant().at;
    let b = FireSpot { x: 9.5, ..a };
    for t in [0.0, 700.0, 1500.0, 2900.0] {
        let level = breath(t, &a);
        assert!((1.0 - BREATH_DEPTH..=1.0).contains(&level));
    }
    assert_ne!(breath(0.0, &a), breath(0.0, &b));
}
