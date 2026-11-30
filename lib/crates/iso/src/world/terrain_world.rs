//! Discovered terrain remains owned by the world when a chunk leaves the view.

use std::collections::{HashMap, HashSet};

use crate::entities::{Entity, get_entity_footprint_for};
use crate::grid::{CHUNK_SIZE, ChunkCoord, WorldCoord, to_chunk_coord, to_local_coord};
use crate::paths::{PATH_STEPS, RoadConnector, connect_roads};
use crate::terrain::{TerrainColumn, TerrainGenerator, TerrainMaterial};

/// An edit can only change a column that has already been materialized.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditError {
    Undiscovered(ChunkCoord),
    InvalidSurface,
}

/// Owns discovered terrain independently from the set currently shown by a client.
pub struct TerrainWorld {
    generator: TerrainGenerator,
    discovered: HashMap<ChunkCoord, Vec<TerrainColumn>>,
    visible: HashSet<ChunkCoord>,
}

impl TerrainWorld {
    pub fn new(generator: TerrainGenerator) -> Self {
        Self {
            generator,
            discovered: HashMap::new(),
            visible: HashSet::new(),
        }
    }

    /// Injects a previously saved chunk's terrain, bypassing generation. Used when restoring
    /// a save. Returns true only when the chunk was not already discovered.
    ///
    /// Saved terrain always wins over generated terrain: a chunk the generator already
    /// materialized is replaced, because the save holds the player's edits and the generator
    /// does not. Keeping the generated copy would silently discard those edits.
    pub fn load_chunk(&mut self, coord: ChunkCoord, columns: Vec<TerrainColumn>) -> bool {
        let newly_discovered = self.discovered.insert(coord, columns).is_none();
        self.visible.insert(coord);
        newly_discovered
    }

    /// Drops a chunk's terrain from memory, so a long session does not grow without bound.
    pub fn unload_chunk(&mut self, coord: ChunkCoord) -> Option<Vec<TerrainColumn>> {
        self.visible.remove(&coord);
        self.discovered.remove(&coord)
    }

    /// Materializes a chunk at most once, without showing it. Returns true only for first
    /// discovery.
    ///
    /// This is what chunks loaded ahead of the camera use: their terrain exists so the edges of
    /// shown chunks resolve, but they cost nothing to draw until they are shown.
    pub fn discover_chunk(&mut self, coord: ChunkCoord) -> bool {
        if self.discovered.contains_key(&coord) {
            return false;
        }
        self.discovered
            .insert(coord, self.generator.generate_chunk(coord));
        true
    }

    /// Materializes a chunk at most once and shows it. Returns true only for first discovery.
    pub fn show_chunk(&mut self, coord: ChunkCoord) -> bool {
        let newly_discovered = self.discover_chunk(coord);
        self.visible.insert(coord);
        newly_discovered
    }

    /// Removes presentation visibility without discarding discovered terrain.
    pub fn hide_chunk(&mut self, coord: ChunkCoord) {
        self.visible.remove(&coord);
    }

    pub fn chunk(&self, coord: ChunkCoord) -> Option<&[TerrainColumn]> {
        self.discovered.get(&coord).map(Vec::as_slice)
    }

    pub fn column_at(&self, coord: WorldCoord) -> Option<&TerrainColumn> {
        let local = to_local_coord(coord);
        let index = (local.lx * CHUNK_SIZE + local.ly) as usize;
        self.discovered
            .get(&to_chunk_coord(coord))
            .and_then(|chunk| chunk.get(index))
    }

    /// Whether a chunk has been discovered (materialized at least once).
    pub fn is_discovered(&self, coord: ChunkCoord) -> bool {
        self.discovered.contains_key(&coord)
    }

    /// Whether a chunk is currently visible.
    pub fn is_visible(&self, coord: ChunkCoord) -> bool {
        self.visible.contains(&coord)
    }

