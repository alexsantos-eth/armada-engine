use super::*;
use crate::assets::sprites::{ground_key, scene_key};
use crate::game::config::{
    CHUNK_CULL_MARGIN, ENTITY_LAYER, PLAYER_BEHIND_LAYER, PLAYER_FRONT_LAYER,
    PREVIEW_ELEVATION_STEP, PREVIEW_TILE_HEIGHT, PREVIEW_TILE_WIDTH, SceneMetrics,
};
use crate::lighting::shadow_view::GROUND_SHADOW_LAYER;
use crate::lighting::shadow_view_atlas::SLOT_COUNT;
use crate::terrain::terrain_view_blocks::TERRAIN_LAYER;
use iso::camera::{Camera, ScreenSize, visible_chunks};
use iso::scene_order::compare_draw_keys;

/// The shadow atlas holds nine chunks; the camera may not ask for more than it holds.
#[test]
fn the_atlas_holds_more_chunks_than_the_camera_can_show() {
    let viewport = ScreenSize {
        width: 3840.0,
        height: 2160.0,
    };
    let projection = preview_projection(0.0, 0.0, SceneMetrics::REFERENCE);
    let camera = Camera {
        x: 0.0,
        y: 0.0,
        zoom: 1.0,
    };

    let culled = visible_chunks(camera, viewport, projection, CHUNK_CULL_MARGIN);

    assert!(
        culled.len() <= SLOT_COUNT,
        "the camera shows {} chunks and the shadow atlas holds {SLOT_COUNT}",
        culled.len()
    );
}

#[test]
fn player_feet_stay_at_their_terrain_column_centre() {
    let projection = ProjectionConfig {
        tile_width: 150.0,
        tile_height: 75.0,
        elevation_step: Some(50.0),
        origin_x: 400.0,
        origin_y: 300.0,
    };
    let position = GridPoint { x: 12.0, y: 7.0 };

    assert_eq!(
        player_feet(position, 0.0, projection),
        ScreenPoint {
            x: 775.0,
            y: -450.0
        },
        "player feet use the same projected centre as their supporting terrain column"
    );
}

#[test]
fn the_player_is_drawn_at_its_measured_artwork_scaled_about_its_feet() {
    let ink = InkBox {
        x: -0.128_125,
        y: -0.278_809,
        width: 0.263_086,
        height: 0.332_91,
    };
    let feet = ScreenPoint { x: 400.0, y: 300.0 };

    let layout = ink_layout(feet, ink.scaled(PLAYER_SCALE), PREVIEW_TILE_WIDTH);

    let expect = |value: f64| value * PLAYER_SCALE * PREVIEW_TILE_WIDTH;
    assert!((layout.x - (feet.x + expect(ink.x))).abs() < 1e-9);
    assert!((layout.y - (feet.y + expect(ink.y))).abs() < 1e-9);
    assert!((layout.width - expect(ink.width)).abs() < 1e-9);
    assert!((layout.height - expect(ink.height)).abs() < 1e-9);
    assert!(
        layout.width < PREVIEW_TILE_WIDTH,
        "the figure is narrower than the tile it stands on"
    );
}

#[test]
fn body_motion_scales_the_player_about_its_feet() {
    use crate::player::body_motion::BodyScale;

    let feet = ScreenPoint { x: 400.0, y: 300.0 };
    let layout = ink_layout(
        feet,
        InkBox {
            x: -0.1,
            y: -0.3,
            width: 0.2,
            height: 0.3,
        },
        280.0,
    );
    let scaled = scale_player_layout(layout, feet, BodyScale { x: 0.9, y: 1.2 });

    assert_eq!(scaled.x + scaled.width / 2.0, feet.x);
    assert_eq!(scaled.y + scaled.height, feet.y);
    assert_eq!(scaled.width, layout.width * 0.9);
    assert_eq!(scaled.height, layout.height * 1.2);
}

