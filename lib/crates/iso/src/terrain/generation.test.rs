use super::*;
use crate::grid::CHUNK_SIZE;

#[test]
fn generator_has_varied_heights_and_all_fundamental_materials() {
    let generator = TerrainGenerator::new(TerrainConfig::default()).unwrap();
    let mut elevations = std::collections::HashSet::new();
    let mut materials = std::collections::HashSet::new();
    for cx in -3..=3 {
        for cy in -3..=3 {
            for column in generator.generate_chunk(ChunkCoord { cx, cy }) {
                elevations.insert(column.elevation);
                materials.insert(column.surface);
                assert_eq!(column.walkable, column.surface != TerrainMaterial::Water);
                if column.elevation < 0 {
                    assert_eq!(column.surface, TerrainMaterial::Water);
                    assert_eq!(column.elevation, WATER_LEVEL);
                }
                assert_eq!(column.material_at(column.elevation), Some(column.surface));
                if column.surface == TerrainMaterial::Sand {
                    assert!((0..=1).contains(&column.elevation));
                }
            }
        }
    }
    assert!(elevations.len() >= 3, "heights must vary");
    for material in [
        TerrainMaterial::Sand,
        TerrainMaterial::Water,
        TerrainMaterial::Ground,
        TerrainMaterial::Grass,
    ] {
        assert!(materials.contains(&material), "missing {material:?}");
    }
}

#[test]
fn chunk_edges_use_absolute_coordinates_without_seams() {
    let generator = TerrainGenerator::new(TerrainConfig::default()).unwrap();
    for chunk in [
        ChunkCoord { cx: -2, cy: 0 },
        ChunkCoord { cx: -1, cy: -1 },
        ChunkCoord { cx: 0, cy: 0 },
        ChunkCoord { cx: 1, cy: -2 },
    ] {
        let columns = generator.generate_chunk(chunk);
        assert_eq!(columns.len(), (CHUNK_SIZE * CHUNK_SIZE) as usize);
        for column in columns {
            assert_eq!(column, generator.column_at(column.coord));
        }
        let east = generator.generate_chunk(ChunkCoord {
            cx: chunk.cx + 1,
            cy: chunk.cy,
        });
        for y in 0..CHUNK_SIZE {
            let left = generator.column_at(WorldCoord {
                x: (chunk.cx + 1) * CHUNK_SIZE - 1,
                y: chunk.cy * CHUNK_SIZE + y,
            });
            let right = east
                .iter()
                .find(|column| column.coord.x == left.coord.x + 1 && column.coord.y == left.coord.y)
                .unwrap();
            assert_eq!(*right, generator.column_at(right.coord));
            assert!(left.elevation.abs_diff(right.elevation) <= 1);
        }
    }
}

#[test]
fn config_rejects_invalid_height_and_noise_ranges() {
    let config = TerrainConfig::default();
    assert!(
        TerrainGenerator::new(TerrainConfig {
            min_elevation: 0,
            ..config
        })
        .is_err()
    );
    assert!(
        TerrainGenerator::new(TerrainConfig {
            max_elevation: 0,
            ..config
        })
        .is_err()
    );
    assert!(
        TerrainGenerator::new(TerrainConfig {
            height_scale: f64::NAN,
            ..config
        })
        .is_err()
    );
    assert!(
        TerrainGenerator::new(TerrainConfig {
            detail_scale: 0.01,
            ..config
        })
        .is_err()
    );
    assert!(
        TerrainGenerator::new(TerrainConfig {
            max_elevation: i32::MAX,
            ..config
        })
        .is_err()
    );
    assert!(
        TerrainGenerator::new(TerrainConfig {
            ground_threshold: 1.2,
            ..config
        })
        .is_err()
    );
}

/// The elevation of a column is its raw height: the beach is one block of sand everywhere, so no
/// two neighbours end up more than a block apart.
#[test]
fn columns_stand_on_the_raw_height_field() {
    let generator = TerrainGenerator::new(TerrainConfig::default()).unwrap();
    for cx in -2..=2 {
        for cy in -2..=2 {
            for column in generator.generate_chunk(ChunkCoord { cx, cy }) {
                assert_eq!(column.elevation, generator.height_at(column.coord));
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let neighbour = generator.column_at(WorldCoord {
                        x: column.coord.x + dx,
                        y: column.coord.y + dy,
                    });
                    assert!(
                        column.elevation.abs_diff(neighbour.elevation) <= 1,
                        "{column:?} next to {neighbour:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_flat_chunk_holds_one_column_per_cell_in_the_generator_order() {
    let chunk = ChunkCoord { cx: 1, cy: -2 };
    let flat = flat_chunk(chunk, 0, TerrainMaterial::Grass);
    let generated = TerrainGenerator::new(TerrainConfig::default())
        .expect("default config is valid")
        .generate_chunk(chunk);
    assert_eq!(flat.len(), generated.len());
    let coords: Vec<_> = flat.iter().map(|column| column.coord).collect();
    let expected: Vec<_> = generated.iter().map(|column| column.coord).collect();
    assert_eq!(coords, expected);
}

#[test]
fn a_flat_chunk_is_level_and_walkable_on_dry_land() {
    let flat = flat_chunk(ChunkCoord { cx: 0, cy: 0 }, 2, TerrainMaterial::Grass);
    assert!(flat.iter().all(|column| column.elevation == 2));
    assert!(
        flat.iter()
            .all(|column| column.surface == TerrainMaterial::Grass)
    );
    assert!(flat.iter().all(|column| column.walkable));
}

#[test]
fn a_flat_chunk_of_water_is_not_walkable() {
    let flat = flat_chunk(ChunkCoord { cx: 0, cy: 0 }, -1, TerrainMaterial::Water);
    assert!(flat.iter().all(|column| !column.walkable));
}

#[test]
fn all_the_sea_lies_at_one_level() {
    let generator = TerrainGenerator::new(TerrainConfig::default()).unwrap();
    let mut water = 0;
    for cx in -3..=3 {
        for cy in -3..=3 {
            for column in generator.generate_chunk(ChunkCoord { cx, cy }) {
                if column.elevation < 0 {
                    water += 1;
                    assert_eq!(column.surface, TerrainMaterial::Water);
                    assert_eq!(column.elevation, WATER_LEVEL);
                }
            }
        }
    }
    assert!(water > 0, "the sampled world has water");
}
