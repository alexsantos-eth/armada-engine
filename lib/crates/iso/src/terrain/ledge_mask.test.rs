use super::*;

fn world(
    cells: &[((i32, i32), TerrainMaterial, i32)],
) -> impl Fn(WorldCoord) -> Option<(TerrainMaterial, i32)> + '_ {
    move |at| {
        cells
            .iter()
            .find(|((x, y), _, _)| *x == at.x && *y == at.y)
            .map(|(_, material, height)| (*material, *height))
    }
}

const HERE: WorldCoord = WorldCoord { x: 0, y: 0 };

#[test]
fn a_drop_behind_sets_the_bit_of_that_side() {
    let cells = [
        ((1, 0), TerrainMaterial::Grass, 0),
        ((0, 1), TerrainMaterial::Grass, 1),
    ];
    assert_eq!(ledge_mask(HERE, 1, world(&cells)), 1);
    let cells = [
        ((1, 0), TerrainMaterial::Grass, 0),
        ((0, 1), TerrainMaterial::Sand, 0),
    ];
    assert_eq!(ledge_mask(HERE, 1, world(&cells)), 3);
}

#[test]
fn level_or_higher_ground_is_not_a_drop() {
    let cells = [
        ((1, 0), TerrainMaterial::Grass, 1),
        ((0, 1), TerrainMaterial::Grass, 2),
    ];
    assert_eq!(ledge_mask(HERE, 1, world(&cells)), 0);
}

#[test]
fn the_front_sides_never_count() {
    let cells = [
        ((-1, 0), TerrainMaterial::Grass, 0),
        ((0, -1), TerrainMaterial::Grass, 0),
    ];
    assert_eq!(ledge_mask(HERE, 1, world(&cells)), 0);
}

#[test]
fn water_stairs_and_missing_neighbours_are_not_drops() {
    let cells = [
        ((1, 0), TerrainMaterial::Water, 0),
        ((0, 1), TerrainMaterial::Stairs, 0),
    ];
    assert_eq!(ledge_mask(HERE, 1, world(&cells)), 0);
    assert_eq!(ledge_mask(HERE, 1, world(&[])), 0);
}