#[test]
fn the_player_and_what_stands_on_its_column_sort_by_the_same_point() {
    let (x, y, elevation) = (12.5, 7.5, 2.0);
    let key = |layer| scene_key(x, y, elevation, layer, PREVIEW_TILE_HEIGHT);

    let entity = key(ENTITY_LAYER);
    let behind = key(PLAYER_BEHIND_LAYER);
    let front = key(PLAYER_FRONT_LAYER);

    assert_eq!(behind.depth, entity.depth, "one cell is one depth");
    assert_eq!(
        compare_draw_keys(&behind, &entity),
        std::cmp::Ordering::Less,
        "walking along the back of the column it goes under the tree"
    );
    assert_eq!(
        compare_draw_keys(&front, &entity),
        std::cmp::Ordering::Greater,
        "along the front of the same column it goes over it"
    );

    let own_ground = ground_key(x, y, elevation, TERRAIN_LAYER, PREVIEW_TILE_HEIGHT);
    assert_eq!(
        compare_draw_keys(&own_ground, &behind),
        std::cmp::Ordering::Less,
        "the player stands on its column's top, not under it"
    );
}

/// Ground level with the player towards the camera is drawn under it; a step up still covers it.
#[test]
fn level_ground_towards_the_camera_never_covers_the_player_and_a_step_still_does() {
    use std::cmp::Ordering;

    let (x, y, elevation) = (12.5, 7.5, 2.0);
    for layer in [PLAYER_BEHIND_LAYER, PLAYER_FRONT_LAYER] {
        let player = scene_key(x, y, elevation, layer, PREVIEW_TILE_HEIGHT);
        for (dx, dy) in [(-1.0, 0.0), (0.0, -1.0)] {
            let level = ground_key(
                x + dx,
                y + dy,
                elevation,
                TERRAIN_LAYER,
                PREVIEW_TILE_HEIGHT,
            );
            assert_eq!(
                compare_draw_keys(&level, &player),
                Ordering::Less,
                "ground level with the player's at ({dx}, {dy}) is drawn under it"
            );
            let step = ground_key(
                x + dx,
                y + dy,
                elevation + 1.0,
                TERRAIN_LAYER,
                PREVIEW_TILE_HEIGHT,
            );
            assert_eq!(
                compare_draw_keys(&step, &player),
                Ordering::Greater,
                "a step up at ({dx}, {dy}) still hides the player behind it"
            );
        }
    }
}

/// Walking up a flight, the ledge above it must keep covering the player until the feet pass its
/// top: the key's elevation rides the feet, so the order tilts gradually instead of snapping with
/// the rounded column to the flight's top level.
#[test]
fn climbing_tilts_the_order_against_the_ledge_with_the_feet() {
    use std::cmp::Ordering;

    let column = WorldCoord { x: 12, y: 7 };
    let ledge = ground_key(12.5, 6.5, 3.0, TERRAIN_LAYER, PREVIEW_TILE_HEIGHT);

    let midway = player_key(column, 2.4, PLAYER_FRONT_LAYER, PREVIEW_TILE_HEIGHT);
    assert_eq!(
        compare_draw_keys(&midway, &ledge),
        Ordering::Less,
        "feet below the ledge's top: it is drawn after and covers the player"
    );

    let at_the_top = player_key(column, 3.0, PLAYER_FRONT_LAYER, PREVIEW_TILE_HEIGHT);
    assert_eq!(
        compare_draw_keys(&at_the_top, &ledge),
        Ordering::Greater,
        "feet at the ledge's top: the front layer walks over it"
    );

    let descending = player_key(column, 2.99, PLAYER_FRONT_LAYER, PREVIEW_TILE_HEIGHT);
    assert_eq!(
        compare_draw_keys(&descending, &ledge),
        Ordering::Less,
        "feet a hair below the ledge's top: coming down it covers again"
    );

    let shadow_midway = player_key(column, 2.4, GROUND_SHADOW_LAYER, PREVIEW_TILE_HEIGHT);
    assert_eq!(
        compare_draw_keys(&shadow_midway, &ledge),
        Ordering::Less,
        "the shadow rides the same feet"
    );
}

/// A flight stepped down still orders against its foot: below the lower ground's top face nothing
/// covers the player, whatever the rounded column holds.
#[test]
fn the_key_tracks_the_feet_not_the_columns_integer_level() {
    use std::cmp::Ordering;

    let column = WorldCoord { x: 12, y: 7 };
    let ground = ground_key(12.5, 6.5, 2.0, TERRAIN_LAYER, PREVIEW_TILE_HEIGHT);

    let standing = player_key(column, 2.0, PLAYER_FRONT_LAYER, PREVIEW_TILE_HEIGHT);
    assert_eq!(
        compare_draw_keys(&standing, &ground),
        Ordering::Greater,
        "feet at integer elevation: the front layer stands over the ground it ties with"
    );

    let mid_descent = player_key(column, 1.5, PLAYER_FRONT_LAYER, PREVIEW_TILE_HEIGHT);
    assert_eq!(
        compare_draw_keys(&mid_descent, &ground),
        Ordering::Less,
        "feet below that ground's top: it is drawn after and covers"
    );
}

