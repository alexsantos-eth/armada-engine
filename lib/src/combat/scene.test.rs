//! Tests for the pieces of the world the fight throws.

use super::*;

#[test]
fn the_coconuts_and_the_boulder_are_pieces_the_world_has() {
    let parts =
        iso::debris::parse_parts(include_str!("../../content/json/entity-parts.json")).unwrap();
    for (source, piece) in [COCONUT, BOULDER] {
        let entity = parts.of_sprite(source).expect(source);
        assert!(entity.parts.iter().any(|part| part.piece == piece));
    }
}

#[test]
fn every_raider_has_its_own_sheets() {
    let mut seen = Vec::new();
    for kind in iso::combat::RAIDER_KINDS {
        let art = raider_art(kind);
        assert!(art.walk.ends_with("walk.png") && art.strike.ends_with("strike.png"));
        assert!(art.fall.ends_with("fall.png"));
        assert!(!seen.contains(&art.walk));
        seen.push(art.walk);
    }
}

#[test]
fn every_helper_has_its_own_sheets_in_the_atlas() {
    let manifest = include_str!("../../content/json/assets.manifest.json");
    for kind in iso::combat::HELPER_KINDS {
        let art = helper_art(kind);
        assert_ne!(art.walk, art.work);
        for sheet in [art.walk, art.work] {
            let grid = sheet.replace(".png", ".json");
            assert!(manifest.contains(&grid), "{sheet} is not packed");
        }
    }
}
