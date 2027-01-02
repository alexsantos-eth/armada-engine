use iso_engine_core::maker::{Dressing, EditableWorld, turned_id};
use iso_engine_core::world::{PlacedChunk, WorldEntity};

use crate::entities::{Entity, placement_by_hand};
use crate::grid::{ChunkCoord, WorldCoord, chunks_around, to_chunk_coord};
use crate::terrain::{TerrainColumn, TerrainMaterial};
use crate::world::ChunkManager;

/// The world and its dressing, as an editor changes them.
pub struct EditedWorld<'a> {
    /// The chunks.
    pub manager: &'a mut ChunkManager,
    /// The colours and the tops chosen by hand.
    pub dressing: &'a mut Dressing,
}

impl EditableWorld for EditedWorld<'_> {
    type Material = TerrainMaterial;
    type Entity = Entity;

    fn chunk_of(&self, cell: WorldCoord) -> ChunkCoord {
        to_chunk_coord(cell)
    }

    fn column_at(&self, cell: WorldCoord) -> Option<TerrainColumn> {
        self.manager.column_at(cell.x, cell.y)
    }

    fn edit_column(&mut self, cell: WorldCoord, elevation: i32, surface: TerrainMaterial) -> bool {
        self.manager.edit_column(cell, elevation, surface).is_ok()
    }

    fn blueprint_count(&self) -> usize {
        self.manager.catalog().entities.len()
    }

    fn turned(&self, blueprint: usize) -> Option<usize> {
        let blueprints = &self.manager.catalog().entities;
        let twin = turned_id(&blueprints.get(blueprint)?.id)?;
        blueprints.iter().position(|other| other.id == twin)
    }

    fn place(&mut self, blueprint: usize, cell: WorldCoord) -> bool {
        let chunk = to_chunk_coord(cell);
        let placed = self
            .manager
            .catalog()
            .entities
            .get(blueprint)
            .and_then(|blueprint| {
                let columns = self.manager.terrain_chunk(chunk)?;
                let standing = self.manager.entities_chunk(chunk).unwrap_or_default();
                let placement = placement_by_hand(cell, blueprint, columns, standing)?;
                let WorldCoord { x, y } = placement.anchor;
                Some(Entity::new(x, y, blueprint, placement.elevation))
            });
        placed.is_some_and(|entity| self.manager.put_entity(entity))
    }

    fn anchor_at(&self, cell: WorldCoord) -> Option<WorldCoord> {
        let near = chunks_around(to_chunk_coord(cell), 1);
        near.into_iter()
            .filter_map(|chunk| self.manager.entities_chunk(chunk))
            .flatten()
            .find(|entity| entity.covers(cell))
            .map(WorldEntity::cell)
    }

    fn erase(&mut self, anchor: WorldCoord) -> bool {
        self.manager.remove_entity_at(anchor.x, anchor.y).is_some()
    }

    fn dressing(&self) -> &Dressing {
        self.dressing
    }

    fn dressing_mut(&mut self) -> &mut Dressing {
        self.dressing
    }

    fn contents(&self, chunk: ChunkCoord) -> Option<PlacedChunk<Entity, TerrainMaterial>> {
        Some(PlacedChunk {
            columns: self.manager.terrain_chunk(chunk)?.to_vec(),
            entities: self.manager.entities_chunk(chunk)?.to_vec(),
        })
    }

    fn put_back(
        &mut self,
        chunk: ChunkCoord,
        contents: PlacedChunk<Entity, TerrainMaterial>,
    ) -> bool {
        if !self.manager.is_discovered(chunk) {
            return false;
        }
        self.manager.load_columns(chunk, contents.columns);
        self.manager.set_entities(chunk, contents.entities)
    }
}

#[cfg(test)]
#[path = "world.test.rs"]
mod tests;
