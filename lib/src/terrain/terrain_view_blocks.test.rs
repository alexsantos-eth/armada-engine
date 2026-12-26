use std::collections::HashMap;

use super::{
    MAX_EXPOSED_BLOCKS, Surroundings, TerrainFrames, collect_terrain_sprites, exposed_floor,
};
use iso::assets::{InkBox, SpriteFrame, wide_taper_index};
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
        snow_path_frames: [None; 16],
        wide_path_frames: [None; 16],
        snow_wide_path_frames: [None; 16],
        wide_taper_frames: std::array::from_fn(|index| {
            Some((
                SpriteFrame {
                    x: 3000 + index as u32,
                    y: 0,
                    width: 32,
                    height: 32,
                },
                block,
            ))
        }),
        snow_wide_taper_frames: [None; 16],
        sand_edge_frames: std::array::from_fn(|index| {
            Some((
                SpriteFrame {
                    x: 4001 + index as u32,
                    y: 0,
                    width: 32,
                    height: 32,
                },
                block,
            ))
        }),
        ground_sand_edge_frames: std::array::from_fn(|index| {
            Some((
                SpriteFrame {
                    x: 5001 + index as u32,
                    y: 0,
                    width: 32,
                    height: 32,
                },
                block,
            ))
        }),
        ground_edge_layer_frames: std::array::from_fn(|index| {
            Some((
                SpriteFrame {
                    x: 6001 + index as u32,
                    y: 0,
                    width: 32,
                    height: 32,
                },
                block,
            ))
        }),
        ground_edge_frames: std::array::from_fn(|index| {
            Some((
                SpriteFrame {
                    x: 2001 + index as u32,
                    y: 0,
                    width: 32,
                    height: 32,
                },
                block,
            ))
        }),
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
            stairs_shade: |_| None,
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
            stairs_shade: |_| None,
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

#[test]
fn a_path_variant_without_its_own_frame_falls_back_to_the_plain_path() {
    let frames = test_frames();
    for mask in 0..16u8 {
        let plain = frames.path(mask);
        assert!(plain.is_some());
        assert_eq!(frames.snow_path(mask), plain);
        assert_eq!(frames.wide_path(mask), plain);
        assert_eq!(frames.snow_wide_path(mask), plain);
    }
}

#[test]
fn a_path_variant_with_its_own_frame_wins_and_the_mask_keeps_four_bits() {
    let mut frames = test_frames();
    let own = frames
        .path(3)
        .map(|(frame, ink)| (SpriteFrame { x: 77, ..frame }, ink));
    frames.snow_path_frames[3] = own;
    frames.wide_path_frames[3] = own;
    assert_eq!(frames.snow_path(3), own);
    assert_eq!(
        frames.snow_path(0b1_0011),
        own,
        "only the low four bits count"
    );
    assert_eq!(frames.wide_path(3), own);
    assert_eq!(frames.snow_wide_path(3), frames.snow_path(3));
}

/// The ground-edge frames drawn, as the corner masks they answer (`x = 2000 + mask`).
fn ground_edge_masks(draws: &[SpriteDraw]) -> Vec<u32> {
    draws
        .iter()
        .filter_map(|draw| match &draw.kind {
            DrawKind::Sprite { frame, .. } if (2001..2016).contains(&frame.x) => {
                Some(frame.x - 2000)
            }
            _ => None,
        })
        .collect()
}

fn ground_beside_grass(elevation: i32) -> Vec<SpriteDraw> {
    let ground = TerrainColumn {
        surface: TerrainMaterial::Ground,
        ..column(1, 0, elevation)
    };
    let columns = [column(0, 0, 2), ground];
    collected(&columns, |_| Some(2), |_, _| None)
}

#[test]
fn grass_beside_ground_draws_the_edge_of_its_touched_corners() {
    assert_eq!(ground_edge_masks(&ground_beside_grass(2)), vec![1 | 2]);
}

#[test]
fn grass_beside_ground_a_level_apart_keeps_its_plain_block() {
    let ground = TerrainColumn {
        surface: TerrainMaterial::Ground,
        ..column(1, 0, 3)
    };
    let columns = [column(0, 0, 2), ground];
    let height_at = |at: WorldCoord| columns.iter().find(|c| c.coord == at).map(|c| c.elevation);
    let draws = collected(&columns, height_at, |_, _| None);
    assert!(ground_edge_masks(&draws).is_empty());
}

