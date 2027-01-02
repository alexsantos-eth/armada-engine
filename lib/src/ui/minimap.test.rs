//! Tests for the minimap's colours and for how far it shows.

use super::*;

const COLOURS: MapColors = MapColors {
    water: [10, 20, 30],
    sand: [40, 50, 60],
    ground: [70, 80, 90],
    grass: [100, 110, 120],
    path: [130, 140, 150],
    ice: [160, 170, 180],
    snow: [190, 200, 210],
    unseen: [1, 2, 3],
};

#[test]
fn every_surface_takes_its_kit_colour() {
    for (material, expected) in [
        (TerrainMaterial::Water, COLOURS.water),
        (TerrainMaterial::Sand, COLOURS.sand),
        (TerrainMaterial::Ground, COLOURS.ground),
        (TerrainMaterial::Grass, COLOURS.grass),
        (TerrainMaterial::Path, COLOURS.path),
        (TerrainMaterial::Stairs, COLOURS.path),
        (TerrainMaterial::Ice, COLOURS.ice),
    ] {
        assert_eq!(colour_of(material, false, &COLOURS), expected);
    }
}

#[test]
fn only_grass_turns_to_snow_in_a_snowy_biome() {
    assert_eq!(
        colour_of(TerrainMaterial::Grass, true, &COLOURS),
        COLOURS.snow
    );
    assert_eq!(colour_of(TerrainMaterial::Ice, true, &COLOURS), COLOURS.ice);
    assert_eq!(
        colour_of(TerrainMaterial::Sand, true, &COLOURS),
        COLOURS.sand
    );
}

#[test]
fn the_undiscovered_takes_the_kits_colour_and_the_map_shows_twenty_columns() {
    let config = config(&COLOURS);
    assert_eq!(config.unseen, COLOURS.unseen);
    assert_eq!((config.radius, config.refresh_ms), (20, 600.0));
}

#[test]
fn there_is_no_map_until_it_is_shown() {
    assert!(MinimapView::default().map().is_none());
}
