use super::*;
use crate::grid::WorldCoord;
use crate::terrain::TerrainMaterial;

#[test]
fn the_land_is_made_of_the_materials_of_the_game() {
    let land = terrain_generator(TerrainConfig::default()).expect("valid");
    let mut seen = Vec::new();
    for (x, y) in (-80..80).flat_map(|x| (-80..80).map(move |y| (x, y))) {
        let column = land.column_at(WorldCoord { x, y });
        assert_eq!(
            column.elevation < 0,
            column.surface == TerrainMaterial::Water
        );
        if !seen.contains(&column.surface) {
            seen.push(column.surface);
        }
    }
    assert_eq!(seen.len(), 4, "{seen:?}");
}
