use super::*;
use crate::grid::WorldCoord;
use crate::terrain::{TerrainConfig, TerrainGenerator, TerrainMaterial, WATER_LEVEL};

fn generator() -> TerrainGenerator {
    TerrainGenerator::new(TerrainConfig::default()).unwrap()
}

fn at(x: i32, y: i32) -> WorldCoord {
    WorldCoord { x, y }
}

#[test]
fn bank_is_deterministic_and_changes_with_the_seed() {
    let a = RiverField::new(7, 7, 48.0);
    assert_eq!(a.bank(13.0, -40.0), a.bank(13.0, -40.0));
    let b = RiverField::new(8, 8, 48.0);
    assert_ne!(a.bank(13.0, -40.0), b.bank(13.0, -40.0));
}

#[test]
fn rivers_run_above_the_sea_at_the_level_of_the_land() {
    let generator = generator();
    let mut river_levels = std::collections::HashSet::new();
    for x in -120..120 {
        for y in -120..120 {
            let column = generator.column_at(at(x, y));
            if column.surface == TerrainMaterial::Water && column.elevation >= 0 {
                assert!(!column.walkable);
                river_levels.insert(column.elevation);
            }
        }
    }
    assert!(!river_levels.is_empty(), "the default world has rivers");
    assert!(river_levels.len() >= 2, "rivers step down with the land");
}

#[test]
fn a_river_is_never_a_cliff() {
    let generator = generator();
    for x in -120..120 {
        for y in -120..120 {
            let column = generator.column_at(at(x, y));
            for (dx, dy) in [(1, 0), (0, 1)] {
                let other = generator.column_at(at(x + dx, y + dy));
                assert!(
                    column.elevation.abs_diff(other.elevation) <= 1,
                    "step of more than a block at ({x}, {y})"
                );
                let river = |c: &crate::terrain::TerrainColumn| {
                    c.surface == TerrainMaterial::Water && c.elevation >= 0
                };
                if river(&column) != river(&other) {
                    let (water, land) = if river(&column) {
                        (column, other)
                    } else {
                        (other, column)
                    };
                    if land.surface != TerrainMaterial::Water {
                        assert!(land.elevation >= water.elevation, "bank under its water");
                    }
                }
            }
        }
    }
}

#[test]
fn the_sea_keeps_its_single_level() {
    let generator = generator();
    for x in -120..120 {
        for y in -120..120 {
            let column = generator.column_at(at(x, y));
            if column.elevation < 0 {
                assert_eq!(column.elevation, WATER_LEVEL);
            }
        }
    }
}
