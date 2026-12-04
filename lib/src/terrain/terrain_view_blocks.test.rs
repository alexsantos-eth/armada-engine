use std::collections::HashMap;

use super::{
    MAX_EXPOSED_BLOCKS, Surroundings, TerrainFrames, collect_terrain_sprites, exposed_floor,
};
use iso::assets::{InkBox, SpriteFrame};
use iso::grid::WorldCoord;
use iso::terrain::{TerrainColumn, TerrainMaterial};

use crate::assets::sprites::{DrawKind, SpriteDraw};
use crate::terrain::terrain_view::MATERIAL_SLOTS;
use crate::terrain::terrain_view_appearance::TerrainLook;
use crate::water::reflection_view::WaterCell;

/// Frames for every material, one plain block each: the fixture the tests draw with.
fn test_frames() -> TerrainFrames {
    let frame = SpriteFrame {
        x: 0,
        y: 0,
        width: 32,
        height: 32,
    };
    let path_fallback = SpriteFrame { x: 10, ..frame };
    let block = InkBox {
        x: -0.5,
        y: -1.0,
        width: 1.0,
        height: 1.0,
    };
    let mut frames = [Some((frame, block)); MATERIAL_SLOTS];
    frames[crate::terrain::terrain_view::slot(TerrainMaterial::Path)] =
        Some((path_fallback, block));
    TerrainFrames {
        frames,
        path_frames: std::array::from_fn(|mask| {
            Some((
                SpriteFrame {
                    x: 1000 + mask as u32,
                    y: 0,
                    width: 32,
                    height: 32,
                },
                block,
            ))
        }),
        stairs_frames: std::array::from_fn(|side| {
            Some((
                SpriteFrame {
                    x: 2000 + side as u32,
                    y: 0,
                    width: 32,
                    height: 32,
                },
                block,
            ))
        }),
    }
}

#[test]
fn level_ground_draws_only_its_surface() {
    assert_eq!(exposed_floor(3, [Some(3), Some(3), Some(3)]), 3);
    assert_eq!(exposed_floor(3, [None, None, None]), 3);
}

/// The corner case: both columns in front are level, and only the one across the corner is lower,
/// so the diagonal has to count towards the exposed floor as well.
#[test]
fn a_lower_column_across_the_corner_opens_the_stack() {
    assert_eq!(exposed_floor(3, [Some(3), Some(3), Some(1)]), 1);
}

#[test]
fn a_drop_is_only_ever_followed_down_so_far() {
    assert_eq!(
        exposed_floor(3, [Some(-40), Some(3), Some(3)]),
        3 - MAX_EXPOSED_BLOCKS
    );
}

const TILE_WIDTH: f64 = 280.0;
const BOX_HEIGHT: f64 = 95.5;

fn projection() -> iso::projection::ProjectionConfig {
    iso::projection::ProjectionConfig {
        tile_width: TILE_WIDTH,
        tile_height: TILE_WIDTH / 2.0,
        elevation_step: Some(BOX_HEIGHT),
        origin_x: 600.0,
        origin_y: 400.0,
    }
}

fn grass_column(elevation: i32) -> TerrainColumn {
    TerrainColumn {
        coord: WorldCoord { x: 0, y: 0 },
        elevation,
        surface: TerrainMaterial::Grass,
        walkable: true,
    }
}

fn column(x: i32, y: i32, elevation: i32) -> TerrainColumn {
    TerrainColumn {
        coord: WorldCoord { x, y },
        elevation,
        surface: TerrainMaterial::Grass,
        walkable: true,
    }
}

/// The draws of `columns` over `water_at`, with `height_at` answering the streaming height query.
fn collected(
    columns: &[TerrainColumn],
    height_at: impl Fn(WorldCoord) -> Option<i32>,
    water_at: impl Fn(i32, i32) -> Option<WaterCell>,
) -> Vec<SpriteDraw> {
    collected_with(columns, height_at, water_at, |at| {
        columns
            .iter()
            .find(|column| column.coord == at)
            .map(|column| column.surface)
    })
}

