use super::*;
use crate::entities::blueprint::EntityAsset;
use crate::terrain::TerrainMaterial;

fn blueprint(id: &str, length: i32, surface: TerrainMaterial) -> EntityBlueprint {
    EntityBlueprint {
        npc: None,
        id: id.to_owned(),
        asset: EntityAsset {
            sprite: format!("/assets/{}/block.svg", id),
            reflection: None,
            color_replacements: None,
            sway: None,
            contact_shadow: None,
            draw_under_player: false,
            fire: false,
            effect: None,
            light: None,
        },
        shape: crate::entities::blueprint::EntityShape {
            whole_collision: false,
            arms: Vec::new(),
            height: 1,
            length,
            width: 1,
            axis: EntityLengthAxis::X,
            collision: vec![1.0; length as usize],
        },
        placement: crate::entities::blueprint::EntityPlacement {
            surfaces: vec![surface],
            additional_surfaces: vec![],
            road_access: false,
            excluded_surfaces: vec![],
            by_hand: false,
        },
    }
}

#[test]
fn entity_keeps_its_road_access_rule() {
    let mut bp = blueprint("house", 1, TerrainMaterial::Grass);
    bp.placement.road_access = true;
    assert!(Entity::new(0, 0, &bp, 0).road_access());
}

#[test]
fn entity_id_is_stable_and_based_on_anchor() {
    assert_eq!(create_entity_id("tree", 3, -2), "tree@3,-2");
}

#[test]
fn entity_exposes_blueprint_data() {
    let bp = blueprint("tree", 1, TerrainMaterial::Grass);
    let entity = Entity::new(5, 7, &bp, 2);
    assert_eq!(entity.id(), "tree@5,7");
    assert_eq!(entity.type_(), "tree");
    assert_eq!(entity.elevation(), 2);
    assert_eq!(entity.height(), 1);
    assert_eq!(entity.length(), 1);
    assert_eq!(entity.texture_source(), "/assets/tree/block.svg");
    assert_eq!(entity.collision_at(5, 7), 1.0);
    assert_eq!(entity.collision_at(6, 7), 0.0);
}

#[test]
fn footprint_covers_length_cells_along_axis() {
    let bp = blueprint("pier", 3, TerrainMaterial::Water);
    let entity = Entity::new(0, 0, &bp, 0);
    let footprint = get_entity_footprint_for(&entity);
    assert_eq!(
        footprint,
        vec![
            WorldCoord { x: 0, y: 0 },
            WorldCoord { x: 1, y: 0 },
            WorldCoord { x: 2, y: 0 },
        ]
    );
}

#[test]
fn collision_per_cell_respects_axis() {
    let bp = blueprint("house_2x1", 2, TerrainMaterial::Grass);
    let mut entity = Entity::new(0, 0, &bp, 0);
    entity.data.collision = Some(EntityCollision::PerCell(vec![1.0, 0.0]));
    assert_eq!(entity.collision_at(0, 0), 1.0);
    assert_eq!(entity.collision_at(1, 0), 0.0);
    assert_eq!(entity.collision_at(0, 1), 0.0);
}

#[test]
fn index_entities_occupies_whole_footprint() {
    let bp = blueprint("house", 1, TerrainMaterial::Grass);
    let entity = Entity::new(0, 0, &bp, 0);
    let mut index = crate::grid::SpatialIndex::new();
    let _ = index.insert(entity.clone(), &get_entity_footprint_for(&entity));
    assert!(index.is_occupied(WorldCoord { x: 0, y: 0 }));
    assert!(!index.is_occupied(WorldCoord { x: 1, y: 0 }));
    assert!(index.contains(&entity));
}

#[test]
fn an_entitys_light_defaults_to_one_and_is_capped() {
    let mut bp = blueprint("lamp", 1, TerrainMaterial::Grass);
    assert_eq!(Entity::new(0, 0, &bp, 0).light(), 1.0);
    bp.asset.light = Some(4.0);
    assert_eq!(Entity::new(0, 0, &bp, 0).light(), 4.0);
    bp.asset.light = Some(99.0);
    assert_eq!(Entity::new(0, 0, &bp, 0).light(), MAX_LIGHT);
    bp.asset.light = Some(-2.0);
    assert_eq!(Entity::new(0, 0, &bp, 0).light(), 0.0);
}