    /// Edits a discovered column; passability follows its surface material.
    pub fn edit_column(
        &mut self,
        coord: WorldCoord,
        elevation: i32,
        surface: TerrainMaterial,
    ) -> Result<(), EditError> {
        if (surface == TerrainMaterial::Water) != (elevation < 0) {
            return Err(EditError::InvalidSurface);
        }
        let chunk_coord = to_chunk_coord(coord);
        let chunk = self
            .discovered
            .get_mut(&chunk_coord)
            .ok_or(EditError::Undiscovered(chunk_coord))?;
        let local = to_local_coord(coord);
        let index = (local.lx * CHUNK_SIZE + local.ly) as usize;
        chunk[index] = TerrainColumn {
            coord,
            elevation,
            surface,
            walkable: surface != TerrainMaterial::Water,
        };
        Ok(())
    }

    pub fn connect_roads(&mut self, coord: ChunkCoord, entities: &[Entity]) -> usize {
        let Some(columns) = self.discovered.get_mut(&coord) else {
            return 0;
        };
        connect_roads_into(columns, entities)
    }

    /// Replaces the columns of a discovered chunk, keeping visibility; the placement thread calls
    /// this to swap in its columns once it has materialized the roads.
    pub(crate) fn replace_columns(
        &mut self,
        coord: ChunkCoord,
        columns: Vec<TerrainColumn>,
    ) -> bool {
        match self.discovered.entry(coord) {
            std::collections::hash_map::Entry::Occupied(mut entry) => {
                entry.insert(columns);
                true
            }
            std::collections::hash_map::Entry::Vacant(_) => false,
        }
    }

    pub fn discovered_count(&self) -> usize {
        self.discovered.len()
    }

    pub fn visible_count(&self) -> usize {
        self.visible.len()
    }

    /// Visible chunk coordinates in a stable order, regardless of discovery order.
    pub fn visible_chunks(&self) -> Vec<ChunkCoord> {
        let mut chunks: Vec<_> = self.visible.iter().copied().collect();
        chunks.sort_by_key(|coord| (coord.cx, coord.cy));
        chunks
    }

    /// All discovered chunk coordinates in a stable order.
    pub fn discovered_chunks(&self) -> Vec<ChunkCoord> {
        let mut chunks: Vec<_> = self.discovered.keys().copied().collect();
        chunks.sort_by_key(|coord| (coord.cx, coord.cy));
        chunks
    }

    /// Discovered chunks in no particular order, for callers that only scan them.
    pub fn discovered_chunks_unordered(&self) -> impl Iterator<Item = ChunkCoord> + '_ {
        self.discovered.keys().copied()
    }
}

/// Materializes road blocks for every road-enabled entity in `columns`, the same material chunks
/// see after [`TerrainWorld::connect_roads`]: entries in the libraries around each footprint,
/// joined into a stable tree that avoids water and occupied footprints. A zero-collision
/// footprint (the small decor) never blocks the road: the carve goes through and the prop
/// stays standing on the path it lands on.
pub(crate) fn connect_roads_into(columns: &mut [TerrainColumn], entities: &[Entity]) -> usize {
    let occupied: Vec<_> = entities
        .iter()
        .flat_map(|entity| {
            get_entity_footprint_for(entity)
                .into_iter()
                .filter(move |&cell| entity.collision_at(cell.x, cell.y) > 0.0)
        })
        .collect();
    let connectors: Vec<_> = entities
        .iter()
        .filter(|entity| entity.road_access())
        .map(|entity| {
            let footprint = get_entity_footprint_for(entity);
            let access = footprint.iter().flat_map(|cell| {
                PATH_STEPS.into_iter().map(move |step| WorldCoord {
                    x: cell.x.saturating_add(step.x),
                    y: cell.y.saturating_add(step.y),
                })
            });
            RoadConnector::new(
                WorldCoord {
                    x: entity.x(),
                    y: entity.y(),
                },
                access,
            )
        })
        .collect();
    connect_roads(columns, &connectors, &occupied)
}

#[cfg(test)]
#[path = "terrain_world.test.rs"]
mod tests;