/// The draws of `columns`, with the caller naming what `surface_at` answers beyond the slice.
fn collected_with(
    columns: &[TerrainColumn],
    height_at: impl Fn(WorldCoord) -> Option<i32>,
    water_at: impl Fn(i32, i32) -> Option<WaterCell>,
    surface_at: impl Fn(WorldCoord) -> Option<TerrainMaterial>,
) -> Vec<SpriteDraw> {
    let frames = test_frames();
    let (look, _) = TerrainLook::new(7, |_| None, None);
    let mut out = Vec::new();
    collect_terrain_sprites(
        columns,
        projection(),
        &frames,
        &look,
        Surroundings {
            height_at,
            water_at,
            surface_at,
        },
        (4000.0, 4000.0),
        &mut out,
    );
    out
}

/// The draws of `columns` over a sea at `level`.
fn collected_over_a_flat_sea(
    columns: &[TerrainColumn],
    water_at: impl Fn(i32, i32) -> Option<WaterCell>,
) -> Vec<SpriteDraw> {
    collected(columns, |_| Some(0), water_at)
}

/// A shore: `columns` rise above a sea at level `0.0`; every other cell is water, one block under
/// the shore, as the world generates it.
fn shore(columns: &[TerrainColumn]) -> Vec<SpriteDraw> {
    let elevations: HashMap<(i32, i32), i32> = columns
        .iter()
        .map(|column| ((column.coord.x, column.coord.y), column.elevation))
        .collect();
    let height_at =
        |coord: WorldCoord| Some(elevations.get(&(coord.x, coord.y)).copied().unwrap_or(-1));
    let water_at = |x, y| {
        (!elevations.contains_key(&(x, y))).then_some(WaterCell {
            level: 0.0,
            elevation: 0.0,
            shore: [0.0; 4],
        })
    };
    collected(columns, height_at, water_at)
}

/// The draws of one kind, counted.
fn drawn(draws: &[SpriteDraw], kind: fn(&DrawKind) -> bool) -> usize {
    draws.iter().filter(|draw| kind(&draw.kind)).count()
}

/// A water column at `(x, y)` beside which `bank` rises, drawn over a sea at level `0.0`.
fn bank_beside_water(bank: TerrainColumn, water: (i32, i32)) -> Vec<SpriteDraw> {
    let columns = [
        bank,
        TerrainColumn {
            coord: WorldCoord {
                x: water.0,
                y: water.1,
            },
            elevation: 0,
            surface: TerrainMaterial::Water,
            walkable: false,
        },
    ];
    let height_at = |coord: WorldCoord| {
        columns
            .iter()
            .find(|column| column.coord == coord)
            .map(|column| column.elevation)
            .or(Some(-1))
    };
    let water_at = |x, y| {
        ((x, y) == water).then_some(WaterCell {
            level: 0.0,
            elevation: 0.0,
            shore: [0.0; 4],
        })
    };
    collected(&columns, height_at, water_at)
}

/// A bank rising from the water carries the lap of the waves on its face, and the shore's foam
/// over the water beside it.
#[test]
fn a_bank_over_the_water_carries_foam_on_its_face() {
    let draws = bank_beside_water(column(1, 1, 1), (1, 0));
    assert!(drawn(&draws, |kind| matches!(kind, DrawKind::WallFoam { .. })) > 0);
    assert!(drawn(&draws, |kind| matches!(kind, DrawKind::Foam { .. })) > 0);
}

/// Where no bank rises from the water there is no wall to lap, and dry land has no foam at all.
#[test]
fn no_wall_foam_without_a_bank_or_without_water() {
    let level = bank_beside_water(column(1, 1, 0), (1, 0));
    assert_eq!(
        drawn(&level, |kind| matches!(kind, DrawKind::WallFoam { .. })),
        0
    );
    let dry = collected_over_a_flat_sea(&[grass_column(2)], |_, _| None);
    assert_eq!(
        drawn(&dry, |kind| matches!(
            kind,
            DrawKind::WallFoam { .. } | DrawKind::Foam { .. }
        )),
        0
    );
}

/// The blocks of a bank that the water in front covers are not drawn over it.
#[test]
fn the_blocks_the_water_covers_are_not_drawn() {
    let covered = shore(&[column(1, 1, 3)]).len();
    let high = shore(&[column(1, 1, 1)]).len();
    assert!(covered > high, "a taller bank draws more of itself");
    let blocks = |elevation| {
        drawn(&shore(&[column(1, 1, elevation)]), |kind| {
            matches!(kind, DrawKind::Sprite { .. })
        })
    };
    assert!(
        blocks(3) <= blocks(1) + 2,
        "the blocks under the water add nothing"
    );
}