/// The diamond of the cell across the corner starts where the feet stop.
#[test]
fn the_cell_across_the_corner_only_ever_touches_the_players_feet() {
    let projection = ProjectionConfig {
        origin_x: 0.0,
        origin_y: 0.0,
        tile_width: PREVIEW_TILE_WIDTH,
        tile_height: PREVIEW_TILE_HEIGHT,
        elevation_step: Some(PREVIEW_ELEVATION_STEP),
    };
    let (cx, cy, elevation) = (12.0, 7.0, 2.0);
    let feet = player_feet(
        GridPoint {
            x: cx - 0.5,
            y: cy - 0.5,
        },
        elevation,
        projection,
    );
    let across = project_block(
        GridPoint {
            x: cx - 0.5,
            y: cy - 0.5,
        },
        elevation,
        projection,
    );
    assert!(
        (across.screen_y - PREVIEW_TILE_HEIGHT / 2.0 - feet.y).abs() < 1e-9,
        "the diamond starts where the feet stop"
    );
}

/// A shadow is painted on a cell's top, so it sorts with the ground it lies on and never covers the
/// player walking over it.
#[test]
fn what_is_painted_on_the_ground_sorts_with_the_ground_it_lies_on() {
    use std::cmp::Ordering;

    let (x, y, elevation) = (12.5, 7.5, 2.0);
    let shadow = ground_key(x, y, elevation, GROUND_SHADOW_LAYER, PREVIEW_TILE_HEIGHT);
    assert_eq!(
        compare_draw_keys(
            &ground_key(x, y, elevation, TERRAIN_LAYER, PREVIEW_TILE_HEIGHT),
            &shadow,
        ),
        Ordering::Less,
        "it lies on its own ground",
    );
    for (dx, dy) in [(-1.0, 0.0), (0.0, -1.0), (-1.0, -1.0)] {
        assert_eq!(
            compare_draw_keys(
                &ground_key(
                    x + dx,
                    y + dy,
                    elevation,
                    TERRAIN_LAYER,
                    PREVIEW_TILE_HEIGHT,
                ),
                &shadow,
            ),
            Ordering::Greater,
            "and the ground at ({dx}, {dy}) covers it, as it covered it before",
        );
    }
    assert_eq!(
        compare_draw_keys(
            &shadow,
            &scene_key(x, y, elevation, PLAYER_BEHIND_LAYER, PREVIEW_TILE_HEIGHT),
        ),
        Ordering::Less,
        "and the player walks over it",
    );
}

#[test]
fn player_shadow_is_below_the_player_on_its_supporting_column() {
    use std::cmp::Ordering;

    let shadow = scene_key(12.5, 7.5, 2.0, GROUND_SHADOW_LAYER, PREVIEW_TILE_HEIGHT);
    let player = scene_key(12.5, 7.5, 2.0, PLAYER_BEHIND_LAYER, PREVIEW_TILE_HEIGHT);

    assert_eq!(compare_draw_keys(&shadow, &player), Ordering::Less);
}

/// Moving every block of the terrain back by the same cell cannot change its order among itself.
#[test]
fn the_terrain_keeps_its_order_among_itself() {
    let cells = [
        (4.5, 9.5, 0.0),
        (3.5, 9.5, 1.0),
        (4.5, 8.5, -2.0),
        (3.5, 8.5, 3.0),
    ];
    for &(ax, ay, ae) in &cells {
        for &(bx, by, be) in &cells {
            let before = compare_draw_keys(
                &scene_key(ax, ay, ae, TERRAIN_LAYER, PREVIEW_TILE_HEIGHT),
                &scene_key(bx, by, be, TERRAIN_LAYER, PREVIEW_TILE_HEIGHT),
            );
            let after = compare_draw_keys(
                &ground_key(ax, ay, ae, TERRAIN_LAYER, PREVIEW_TILE_HEIGHT),
                &ground_key(bx, by, be, TERRAIN_LAYER, PREVIEW_TILE_HEIGHT),
            );
            assert_eq!(
                before, after,
                "({ax}, {ay}, {ae}) against ({bx}, {by}, {be})"
            );
        }
    }
}

