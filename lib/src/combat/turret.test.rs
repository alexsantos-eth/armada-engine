//! Tests for the machine of a tower: where it looks, how it turns and what it is drawn with.

use super::*;
use crate::combat::catalog_of_the_game;

fn tower(kind: StructureKind, aim: GridPoint) -> Structure {
    let mut one = Structure::built(&catalog_of_the_game(), kind, WorldCoord { x: 3, y: 4 }, 0);
    one.aim = aim;
    one
}

fn way(x: f64, y: f64) -> GridPoint {
    GridPoint { x, y }
}

#[test]
fn each_direction_of_the_ground_has_its_drawing() {
    for (aim, turn) in [
        (way(0.0, -1.0), 0),
        (way(-1.0, 0.0), 4),
        (way(0.0, 1.0), 8),
        (way(1.0, 0.0), 12),
    ] {
        assert_eq!(turn_of(angle_of(aim)), turn);
    }
}

#[test]
fn a_machine_turns_the_short_way_and_stops_on_its_raider() {
    let mut turrets = Turrets::default();
    let kind = StructureKind::DartTower;
    turrets.advance(&[tower(kind, way(0.0, -1.0))], 16.0);
    let cell = WorldCoord { x: 3, y: 4 };
    let start = turrets.angles[&cell];
    let after = [tower(kind, way(1.0, 0.0))];
    turrets.advance(&after, 50.0);
    let step = way_round(start, turrets.angles[&cell]);
    assert!(step < 0.0 && step > -0.5, "{step}");
    for _ in 0..20 {
        turrets.advance(&after, 50.0);
    }
    assert!(way_round(turrets.angles[&cell], angle_of(way(1.0, 0.0))).abs() < 1e-9);
    turrets.advance(&[], 16.0);
    assert!(turrets.angles.is_empty());
}

#[test]
fn a_tower_that_just_shot_is_drawn_loosed_and_a_totem_has_no_machine() {
    let catalog = catalog_of_the_game();
    let turrets = Turrets::default();
    let mut one = tower(StructureKind::BoulderTower, way(-1.0, 0.0));
    let art = turrets.art_of(&one, &catalog).unwrap();
    assert_eq!(art.body, "/assets/turret/boulder_tower_1_body.png");
    assert_eq!(art.machine, "/assets/turret/boulder_tower_1_loaded_04.png");
    one.cooldown = one.stats(&catalog).cooldown;
    let shot = turrets.art_of(&one, &catalog).unwrap();
    assert_eq!(shot.machine, "/assets/turret/boulder_tower_1_loosed_04.png");
    let totem = tower(StructureKind::ResinTotem, way(1.0, 0.0));
    assert_eq!(turrets.art_of(&totem, &catalog), None);
}

#[test]
fn every_drawing_of_every_tower_is_in_the_atlas() {
    let manifest = include_str!("../../content/json/assets.manifest.json");
    let catalog = catalog_of_the_game();
    for kind in iso::combat::STRUCTURE_KINDS {
        for level in 1..=catalog.structure(kind).levels.len() as u8 {
            for turn in 0..TURNS {
                let angle = turn as f64 * std::f64::consts::TAU / TURNS as f64;
                let mut one = tower(kind, way(-angle.sin(), -angle.cos()));
                one.level = level;
                for cooldown in [0, one.stats(&catalog).cooldown] {
                    one.cooldown = cooldown;
                    if let Some(art) = Turrets::default().art_of(&one, &catalog) {
                        for sprite in [art.body, art.machine] {
                            assert!(manifest.contains(&sprite), "{sprite}");
                        }
                    }
                }
            }
        }
    }
}