fn path_column(x: i32, y: i32) -> TerrainColumn {
    TerrainColumn {
        coord: WorldCoord { x, y },
        elevation: 2,
        surface: TerrainMaterial::Path,
        walkable: true,
    }
}

/// The path frames drawn, counted per connection mask (`x = 1000 + mask`), ignoring everything else
/// the pass draws.
fn path_variant_counts(draws: &[SpriteDraw]) -> [usize; 16] {
    let mut counts = [0; 16];
    for draw in draws {
        if let DrawKind::Sprite { frame, .. } = &draw.kind
            && (1000..1016).contains(&frame.x)
        {
            counts[(frame.x - 1000) as usize] += 1;
        }
    }
    counts
}

#[test]
fn a_path_block_draws_the_variant_of_its_connections() {
    let columns = [path_column(-1, 0), path_column(0, 0), path_column(1, 0)];
    let draws = collected(&columns, |_| Some(2), |_, _| None);
    let counts = path_variant_counts(&draws);
    assert_eq!(counts[1], 1, "the -x end joins only +x");
    assert_eq!(counts[4], 1, "the +x end joins only -x");
    assert_eq!(counts[5], 1, "the middle joins both sides");
    assert_eq!(counts.iter().sum::<usize>(), 3);
}

#[test]
fn diagonal_neighbours_do_not_join() {
    let centre = path_column(0, 0);
    let diagonals = [
        path_column(1, 1),
        path_column(1, -1),
        path_column(-1, 1),
        path_column(-1, -1),
    ];
    let mut columns = vec![centre];
    columns.extend(diagonals);
    let draws = collected(&columns, |_| Some(2), |_, _| None);
    let counts = path_variant_counts(&draws);
    assert_eq!(
        counts[0], 5,
        "diagonal neighbours do not join any of the five"
    );
    assert_eq!(counts.iter().sum::<usize>(), 5);
}

/// A path neighbour that exists outside the drawn slice (a loaded cell of another chunk) still
/// counts as a connection.
#[test]
fn a_path_neighbour_outside_the_slice_joins() {
    let centre = path_column(0, 0);
    let draws = collected_with(
        &[centre],
        |_| Some(2),
        |_, _| None,
        |at| (at == (WorldCoord { x: 1, y: 0 })).then_some(TerrainMaterial::Path),
    );
    let counts = path_variant_counts(&draws);
    assert_eq!(
        counts[1], 1,
        "the +x neighbour of the centre column is a path"
    );
}

/// A missing variant falls back to the plain path block instead of vanishing.
#[test]
fn a_missing_path_variant_falls_back_to_the_plain_block() {
    let mut frames = test_frames();
    frames.path_frames[1] = None;
    let columns = [path_column(-1, 0), path_column(0, 0), path_column(1, 0)];
    let (look, _) = TerrainLook::new(7, |_| None, None);
    let mut out = Vec::new();
    let surface_at = |at: WorldCoord| {
        columns
            .iter()
            .find(|column| column.coord == at)
            .map(|column| column.surface)
    };
    collect_terrain_sprites(
        &columns,
        projection(),
        &frames,
        &look,
        Surroundings {
            height_at: |_| Some(2),
            water_at: |_, _| None,
            surface_at,
        },
        (4000.0, 4000.0),
        &mut out,
    );
    let fallback = out
        .iter()
        .filter(|draw| matches!(&draw.kind, DrawKind::Sprite { frame, .. } if frame.x == 10))
        .count();
    assert_eq!(
        fallback, 1,
        "the column needing mask 1 drew the plain path block"
    );
}

/// The stairs frames drawn, counted per side a flight climbs toward (`x = 2000 + side`).
fn stairs_side_counts(draws: &[SpriteDraw]) -> [usize; 4] {
    let mut counts = [0; 4];
    for draw in draws {
        if let DrawKind::Sprite { frame, .. } = &draw.kind
            && (2000..2004).contains(&frame.x)
        {
            counts[(frame.x - 2000) as usize] += 1;
        }
    }
    counts
}