#[test]
fn the_player_passes_behind_what_stands_on_the_far_half_of_its_column() {
    let column = WorldCoord { x: 12, y: 7 };

    assert_eq!(
        player_layer(GridPoint { x: 12.3, y: 7.0 }, column),
        PLAYER_BEHIND_LAYER,
        "past the column's centre it is further from the camera than the tree on it"
    );
    assert_eq!(
        player_layer(GridPoint { x: 11.7, y: 7.0 }, column),
        PLAYER_FRONT_LAYER,
        "before the centre it is nearer the camera and covers what stands there"
    );
    assert_eq!(
        player_layer(GridPoint { x: 12.0, y: 7.0 }, column),
        PLAYER_FRONT_LAYER,
        "on the centre it stands in front"
    );
    const {
        assert!(PLAYER_BEHIND_LAYER < ENTITY_LAYER && ENTITY_LAYER < PLAYER_FRONT_LAYER);
    }
}

/// The shadow atlas feeds the zoomed-out touch view too: a large coarse-pointer screen may not ask
/// for more chunks than it holds.
#[test]
fn the_atlas_holds_more_chunks_than_a_coarse_pointer_screen_can_show() {
    let viewport = ScreenSize {
        width: 3840.0,
        height: 2160.0,
    };
    let metrics = SceneMetrics::for_pointer(true);
    let projection = ProjectionConfig {
        origin_x: 0.0,
        origin_y: 0.0,
        tile_width: metrics.tile_width,
        tile_height: metrics.tile_height,
        elevation_step: Some(metrics.elevation_step),
    };
    let camera = Camera {
        x: 0.0,
        y: 0.0,
        zoom: 1.0,
    };

    let culled = visible_chunks(camera, viewport, projection, CHUNK_CULL_MARGIN);

    assert!(
        culled.len() <= SLOT_COUNT,
        "the coarse-pointer camera shows {} chunks and the shadow atlas holds {SLOT_COUNT}",
        culled.len()
    );
}

fn occlusion_sprite(cell: (f64, f64), cells: i32, along_y: bool) -> StandingSprite<'static> {
    let projection = preview_projection(400.0, 300.0, SceneMetrics::REFERENCE);
    let ground = project_block(
        GridPoint {
            x: cell.0,
            y: cell.1,
        },
        0.0,
        projection,
    );
    let (half, quarter) = (projection.tile_width / 2.0, projection.tile_height / 2.0);
    let reach = half * f64::from(cells - 1);
    StandingSprite {
        layout: SpriteLayout {
            x: ground.screen_x - half - if along_y { reach } else { 0.0 },
            y: ground.screen_y - projection.tile_width * 1.5,
            width: projection.tile_width + reach,
            height: projection.tile_width * 1.5 + quarter,
        },
        mask: None,
        cell,
        elevation: 0.0,
        anchor: ScreenPoint {
            x: ground.screen_x,
            y: ground.screen_y,
        },
        step: if along_y {
            (-half, -quarter)
        } else {
            (half, -quarter)
        },
        size: if along_y { (1, cells) } else { (cells, 1) },
        along_y,
    }
}

fn occlusion_player(at: (f64, f64)) -> Occludee {
    let projection = preview_projection(400.0, 300.0, SceneMetrics::REFERENCE);
    let position = GridPoint { x: at.0, y: at.1 };
    let feet = player_feet(position, 0.0, projection);
    let column = get_player_column(position);
    let width = projection.tile_width * 0.3;
    Occludee {
        area: SpriteLayout {
            x: feet.x - width / 2.0,
            y: feet.y - width * 2.0,
            width,
            height: width * 2.0,
        },
        key: player_key(
            column,
            0.0,
            player_layer(position, column),
            projection.tile_height,
        ),
    }
}

#[test]
fn a_tree_between_the_player_and_the_camera_hides_it() {
    let tree = occlusion_sprite((10.5, 10.5), 1, false);

    assert!(tree.hides(
        &occlusion_player((11.0, 11.0)),
        SceneMetrics::REFERENCE.tile_height
    ));
}