/// The wide road cells beside a one-column road draw the taper that keeps their narrow side narrow.
#[test]
fn a_wide_road_cell_beside_a_narrow_road_draws_its_taper() {
    let mut columns = vec![];
    for x in 0..=1 {
        for y in 0..=1 {
            columns.push(path_column(x, y));
        }
    }
    columns.push(path_column(2, 0));
    let draws = collected(&columns, |_| Some(2), |_, _| None);
    let tapers: Vec<u32> = draws
        .iter()
        .filter_map(|draw| match &draw.kind {
            DrawKind::Sprite { frame, .. } if (3000..3016).contains(&frame.x) => {
                Some(frame.x - 3000)
            }
            _ => None,
        })
        .collect();
    assert_eq!(tapers, vec![wide_taper_index(2 | 4, 1).unwrap() as u32]);
}

fn frame_xs(draws: &[SpriteDraw]) -> Vec<u32> {
    draws
        .iter()
        .filter_map(|draw| match &draw.kind {
            DrawKind::Sprite { frame, .. } => Some(frame.x),
            _ => None,
        })
        .collect()
}

fn beside(host: TerrainMaterial, other: TerrainMaterial) -> Vec<SpriteDraw> {
    let host = TerrainColumn {
        surface: host,
        ..column(0, 0, 2)
    };
    let other = TerrainColumn {
        surface: other,
        ..column(1, 0, 2)
    };
    collected(&[host, other], |_| Some(2), |_, _| None)
}

#[test]
fn grass_beside_sand_draws_the_sand_edge() {
    let xs = frame_xs(&beside(TerrainMaterial::Grass, TerrainMaterial::Sand));
    assert!(xs.contains(&(4000 + 3)), "corners +x−y and +x+y touch sand");
}

#[test]
fn ground_beside_sand_draws_the_ground_sand_edge() {
    let xs = frame_xs(&beside(TerrainMaterial::Ground, TerrainMaterial::Sand));
    assert!(xs.contains(&(5000 + 3)));
}

#[test]
fn grass_prefers_the_material_that_touches_more_corners() {
    let grass = column(0, 0, 2);
    let sand = |x, y| TerrainColumn {
        surface: TerrainMaterial::Sand,
        ..column(x, y, 2)
    };
    let ground = TerrainColumn {
        surface: TerrainMaterial::Ground,
        ..column(1, -1, 2)
    };
    let columns = [grass, sand(1, 0), sand(0, 1), ground];
    let xs = frame_xs(&collected(&columns, |_| Some(2), |_, _| None));
    assert!(
        xs.contains(&(4000 + 7)),
        "sand touches three corners, ground one"
    );
}

/// The earth patches drawn over road cells, as the corner masks they answer (`x = 6000 + mask`).
fn layer_masks(draws: &[SpriteDraw]) -> Vec<u32> {
    frame_xs(draws)
        .into_iter()
        .filter(|x| (6001..6016).contains(x))
        .map(|x| x - 6000)
        .collect()
}

#[test]
fn a_road_beside_ground_gets_the_earth_patch_of_its_touched_corners() {
    let ground = TerrainColumn {
        surface: TerrainMaterial::Ground,
        ..column(1, 0, 2)
    };
    let draws = collected(&[path_column(0, 0), ground], |_| Some(2), |_, _| None);
    assert_eq!(layer_masks(&draws), vec![1 | 2]);
}

#[test]
fn a_road_with_no_ground_beside_it_gets_no_patch() {
    let draws = collected(
        &[path_column(0, 0), column(1, 0, 2)],
        |_| Some(2),
        |_, _| None,
    );
    assert!(layer_masks(&draws).is_empty());
}

#[test]
fn a_road_beside_ground_a_level_apart_gets_no_patch() {
    let ground = TerrainColumn {
        surface: TerrainMaterial::Ground,
        ..column(1, 0, 3)
    };
    let columns = [path_column(0, 0), ground];
    let height_at = |at: WorldCoord| columns.iter().find(|c| c.coord == at).map(|c| c.elevation);
    assert!(layer_masks(&collected(&columns, height_at, |_, _| None)).is_empty());
}
