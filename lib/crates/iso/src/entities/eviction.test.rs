use super::*;
use crate::entities::blueprint::{
    EntityAsset, EntityBlueprint, EntityLengthAxis, EntityPlacement, EntityShape,
};
use crate::grid::WorldCoord;
use crate::terrain::TerrainMaterial;

fn column(x: i32, surface: TerrainMaterial) -> TerrainColumn {
    TerrainColumn {
        coord: WorldCoord { x, y: 0 },
        elevation: 1,
        surface,
        walkable: true,
    }
}

fn plant(length: i32) -> EntityBlueprint {
    EntityBlueprint {
        npc: None,
        id: "plant".to_owned(),
        asset: EntityAsset {
            sprite: "/assets/plant/block.png".to_owned(),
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
            axis: EntityLengthAxis::X,
            collision: vec![0.0; length as usize],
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

fn stand(blueprint: &EntityBlueprint, x: i32, placed: &mut SpatialIndex<Entity>) -> Entity {
    let entity = Entity::new(x, 0, blueprint, 1);
    let footprint = get_entity_footprint_for(&entity);
    placed.insert(entity.clone(), &footprint).unwrap();
    entity
}

#[test]
fn removes_what_stands_on_stairs_and_keeps_the_rest() {
    let columns = [
        column(0, TerrainMaterial::Grass),
        column(1, TerrainMaterial::Stairs),
        column(2, TerrainMaterial::Path),
    ];
    let blueprint = plant(1);
    let mut placed = SpatialIndex::new();
    let mut entities: Vec<Entity> = (0..3).map(|x| stand(&blueprint, x, &mut placed)).collect();
    assert_eq!(evict_unsupported(&columns, &mut entities, &mut placed), 1);
    let xs: Vec<i32> = entities.iter().map(Entity::x).collect();
    assert_eq!(xs, vec![0, 2]);
    assert!(!placed.is_occupied(WorldCoord { x: 1, y: 0 }));
    assert!(placed.is_occupied(WorldCoord { x: 0, y: 0 }));
}

#[test]
fn a_footprint_touching_stairs_anywhere_is_removed() {
    let columns = [
        column(0, TerrainMaterial::Grass),
        column(1, TerrainMaterial::Stairs),
    ];
    let blueprint = plant(2);
    let mut placed = SpatialIndex::new();
    let mut entities = vec![stand(&blueprint, 0, &mut placed)];
    assert_eq!(evict_unsupported(&columns, &mut entities, &mut placed), 1);
    assert!(entities.is_empty());
    assert!(!placed.is_occupied(WorldCoord { x: 0, y: 0 }));
}

#[test]
fn leaves_everything_when_no_stairs_were_laid() {
    let columns = [column(0, TerrainMaterial::Grass)];
    let blueprint = plant(1);
    let mut placed = SpatialIndex::new();
    let mut entities = vec![stand(&blueprint, 0, &mut placed)];
    assert_eq!(evict_unsupported(&columns, &mut entities, &mut placed), 0);
    assert_eq!(entities.len(), 1);
}