#[test]
fn a_tree_the_player_stands_in_front_of_hides_nothing() {
    let tree = occlusion_sprite((10.5, 10.5), 1, false);

    assert!(!tree.hides(
        &occlusion_player((9.0, 9.0)),
        SceneMetrics::REFERENCE.tile_height
    ));
}

#[test]
fn a_tree_far_to_one_side_hides_nothing_even_when_it_is_drawn_later() {
    let tree = occlusion_sprite((10.5, 10.5), 1, false);

    assert!(!tree.hides(
        &occlusion_player((14.0, 8.0)),
        SceneMetrics::REFERENCE.tile_height
    ));
}

#[test]
fn a_long_building_hides_the_player_only_behind_the_cells_drawn_after_it() {
    let hall = occlusion_sprite((10.5, 10.5), 3, false);
    let tile_height = SceneMetrics::REFERENCE.tile_height;

    assert!(hall.hides(&occlusion_player((12.0, 11.0)), tile_height));
    assert!(!hall.hides(&occlusion_player((12.0, 9.0)), tile_height));
}

#[test]
fn the_pieces_of_a_footprint_are_keyed_by_the_cells_they_stand_on() {
    let keys = |sprite: StandingSprite| -> Vec<(f64, f64)> {
        sprite.pieces().into_iter().map(|(cell, _)| cell).collect()
    };
    assert_eq!(
        keys(occlusion_sprite((4.5, 7.5), 2, false)),
        vec![(4.5, 7.5), (5.5, 7.5)]
    );
    assert_eq!(
        keys(occlusion_sprite((4.5, 7.5), 2, true)),
        vec![(4.5, 7.5), (4.5, 8.5)]
    );
}

#[test]
fn a_sprite_whose_artwork_is_elsewhere_in_its_rectangle_hides_nothing() {
    let empty = CoverMask::from_alpha(48, 48, |_, _| 0);
    let solid = CoverMask::from_alpha(48, 48, |_, _| 255);
    let tile_height = SceneMetrics::REFERENCE.tile_height;
    let player = occlusion_player((11.0, 11.0));

    let mut tree = occlusion_sprite((10.5, 10.5), 1, false);
    tree.mask = Some(&empty);
    assert!(!tree.hides(&player, tile_height));

    tree.mask = Some(&solid);
    assert!(tree.hides(&player, tile_height));
}

/// A small rock (`drawUnderPlayer`) in front of the player never covers it: the player's key is
/// lifted just past the rock's.
#[test]
fn ground_decor_in_front_of_the_player_draws_under_it() {
    use std::cmp::Ordering;

    let column = WorldCoord { x: 12, y: 7 };
    let key = player_key(column, 2.0, PLAYER_BEHIND_LAYER, PREVIEW_TILE_HEIGHT);
    let front = WorldCoord { x: 11, y: 6 };
    let rock = scene_key(11.5, 6.5, 2.0, ENTITY_LAYER, PREVIEW_TILE_HEIGHT);
    assert_eq!(compare_draw_keys(&key, &rock), Ordering::Less);

    let lifted = lift_over_ground_decor(key, 2.0, [(front, 2.0)], PREVIEW_TILE_HEIGHT);
    assert_eq!(
        compare_draw_keys(&lifted, &rock),
        Ordering::Greater,
        "the rock in front draws first, the player over it"
    );

    let on_a_step = lift_over_ground_decor(key, 2.0, [(front, 3.0)], PREVIEW_TILE_HEIGHT);
    assert_eq!(on_a_step, key, "a rock above the feet keeps its order");

    let behind = WorldCoord { x: 13, y: 8 };
    let kept = lift_over_ground_decor(key, 2.0, [(behind, 2.0)], PREVIEW_TILE_HEIGHT);
    assert_eq!(kept, key, "a rock behind already draws first");
}