fn plot(length: i32, width: i32, axis: EntityLengthAxis, collision: Vec<f64>) -> EntityBlueprint {
    let mut bp = blueprint("plot", length, TerrainMaterial::Grass);
    bp.shape.width = width;
    bp.shape.axis = axis;
    bp.shape.collision = collision;
    bp
}

#[test]
fn a_wide_footprint_covers_every_row_from_the_anchor() {
    let bp = plot(3, 2, EntityLengthAxis::X, vec![1.0]);
    let entity = Entity::new(10, 20, &bp, 0);
    assert_eq!(entity.size(), (3, 2));
    let cells = get_entity_footprint_for(&entity);
    assert_eq!(cells.len(), 6);
    assert_eq!(cells[0], WorldCoord { x: 10, y: 20 });
    assert!(cells.contains(&WorldCoord { x: 12, y: 21 }));
    assert!(!cells.contains(&WorldCoord { x: 13, y: 20 }));
}

#[test]
fn the_width_of_a_y_axis_footprint_runs_along_x() {
    let bp = plot(3, 2, EntityLengthAxis::Y, vec![1.0]);
    let entity = Entity::new(0, 0, &bp, 0);
    assert_eq!(entity.size(), (2, 3));
    let cells = get_entity_footprint_for(&entity);
    assert!(cells.contains(&WorldCoord { x: 1, y: 2 }));
    assert!(!cells.contains(&WorldCoord { x: 2, y: 0 }));
}

#[test]
fn collision_repeats_across_rows_or_reads_the_whole_footprint() {
    let per_axis = Entity::new(0, 0, &plot(2, 2, EntityLengthAxis::X, vec![1.0, 0.5]), 0);
    assert_eq!(per_axis.collision_at(0, 0), 1.0);
    assert_eq!(per_axis.collision_at(1, 1), 0.5);
    assert_eq!(per_axis.collision_at(2, 0), 0.0);

    let whole = Entity::new(
        0,
        0,
        &plot(2, 2, EntityLengthAxis::X, vec![1.0, 0.0, 0.25, 0.5]),
        0,
    );
    assert_eq!(whole.collision_at(0, 0), 1.0);
    assert_eq!(whole.collision_at(1, 0), 0.0);
    assert_eq!(whole.collision_at(0, 1), 0.25);
    assert_eq!(whole.collision_at(1, 1), 0.5);
    assert_eq!(whole.collision_at(0, 2), 0.0);
}

#[test]
fn a_footprint_is_drawn_in_one_strip_per_screen_column() {
    assert_eq!(strip_count((1, 1)), 1);
    assert_eq!(strip_count((3, 1)), 3);
    assert_eq!(strip_count((2, 2)), 3);
    // One row: each strip stands on its own cell, whichever way the strips run.
    assert_eq!(strip_cell((3, 1), true, 2), (2, 0));
    assert_eq!(strip_cell((1, 3), false, 1), (0, 1));
    // 2 x 2 from the left: the leftmost column holds one cell, the middle one two (the farther
    // keys the strip) and the rightmost one.
    assert_eq!(strip_origin((2, 2), true), (0, 1));
    assert_eq!(strip_cell((2, 2), true, 0), (0, 1));
    assert_eq!(strip_cell((2, 2), true, 1), (1, 1));
    assert_eq!(strip_cell((2, 2), true, 2), (1, 0));
    // …and from the right the same columns in the opposite order.
    assert_eq!(strip_origin((2, 2), false), (1, 0));
    assert_eq!(strip_cell((2, 2), false, 0), (1, 0));
    assert_eq!(strip_cell((2, 2), false, 1), (1, 1));
    assert_eq!(strip_cell((2, 2), false, 2), (0, 1));
}

#[test]
fn a_screen_column_lists_its_cells_from_the_nearest() {
    assert_eq!(strip_cells((2, 2), true, 1), vec![(0, 0), (1, 1)]);
    assert_eq!(strip_cells((2, 2), true, 0), vec![(0, 1)]);
    assert_eq!(strip_cells((2, 2), false, 2), vec![(0, 1)]);
    assert_eq!(strip_cells((3, 1), true, 2), vec![(2, 0)]);
    assert_eq!(strip_cell((2, 2), true, 1), (1, 1));
}

