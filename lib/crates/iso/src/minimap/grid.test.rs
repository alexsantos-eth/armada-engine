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
    let grid = MapGrid::sample((0, 0), 4, |_, _| None, |_, _| false);
    assert_eq!(grid.side(), 9);
    assert_eq!(grid.cells().len(), 81);
    assert_eq!(grid.radius(), 4);
}

#[test]
fn the_corners_are_outside_and_undiscovered_columns_unseen() {
    let grid = MapGrid::sample((0, 0), 4, |_, _| None, |_, _| false);
    assert_eq!(grid.cells()[0], MapCell::Outside);
    assert_eq!(grid.cells()[80], MapCell::Outside);
    assert_eq!(grid.cells()[40], MapCell::Unseen);
}

#[test]
fn the_middle_cell_is_the_centre_column() {
    let grid = MapGrid::sample(
        (7, -3),
        3,
        |x, y| Some(column(x, y, TerrainMaterial::Grass, x + y)),
        |_, _| false,
    );
    assert_eq!(
        grid.cells()[24],
        MapCell::Land {
            material: TerrainMaterial::Grass,
            elevation: 4,
            snowy: false
        }
    );
}

#[test]
fn screen_right_is_world_x_and_screen_down_is_world_minus_y() {
    let grid = MapGrid::sample(
        (0, 0),
        3,
        |x, y| Some(column(x, y, TerrainMaterial::Sand, 10 * x + y)),
        |_, _| false,
    );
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
    assert_eq!(
        MapGrid::sample((0, 0), 0, |_, _| None, |_, _| false).side(),
        3
    );
}

#[test]
fn a_column_knows_whether_its_biome_is_snowy() {
    let grid = MapGrid::sample(
        (0, 0),
        1,
        |x, y| Some(column(x, y, TerrainMaterial::Grass, 0)),
        |x, _| x > 0,
    );
    let snowy = |index: usize| matches!(grid.cells()[index], MapCell::Land { snowy: true, .. });
    assert!(snowy(5) && !snowy(4));
}