#[test]
fn two_figures_on_one_column_draw_in_the_order_they_stand() {
    let column = WorldCoord { x: 6, y: 5 };
    let key = |at: GridPoint| {
        let base = player_key(column, 0.0, player_layer(at, column), PREVIEW_TILE_HEIGHT);
        nudge_figure_key(base, at, column, false)
    };
    let npc = key(GridPoint { x: 6.0, y: 5.0 });
    let in_front = key(GridPoint { x: 5.55, y: 5.0 });
    let behind = key(GridPoint { x: 6.45, y: 5.0 });
    assert_eq!(
        compare_draw_keys(&in_front, &npc),
        std::cmp::Ordering::Greater,
        "the player nearer the camera draws over the crab"
    );
    assert_eq!(
        compare_draw_keys(&behind, &npc),
        std::cmp::Ordering::Less,
        "and further away, under it"
    );

    let rock = scene_key(5.5, 5.5, 0.0, ENTITY_LAYER, PREVIEW_TILE_HEIGHT);
    let tree = scene_key(6.5, 5.5, 0.0, ENTITY_LAYER, PREVIEW_TILE_HEIGHT);
    assert_eq!(
        compare_draw_keys(&in_front, &tree),
        std::cmp::Ordering::Greater
    );
    assert_eq!(compare_draw_keys(&behind, &tree), std::cmp::Ordering::Less);
    let lifted = lift_over_ground_decor(
        behind,
        0.0,
        [(WorldCoord { x: 5, y: 5 }, 0.0)],
        PREVIEW_TILE_HEIGHT,
    );
    let lifted = nudge_figure_key(lifted, GridPoint { x: 6.45, y: 5.0 }, column, true);
    assert_eq!(
        compare_draw_keys(&lifted, &rock),
        std::cmp::Ordering::Greater,
        "a figure lifted over a rock stays over it"
    );
}

/// A rock two diagonals ahead lifts the player, but never past a tree (or one cell of a grove)
/// standing one diagonal ahead: the player stays behind the tree.
#[test]
fn a_lift_over_ground_decor_stops_behind_a_tree_in_front() {
    use std::cmp::Ordering;

    let column = WorldCoord { x: 12, y: 7 };
    let key = player_key(column, 2.0, PLAYER_BEHIND_LAYER, PREVIEW_TILE_HEIGHT);
    let rock_cell = WorldCoord { x: 11, y: 6 };
    let rock = scene_key(11.5, 6.5, 2.0, ENTITY_LAYER, PREVIEW_TILE_HEIGHT);
    let lifted = lift_over_ground_decor(key, 2.0, [(rock_cell, 2.0)], PREVIEW_TILE_HEIGHT);
    assert_eq!(compare_draw_keys(&lifted, &rock), Ordering::Greater);

    for tree_cell in [WorldCoord { x: 11, y: 7 }, WorldCoord { x: 12, y: 6 }] {
        let tree = scene_key(
            f64::from(tree_cell.x) + 0.5,
            f64::from(tree_cell.y) + 0.5,
            2.0,
            ENTITY_LAYER,
            PREVIEW_TILE_HEIGHT,
        );
        let held = hold_behind_cover(
            key,
            lifted,
            [standing_cover(tree_cell, 2.0, PREVIEW_TILE_HEIGHT)],
        );
        let held = nudge_figure_key(held, GridPoint { x: 12.4, y: 7.4 }, column, held != key);
        assert_eq!(
            compare_draw_keys(&held, &tree),
            Ordering::Less,
            "the tree in front still covers the player"
        );
        assert_ne!(
            compare_draw_keys(&held, &key),
            Ordering::Less,
            "the hold never drops below the player's own key"
        );
    }

    let behind = WorldCoord { x: 13, y: 8 };
    let kept = hold_behind_cover(
        key,
        lifted,
        [standing_cover(behind, 2.0, PREVIEW_TILE_HEIGHT)],
    );
    assert_eq!(kept, lifted, "a tree behind leaves the lift alone");
}