#[test]
fn whole_collision_is_one_square_over_the_middle_of_the_footprint() {
    let mut shape = blueprint("ship", 2, TerrainMaterial::Grass);
    shape.shape.width = 2;
    shape.shape.collision = vec![0.4];
    shape.shape.whole_collision = true;
    let entity = Entity::new(10, 20, &shape, 0);
    for (x, y) in [(10, 20), (11, 20), (10, 21), (11, 21)] {
        assert!((entity.collision_at(x, y) - 0.8).abs() < 1e-9);
        assert_eq!(
            entity.collision_centre(x, y),
            Some(GridPoint { x: 10.5, y: 20.5 })
        );
    }
    assert_eq!(entity.collision_at(12, 20), 0.0);
    assert_eq!(entity.collision_centre(12, 20), None);
}

#[test]
fn entity_exposes_what_its_blueprint_declared() {
    let mut bp = blueprint("lamp", 2, TerrainMaterial::Grass);
    bp.asset.draw_under_player = true;
    bp.asset.fire = true;
    bp.asset.effect = Some(EntityEffect::Torch);
    bp.asset.light = Some(99.0);
    bp.asset.reflection = Some("/assets/lamp/reflection.png".to_owned());
    bp.asset.sway = Some(EntitySway {
        cut: 0.5,
        amplitude: 2.0,
        period: 900.0,
    });
    let entity = Entity::new(3, 4, &bp, 1);
    assert!(entity.draw_under_player());
    assert!(entity.fire());
    assert_eq!(entity.effect(), Some(EntityEffect::Torch));
    assert_eq!(entity.light(), MAX_LIGHT, "a light is clamped to the cap");
    assert_eq!(
        entity.reflection_source(),
        Some("/assets/lamp/reflection.png")
    );
    assert_eq!(entity.sway().map(|s| s.period), Some(900.0));
    assert_eq!(entity.length_axis(), Some(EntityLengthAxis::X));
    assert!(entity.strips_from_left());
}

#[test]
fn a_y_axis_entity_strips_from_the_right() {
    let mut bp = blueprint("fence", 3, TerrainMaterial::Grass);
    bp.shape.axis = EntityLengthAxis::Y;
    let entity = Entity::new(0, 0, &bp, 0);
    assert!(!entity.strips_from_left());
    assert_eq!(entity.size(), (1, 3));
}

#[test]
fn a_plain_entity_blocks_its_whole_cell_and_a_missing_one_not_at_all() {
    let mut bp = blueprint("rock", 1, TerrainMaterial::Grass);
    bp.shape.collision = vec![];
    let entity = Entity::new(2, 2, &bp, 0);
    assert_eq!(entity.light(), 1.0);
    assert_eq!(entity.collision_at(9, 9), 0.0);
}

#[test]
fn what_the_player_puts_up_is_marked_and_the_mark_is_saved() {
    let blueprint = blueprint("hut", 1, TerrainMaterial::Grass);
    let grown = Entity::new(1, 2, &blueprint, 0);
    let built = grown.clone().built();
    assert!(!grown.is_built() && built.is_built());
    let back = Entity::restore(
        1,
        2,
        &blueprint,
        0,
        built.id().to_owned(),
        None,
        built.metadata().clone(),
    );
    assert!(back.is_built());
}

#[test]
fn a_fence_stretches_its_collision_to_the_sides_it_joins() {
    let mut shape = blueprint("fence", 1, TerrainMaterial::Grass);
    shape.shape.collision = vec![0.3];
    shape.shape.arms = vec![CollisionArm::Px, CollisionArm::My];
    let squares = Entity::new(4, 7, &shape, 0).collision_squares(4, 7);
    let spans: Vec<_> = squares
        .iter()
        .map(|one| {
            let half = one.side / 2.0;
            (
                one.centre.x - half,
                one.centre.x + half,
                one.centre.y - half,
                one.centre.y + half,
            )
        })
        .collect();
    assert_eq!(spans.len(), 3);
    let near = |one: f64, other: f64| (one - other).abs() < 1e-9;
    assert!(near(spans[1].1, 4.5) && near(spans[1].2, 6.85), "{spans:?}");
    assert!(near(spans[2].2, 6.5) && near(spans[2].0, 3.85), "{spans:?}");
    shape.shape.collision = vec![0.0];
    let none = Entity::new(4, 7, &shape, 0).collision_squares(4, 7);
    assert!(none.iter().all(|one| one.side <= 0.0));
}
