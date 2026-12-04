use super::{Corner, cut_corners, fill_corners};
use crate::grid::WorldCoord;
use crate::terrain::TerrainMaterial;

fn at(x: i32, y: i32) -> WorldCoord {
    WorldCoord { x, y }
}

/// A beach whose shore runs along a grid diagonal: sand where `x - y < 2`, water from there on.
fn diagonal(point: WorldCoord) -> Option<TerrainMaterial> {
    Some(if point.x - point.y >= 2 {
        TerrainMaterial::Water
    } else {
        TerrainMaterial::Sand
    })
}

#[test]
fn the_last_sand_of_a_diagonal_shore_loses_its_corner_towards_the_water() {
    assert_eq!(cut_corners(at(5, 4), diagonal), vec![Corner::Right]);
}

#[test]
fn sand_inland_keeps_its_corners() {
    assert_eq!(cut_corners(at(4, 4), diagonal), Vec::new());
}

#[test]
fn water_is_never_cut() {
    assert_eq!(cut_corners(at(6, 4), diagonal), Vec::new());
}

#[test]
fn a_cell_with_water_on_one_side_only_keeps_its_corners() {
    let shore = |point: WorldCoord| {
        Some(if point.x >= 3 {
            TerrainMaterial::Water
        } else {
            TerrainMaterial::Sand
        })
    };
    assert_eq!(cut_corners(at(2, 4), shore), Vec::new());
}

#[test]
fn a_cell_out_of_the_loaded_world_cuts_nothing() {
    let none = |_: WorldCoord| None;
    assert_eq!(cut_corners(at(0, 0), none), Vec::new());
}

#[test]
fn the_water_notch_between_two_teeth_is_filled_at_its_left_corner() {
    let level = |_: WorldCoord| Some(0);
    assert_eq!(
        fill_corners(at(6, 4), diagonal, level),
        vec![(Corner::Left, 0)]
    );
}

#[test]
fn open_water_has_nothing_to_fill() {
    let level = |_: WorldCoord| Some(0);
    assert_eq!(fill_corners(at(9, 4), diagonal, level), Vec::new());
}

#[test]
fn sand_is_never_filled() {
    let level = |_: WorldCoord| Some(0);
    assert_eq!(fill_corners(at(4, 4), diagonal, level), Vec::new());
}

#[test]
fn sand_at_different_levels_is_not_filled() {
    let level = |point: WorldCoord| Some(point.y);
    assert_eq!(fill_corners(at(6, 4), diagonal, level), Vec::new());
}