/// Down on the beach, with a rock on the sand in front, the player must not be drawn over the grass
/// ledge one level up between them.
#[test]
fn a_lift_over_ground_decor_stops_behind_a_higher_ledge_in_front() {
    use std::cmp::Ordering;

    let column = WorldCoord { x: 12, y: 7 };
    let feet = 2.0;
    let key = player_key(column, feet, PLAYER_BEHIND_LAYER, PREVIEW_TILE_HEIGHT);
    let rock = WorldCoord { x: 11, y: 6 };
    let lifted = lift_over_ground_decor(key, feet, [(rock, feet)], PREVIEW_TILE_HEIGHT);
    assert_eq!(
        compare_draw_keys(
            &lifted,
            &ground_key(11.5, 6.5, 3.0, TERRAIN_LAYER, PREVIEW_TILE_HEIGHT)
        ),
        Ordering::Greater,
        "without the hold the lift carries the player past the ledge (the bug)"
    );

    for ledge_cell in [
        WorldCoord { x: 11, y: 6 },
        WorldCoord { x: 11, y: 7 },
        WorldCoord { x: 12, y: 6 },
    ] {
        for top in [3, 4] {
            let ledge = ledge_cover(ledge_cell, top, feet, PREVIEW_TILE_HEIGHT)
                .expect("a higher column is a ledge");
            let held = hold_behind_cover(key, lifted, [ledge]);
            let held = nudge_figure_key(held, GridPoint { x: 12.4, y: 7.4 }, column, held != key);
            for level in 3..=top {
                let block = ground_key(
                    f64::from(ledge_cell.x) + 0.5,
                    f64::from(ledge_cell.y) + 0.5,
                    f64::from(level),
                    TERRAIN_LAYER,
                    PREVIEW_TILE_HEIGHT,
                );
                assert_eq!(
                    compare_draw_keys(&held, &block),
                    Ordering::Less,
                    "the block at {level} of the ledge at {ledge_cell:?} still covers the player"
                );
            }
            assert_ne!(compare_draw_keys(&held, &key), Ordering::Less);
        }
    }

    for level in [1, 2] {
        assert_eq!(
            ledge_cover(WorldCoord { x: 11, y: 6 }, level, feet, PREVIEW_TILE_HEIGHT),
            None,
            "ground at or below the feet never holds the lift"
        );
    }
}

/// Halfway up a climb the feet sit between two levels: the ledge's block above the feet still
/// counts, the one the feet have passed does not.
#[test]
fn a_ledge_covers_from_its_lowest_block_above_the_feet() {
    let cell = WorldCoord { x: 11, y: 6 };
    assert_eq!(
        ledge_cover(cell, 4, 2.5, PREVIEW_TILE_HEIGHT),
        Some(ground_key(
            11.5,
            6.5,
            3.0,
            TERRAIN_LAYER,
            PREVIEW_TILE_HEIGHT
        ))
    );
    assert_eq!(ledge_cover(cell, 3, 3.0, PREVIEW_TILE_HEIGHT), None);
}

fn water_top(depth: f64, level: f64) -> SpriteDraw {
    SpriteDraw::water(
        DrawKey {
            depth,
            layer: TERRAIN_LAYER,
        },
        [(0.0, 0.0); 4],
        [(0.0, 0.0); 4],
        [1.0; 4],
    )
    .on_surface(level)
}

/// A swimmer hangs below its cell, so the water of the cells in front of it at its own level or
/// lower must draw before it, while a higher pool still covers it.
#[test]
fn a_swimmer_is_drawn_over_the_water_in_front_of_it_unless_that_water_is_higher() {
    let swimmer = DrawKey {
        depth: 10.0,
        layer: PLAYER_FRONT_LAYER,
    };
    let mut draws = vec![
        water_top(12.0, 3.0),
        water_top(12.0, 2.0),
        water_top(12.0, 4.0),
        water_top(8.0, 3.0),
    ];

    keep_swimmer_over_water(&mut draws, swimmer, 3.0);

    let behind = |draw: &SpriteDraw| compare_draw_keys(&draw.key, &swimmer).is_lt();
    assert!(behind(&draws[0]) && behind(&draws[1]) && behind(&draws[3]));
    assert!(!behind(&draws[2]));
    assert_eq!(draws[3].key.depth, 8.0);
}

