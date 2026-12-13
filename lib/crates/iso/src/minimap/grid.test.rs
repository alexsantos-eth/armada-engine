//! Tests for sampling the terrain around a column into the minimap's grid.

use super::*;
use crate::grid::WorldCoord;

fn column(x: i32, y: i32, material: TerrainMaterial, elevation: i32) -> TerrainColumn {
    TerrainColumn {
        coord: WorldCoord { x, y },
        elevation,
        surface: material,
        walkable: true,
    }
}

#[test]
fn the_grid_is_a_square_of_twice_the_radius_plus_one() {
    let grid = MapGrid::sample((0, 0), 4, |_, _| None);
    assert_eq!(grid.side(), 9);
    assert_eq!(grid.cells().len(), 81);
    assert_eq!(grid.radius(), 4);
}

#[test]
fn the_corners_are_outside_and_undiscovered_columns_unseen() {
    let grid = MapGrid::sample((0, 0), 4, |_, _| None);
    assert_eq!(grid.cells()[0], MapCell::Outside);
    assert_eq!(grid.cells()[80], MapCell::Outside);
    assert_eq!(grid.cells()[40], MapCell::Unseen);
}

#[test]
fn the_middle_cell_is_the_centre_column() {
    let grid = MapGrid::sample((7, -3), 3, |x, y| {
        Some(column(x, y, TerrainMaterial::Grass, x + y))
    });
    assert_eq!(
        grid.cells()[24],
        MapCell::Land {
            material: TerrainMaterial::Grass,
            elevation: 4
        }
    );
}

#[test]
fn screen_right_is_world_x_and_screen_down_is_world_minus_y() {
    let grid = MapGrid::sample((0, 0), 3, |x, y| {
        Some(column(x, y, TerrainMaterial::Sand, 10 * x + y))
    });
    let at = |u: usize, v: usize| match grid.cells()[v * 7 + u] {
        MapCell::Land { elevation, .. } => elevation,
        other => panic!("{other:?}"),
    };
    assert_eq!(at(4, 3), 10);
    assert_eq!(at(3, 4), -1);
    assert_eq!(at(3, 2), 1);
}

#[test]
fn a_radius_below_one_is_raised_to_one() {
    assert_eq!(MapGrid::sample((0, 0), 0, |_, _| None).side(), 3);
}
