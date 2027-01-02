use super::*;
use crate::entities::{
    EntityAsset, EntityBlueprint, EntityCatalog, EntityLengthAxis, EntityPlacement, EntityShape,
};
use crate::maker::{
    MAKER_BRUSH, MAKER_CONFIG, MakerBrush, MakerStep, MakerStroke, MakerTool, apply_brush,
};
use crate::terrain::flat_chunk;

const CHUNK: ChunkCoord = ChunkCoord { cx: 0, cy: 0 };

fn blueprint(id: &str, length: i32, axis: EntityLengthAxis) -> EntityBlueprint {
    EntityBlueprint {
        npc: None,
        id: id.to_owned(),
        asset: EntityAsset {
            sprite: format!("/assets/{id}.svg"),
            reflection: None,
            color_replacements: None,
            sway: None,
            contact_shadow: None,
            draw_under_player: false,
            fire: false,
            effect: None,
            light: None,
        },
        shape: EntityShape {
            whole_collision: false,
            arms: Vec::new(),
            height: 1,
            length,
            width: 1,
            axis,
            collision: vec![0.5; length as usize],
        },
        placement: EntityPlacement {
            surfaces: vec![TerrainMaterial::Grass; length as usize],
            additional_surfaces: vec![],
            road_access: false,
            excluded_surfaces: vec![],
            by_hand: false,
        },
    }
}

fn maker_world() -> (ChunkManager, Dressing) {
    let catalog = EntityCatalog {
        schema_version: 1,
        entities: vec![
            blueprint("tree", 1, EntityLengthAxis::X),
            blueprint("hotel_x", 2, EntityLengthAxis::X),
            blueprint("hotel_y", 2, EntityLengthAxis::Y),
        ],
    };
    let generator = crate::terrain::terrain_generator(crate::terrain::TerrainConfig::default())
        .expect("the default terrain configuration is valid");
    let mut manager = ChunkManager::new(generator, catalog);
    manager.load_columns(CHUNK, flat_chunk(CHUNK, 0, TerrainMaterial::Grass));
    (manager, Dressing::default())
}

fn cell(x: i32, y: i32) -> WorldCoord {
    WorldCoord { x, y }
}

/// Uses `tool` with the blueprint `blueprint` in hand.
fn stroke(
    world: &mut EditedWorld<'_>,
    tool: MakerTool,
    blueprint: usize,
    at: WorldCoord,
) -> MakerStroke {
    let brush = MakerBrush {
        tool,
        blueprint,
        ..MAKER_BRUSH
    };
    apply_brush(world, &MAKER_CONFIG, &brush, at)
}

#[test]
fn water_that_rises_out_of_the_shore_is_sand() {
    let (mut manager, mut dressing) = maker_world();
    let mut world = EditedWorld {
        manager: &mut manager,
        dressing: &mut dressing,
    };
    let ground = |world: &EditedWorld<'_>| {
        let column = world.column_at(cell(4, 4)).expect("the column is loaded");
        (column.elevation, column.surface)
    };
    stroke(&mut world, MakerTool::Lower, 0, cell(4, 4));
    assert_eq!(ground(&world), (-1, TerrainMaterial::Water));
    stroke(&mut world, MakerTool::Raise, 0, cell(4, 4));
    assert_eq!(ground(&world), (0, TerrainMaterial::Sand));
}

#[test]
fn a_blueprint_goes_up_only_where_it_fits() {
    let (mut manager, mut dressing) = maker_world();
    let mut world = EditedWorld {
        manager: &mut manager,
        dressing: &mut dressing,
    };
    assert_eq!(world.blueprint_count(), 3);
    let mut put = |blueprint, at| stroke(&mut world, MakerTool::Place, blueprint, at);
    assert_eq!(put(2, cell(10, 10)), MakerStroke::Entities);
    assert_eq!(
        put(0, cell(10, 11)),
        MakerStroke::Nothing,
        "the hotel is there"
    );
    assert_eq!(
        put(99, cell(1, 1)),
        MakerStroke::Nothing,
        "there is no such blueprint"
    );
    let placed = manager.entities_chunk(CHUNK).expect("the chunk is loaded");
    assert_eq!(placed.len(), 1);
    assert_eq!(placed[0].type_(), "hotel_y");
}

#[test]
fn a_blueprint_turns_to_its_sibling_on_the_other_axis() {
    let (mut manager, mut dressing) = maker_world();
    let world = EditedWorld {
        manager: &mut manager,
        dressing: &mut dressing,
    };
    assert_eq!(
        [0, 1, 2, 9].map(|index| world.turned(index)),
        [None, Some(2), Some(1), None]
    );
}

#[test]
fn erasing_any_cell_of_an_entity_takes_it_from_the_chunk_it_is_anchored_to() {
    let (mut manager, mut dressing) = maker_world();
    let next = ChunkCoord { cx: 1, cy: 0 };
    manager.load_columns(next, flat_chunk(next, 0, TerrainMaterial::Grass));
    let hotel = Entity::new(31, 3, &manager.catalog().entities[1].clone(), 0);
    assert!(manager.put_entity(hotel));
    let mut world = EditedWorld {
        manager: &mut manager,
        dressing: &mut dressing,
    };
    assert_eq!(world.anchor_at(cell(32, 3)), Some(cell(31, 3)));
    assert_eq!(
        stroke(&mut world, MakerTool::Erase, 0, cell(32, 3)),
        MakerStroke::Entities
    );
    assert_eq!(world.anchor_at(cell(31, 3)), None);
}

#[test]
fn a_step_puts_a_chunk_back_with_its_entities_and_its_dressing() {
    let (mut manager, mut dressing) = maker_world();
    let mut world = EditedWorld {
        manager: &mut manager,
        dressing: &mut dressing,
    };
    stroke(&mut world, MakerTool::Place, 0, cell(10, 10));
    let mut step = MakerStep::new(&world);
    step.keep(&world, cell(10, 10));
    stroke(&mut world, MakerTool::Erase, 0, cell(10, 10));
    stroke(&mut world, MakerTool::Raise, 0, cell(5, 5));
    stroke(&mut world, MakerTool::Tint, 0, cell(5, 5));
    assert_eq!(step.restore(&mut world), [CHUNK]);
    assert_eq!(world.anchor_at(cell(10, 10)), Some(cell(10, 10)));
    assert_eq!(
        world.column_at(cell(5, 5)).map(|column| column.elevation),
        Some(0)
    );
    assert!(world.dressing().is_empty());
}

#[test]
fn a_chunk_that_is_not_loaded_is_neither_kept_nor_put_back() {
    let (mut manager, mut dressing) = maker_world();
    let mut world = EditedWorld {
        manager: &mut manager,
        dressing: &mut dressing,
    };
    let contents = world.contents(CHUNK).expect("the chunk is loaded");
    let far = ChunkCoord { cx: 9, cy: 9 };
    assert!(world.contents(far).is_none());
    assert!(!world.put_back(far, contents));
}