/// A flight is drawn with the artwork that climbs away from the road one level below it, so the
/// steps always face down the slope.
#[test]
fn a_stairs_block_draws_the_side_its_flight_climbs_toward() {
    for (side, step) in [
        (0, WorldCoord { x: 1, y: 0 }),
        (1, WorldCoord { x: 0, y: 1 }),
        (2, WorldCoord { x: -1, y: 0 }),
        (3, WorldCoord { x: 0, y: -1 }),
    ] {
        let flight = TerrainColumn {
            coord: WorldCoord { x: 0, y: 0 },
            elevation: 2,
            surface: TerrainMaterial::Stairs,
            walkable: true,
        };
        let below = TerrainColumn {
            coord: WorldCoord {
                x: -step.x,
                y: -step.y,
            },
            elevation: 1,
            surface: TerrainMaterial::Path,
            walkable: true,
        };
        let columns = [flight, below];
        let draws = collected(
            &columns,
            |at| {
                columns
                    .iter()
                    .find(|column| column.coord == at)
                    .map(|column| column.elevation)
            },
            |_, _| None,
        );
        let counts = stairs_side_counts(&draws);
        assert_eq!(counts[side], 1, "a flight climbing toward {step:?}");
        assert_eq!(counts.iter().sum::<usize>(), 1);
    }
}

/// With no road one level below it, a flight has no side to face and falls back to its plain block
/// instead of vanishing.
#[test]
fn a_flight_with_nothing_below_it_falls_back_to_the_plain_block() {
    let flight = TerrainColumn {
        coord: WorldCoord { x: 0, y: 0 },
        elevation: 2,
        surface: TerrainMaterial::Stairs,
        walkable: true,
    };
    let draws = collected(&[flight], |_| Some(2), |_, _| None);
    assert_eq!(stairs_side_counts(&draws).iter().sum::<usize>(), 0);
}

#[test]
fn a_cell_of_water_gets_its_top_painted_with_the_shore_of_its_corners() {
    let columns = [TerrainColumn {
        coord: WorldCoord { x: 3, y: 4 },
        elevation: -1,
        surface: TerrainMaterial::Water,
        walkable: false,
    }];
    let shore = [0.0, 1.0, 2.0, 3.0];
    let draws = collected(
        &columns,
        |_| Some(-1),
        |_, _| {
            Some(WaterCell {
                level: -1.0,
                elevation: -1.0,
                shore,
            })
        },
    );

    let tops: Vec<_> = draws
        .iter()
        .filter_map(|draw| match &draw.kind {
            DrawKind::Water { world, shore, .. } => Some((*world, *shore)),
            _ => None,
        })
        .collect();

    assert_eq!(tops.len(), 1, "one top per cell of water");
    assert_eq!(tops[0].1, shore);
    assert_eq!(tops[0].0[0], (3.0, 4.0), "the corner towards the camera");
    assert_eq!(tops[0].0[2], (4.0, 5.0));
}

#[test]
fn dry_ground_gets_no_water_top() {
    let columns = [TerrainColumn {
        coord: WorldCoord { x: 3, y: 4 },
        elevation: 0,
        surface: TerrainMaterial::Sand,
        walkable: true,
    }];
    let draws = collected(&columns, |_| Some(0), |_, _| None);

    assert!(
        !draws
            .iter()
            .any(|draw| matches!(draw.kind, DrawKind::Water { .. }))
    );
}

#[test]
fn a_water_top_hides_the_blocks_own_sprite_unless_its_sides_show() {
    let columns = [TerrainColumn {
        coord: WorldCoord { x: 3, y: 4 },
        elevation: -1,
        surface: TerrainMaterial::Water,
        walkable: false,
    }];
    let water = |_, _| {
        Some(WaterCell {
            level: -1.0,
            elevation: -1.0,
            shore: [1.0; 4],
        })
    };
    let sprites = |height: i32| {
        collected(&columns, move |_| Some(height), water)
            .iter()
            .filter(|draw| matches!(draw.kind, DrawKind::Sprite { .. }))
            .count()
    };

    assert_eq!(sprites(-1), 0, "level neighbours cover its sides");
    assert!(sprites(-3) > 0, "a lower neighbour shows them");
}

