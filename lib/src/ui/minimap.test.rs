//! Tests for painting the minimap's grid and for when the picture is redrawn.

use super::*;
use iso::grid::WorldCoord;
use iso::terrain::TerrainColumn;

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

fn grid_in(material: Option<TerrainMaterial>, elevation: i32, snowy: bool) -> MapGrid {
    MapGrid::sample(
        (0, 0),
        2,
        |x, y| {
            material.map(|surface| TerrainColumn {
                coord: WorldCoord { x, y },
                elevation,
                surface,
                walkable: true,
            })
        },
        |_, _| snowy,
    )
}

fn grid(material: Option<TerrainMaterial>, elevation: i32) -> MapGrid {
    grid_in(material, elevation, false)
}

fn pixel(bytes: &[u8], index: usize) -> [u8; 4] {
    bytes[index * 4..index * 4 + 4].try_into().unwrap()
}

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
        let bytes = paint(&grid(Some(material), 0), &COLOURS);
        assert_eq!(
            pixel(&bytes, 12),
            [expected[0], expected[1], expected[2], 255]
        );
    }
}

#[test]
fn the_corners_are_transparent_and_undiscovered_columns_take_the_unseen_colour() {
    let bytes = paint(&grid(None, 0), &COLOURS);
    assert_eq!(bytes.len(), 25 * 4);
    assert_eq!(pixel(&bytes, 0)[3], 0);
    assert_eq!(pixel(&bytes, 12), [1, 2, 3, 255]);
}

#[test]
fn higher_ground_paints_lighter_and_lower_ground_darker() {
    let mid = [100, 100, 100];
    assert_eq!(shade(mid, 0), mid);
    assert!(shade(mid, 4)[0] > 100);
    assert!(shade(mid, -4)[0] < 100);
}

#[test]
fn the_shade_is_limited_and_never_overflows() {
    assert_eq!(shade([200, 100, 0], 1000), [255, 130, 0]);
    assert_eq!(shade([100, 100, 100], -1000), [70, 70, 70]);
}

#[test]
fn the_picture_is_drawn_first_when_the_player_moves_and_now_and_then_when_still() {
    let mut refresh = Refresh::default();
    assert!(refresh.due((0, 0), 16.0));
    assert!(!refresh.due((0, 0), 16.0));
    assert!(refresh.due((1, 0), 16.0));
    assert!(!refresh.due((1, 0), 500.0));
    assert!(refresh.due((1, 0), 200.0));
    assert!(!refresh.due((1, 0), 16.0));
}

#[test]
fn grass_in_a_snowy_biome_is_snow_and_ice_stays_its_own_colour() {
    let snow = paint(&grid_in(Some(TerrainMaterial::Grass), 0, true), &COLOURS);
    assert_eq!(pixel(&snow, 12), [190, 200, 210, 255]);
    let ice = paint(&grid_in(Some(TerrainMaterial::Ice), 0, true), &COLOURS);
    assert_eq!(pixel(&ice, 12), [160, 170, 180, 255]);
    let sand = paint(&grid_in(Some(TerrainMaterial::Sand), 0, true), &COLOURS);
    assert_eq!(pixel(&sand, 12), [40, 50, 60, 255]);
}

#[test]
fn a_column_east_goes_up_and_right_and_one_north_goes_up_and_left() {
    let (x, y) = mark_offset(1, 0, 10.0);
    assert!(x > 0.0 && y < 0.0 && (x + y).abs() < 1e-4);
    let (x, y) = mark_offset(0, 1, 10.0);
    assert!(x < 0.0 && y < 0.0 && (x - y).abs() < 1e-4);
    assert_eq!(mark_offset(0, 0, 10.0), (0.0, 0.0));
}