/// Under the water line a swimmer is drawn dark, above it as it is, the line itself rippling.
#[test]
fn a_swimmer_is_drawn_in_two_parts_the_lower_one_darkened() {
    let key = DrawKey {
        depth: 1.0,
        layer: PLAYER_FRONT_LAYER,
    };
    let layout = SpriteLayout {
        x: 0.0,
        y: 0.0,
        width: 10.0,
        height: 10.0,
    };
    let body = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
    let frame = SpriteFrame {
        x: 0,
        y: 0,
        width: 10,
        height: 10,
    };

    let still = submerged_halves(key, 0, frame, layout, body, (0.0, 0.0));
    let later = submerged_halves(key, 0, frame, layout, body, (400.0, 0.0));

    let tints: Vec<Color> = still
        .iter()
        .map(|draw| match &draw.kind {
            DrawKind::Sprite { tint, .. } => *tint,
            _ => panic!("a sprite"),
        })
        .collect();
    assert_eq!(tints.len(), 2 * SUBMERGED_STRIPS);
    assert!(tints[..SUBMERGED_STRIPS].iter().all(|t| *t == WHITE));
    assert!(
        tints[SUBMERGED_STRIPS..]
            .iter()
            .all(|t| *t == SUBMERGED_TINT)
    );
    let line = |draws: &[SpriteDraw]| match &draws[SUBMERGED_STRIPS].kind {
        DrawKind::Sprite {
            band: Some(band), ..
        } => band.corners()[0].1,
        _ => panic!("a band"),
    };
    assert_ne!(line(&still), line(&later));
}

/// Sunk all the way, the swimmer is drawn only in the sunk tint, none of it left above the water.
#[test]
fn a_swimmer_that_has_sunk_is_wholly_in_the_sunk_tint() {
    let key = DrawKey {
        depth: 1.0,
        layer: PLAYER_FRONT_LAYER,
    };
    let layout = SpriteLayout {
        x: 0.0,
        y: 0.0,
        width: 10.0,
        height: 10.0,
    };
    let body = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
    let frame = SpriteFrame {
        x: 0,
        y: 0,
        width: 10,
        height: 10,
    };

    let sunk = submerged_halves(key, 0, frame, layout, body, (0.0, 1.0));

    assert_eq!(sunk.len(), SUBMERGED_STRIPS);
    assert!(sunk.iter().all(|draw| matches!(
        &draw.kind,
        DrawKind::Sprite { tint, .. } if *tint == SUNK_TINT
    )));
}

/// A building cut into bands reads at one depth, so its haze and blur do not step at each cut.
#[test]
fn the_bands_of_one_building_read_at_their_mean_depth() {
    let layout = SpriteLayout {
        x: 0.0,
        y: 0.0,
        width: 10.0,
        height: 10.0,
    };
    let frame = SpriteFrame {
        x: 0,
        y: 0,
        width: 10,
        height: 10,
    };
    let at = |depth: f64| {
        SpriteDraw::band(
            DrawKey {
                depth,
                layer: ENTITY_LAYER,
            },
            0,
            frame,
            layout,
            None,
        )
    };
    let mut bands = vec![at(-30.0), at(-20.0), at(-10.0)];
    read_as_one(&mut bands);
    assert!(
        bands
            .iter()
            .all(|draw| draw.focus == Focus::Spanning { depth: -20.0 })
    );
    assert_eq!(bands[0].key.depth, -30.0, "the draw order is untouched");

    let mut alone = vec![at(-5.0)];
    read_as_one(&mut alone);
    assert_eq!(alone[0].focus, Focus::Standing);
}

/// Feet a hair under the next level put the ledge's key before the player's through the x term alone; the
/// lift over a rock on the diagonal must still stop behind it.
#[test]
fn a_ledge_a_hair_above_the_feet_still_covers_a_lifted_player() {
    use std::cmp::Ordering;

    let column = WorldCoord { x: 8, y: 7 };
    let feet = 0.95;
    let key = player_key(column, feet, PLAYER_FRONT_LAYER, PREVIEW_TILE_HEIGHT);
    let rock = WorldCoord { x: 7, y: 6 };
    let lifted = lift_over_ground_decor(key, feet, [(rock, 0.0)], PREVIEW_TILE_HEIGHT);
    let ledge_cell = WorldCoord { x: 7, y: 7 };
    let ledge =
        ledge_cover(ledge_cell, 2, feet, PREVIEW_TILE_HEIGHT).expect("a ledge above the feet");
    let held = clamp_before_ledges(hold_behind_cover(key, lifted, []), [ledge]);
    for level in 1..=2 {
        let block = ground_key(
            7.5,
            7.5,
            f64::from(level),
            TERRAIN_LAYER,
            PREVIEW_TILE_HEIGHT,
        );
        assert_eq!(
            compare_draw_keys(&held, &block),
            Ordering::Less,
            "level {level} covers the player"
        );
    }
}