/// A beach whose shore runs along a grid diagonal over a 6 by 6 patch: sand where `x - y < 2`, water
/// from there on, one block lower.
fn diagonal_beach() -> Vec<SpriteDraw> {
    let sand = |x: i32, y: i32| x - y < 2;
    let columns: Vec<TerrainColumn> = (0..6)
        .flat_map(|x| (0..6).map(move |y| (x, y)))
        .map(|(x, y)| TerrainColumn {
            coord: WorldCoord { x, y },
            elevation: if sand(x, y) { 0 } else { -1 },
            surface: if sand(x, y) {
                TerrainMaterial::Sand
            } else {
                TerrainMaterial::Water
            },
            walkable: sand(x, y),
        })
        .collect();
    let height_at = |at: WorldCoord| {
        columns
            .iter()
            .find(|column| column.coord == at)
            .map(|column| column.elevation)
    };
    let water_at = |x, y| {
        columns
            .iter()
            .find(|column| column.coord == WorldCoord { x, y })
            .filter(|column| column.surface == TerrainMaterial::Water)
            .map(|_| WaterCell {
                level: -1.0,
                elevation: -1.0,
                shore: [0.5; 4],
            })
    };
    collected(&columns, height_at, water_at)
}

fn banded(draws: &[SpriteDraw]) -> usize {
    drawn(draws, |kind| {
        matches!(kind, DrawKind::Sprite { band: Some(_), .. })
    })
}

/// The teeth of a diagonal shore are cut off the last row of sand and filled into the water beside
/// it: both leave a sprite that is only part of a block.
#[test]
fn a_diagonal_shore_cuts_its_sand_and_fills_its_water() {
    let draws = diagonal_beach();
    assert!(banded(&draws) > 0, "no sprite was cut");
}

/// Away from the shore every block is drawn whole.
#[test]
fn sand_far_from_the_water_is_drawn_whole() {
    let columns: Vec<TerrainColumn> = (0..4)
        .flat_map(|x| (0..4).map(move |y| (x, y)))
        .map(|(x, y)| TerrainColumn {
            coord: WorldCoord { x, y },
            elevation: 0,
            surface: TerrainMaterial::Sand,
            walkable: true,
        })
        .collect();
    let draws = collected(&columns, |_| Some(0), |_, _| None);
    assert_eq!(banded(&draws), 0);
}

/// A cut leaves a hole at the water's level, which the water fills, so each cut tip adds a painted
/// triangle on top of the cells of water the world already has.
#[test]
fn the_tip_the_shore_takes_off_shows_water() {
    let with_cut = drawn(&diagonal_beach(), |kind| {
        matches!(kind, DrawKind::Water { .. })
    });
    let cells_of_water = (0..6)
        .flat_map(|x| (0..6).map(move |y| (x, y)))
        .filter(|(x, y)| x - y >= 2)
        .count();
    assert!(
        with_cut > cells_of_water,
        "{with_cut} water draws for {cells_of_water} cells"
    );
}

#[test]
fn a_cut_block_keeps_the_part_beside_the_shore() {
    use super::cut_block;
    use iso::assets::SpriteLayout;
    use iso::terrain::Corner;
    let layout = SpriteLayout {
        x: 0.0,
        y: 0.0,
        width: 100.0,
        height: 60.0,
    };
    let right = cut_block(layout, 50.0, 100.0, &[Corner::Right]).expect("a band");
    assert!(
        right.corners().iter().all(|corner| corner.0 <= 75.0),
        "nothing beyond a quarter tile past the middle: {:?}",
        right.corners()
    );
    let left = cut_block(layout, 50.0, 100.0, &[Corner::Left]).expect("a band");
    assert!(left.corners().iter().all(|corner| corner.0 >= 25.0));
    assert!(cut_block(layout, 50.0, 100.0, &[]).is_none());
    assert!(cut_block(layout, 50.0, 100.0, &[Corner::Top]).is_none());
}

#[test]
fn a_filled_tip_is_the_part_beyond_the_cut() {
    use super::fill_block;
    use iso::assets::SpriteLayout;
    use iso::terrain::Corner;
    let layout = SpriteLayout {
        x: 0.0,
        y: 0.0,
        width: 100.0,
        height: 60.0,
    };
    let left = fill_block(layout, 50.0, 100.0, Corner::Left).expect("a band");
    assert!(left.corners().iter().all(|corner| corner.0 <= 25.0));
    let right = fill_block(layout, 50.0, 100.0, Corner::Right).expect("a band");
    assert!(right.corners().iter().all(|corner| corner.0 >= 75.0));
    assert!(fill_block(layout, 50.0, 100.0, Corner::Top).is_none());
}
