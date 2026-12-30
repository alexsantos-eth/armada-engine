use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use iso::player::physics::{PlayerGround, PlayerObstacle};
use iso::terrain::{TerrainColumn, TerrainMaterial};
use iso::water::ShoreField;
use iso::world::ChunkManager;

use crate::water::reflection_view::WaterCell;

/// Wraps a `ChunkManager` so it satisfies `PlayerGround` for locomotion.
pub(crate) struct ChunkGround<'a> {
    pub(crate) manager: &'a ChunkManager,
}

impl PlayerGround for ChunkGround<'_> {
    fn column_at(&self, x: i32, y: i32) -> Option<TerrainColumn> {
        self.manager.column_at(x, y)
    }
    fn occupancy_at(&self, x: i32, y: i32) -> Vec<PlayerObstacle> {
        let coord = iso::grid::to_chunk_coord(iso::grid::WorldCoord { x, y });
        let Some(entities) = self.manager.entities_chunk(coord) else {
            return Vec::new();
        };
        entities
            .iter()
            .filter(|entity| {
                iso::entities::get_entity_footprint_for(entity)
                    .contains(&iso::grid::WorldCoord { x, y })
            })
            .flat_map(|entity| {
                entity
                    .collision_squares(x, y)
                    .into_iter()
                    .map(|square| PlayerObstacle {
                        walkable: entity.walkable(),
                        height: Some(entity.height() as f64),
                        elevation: Some(entity.elevation() as f64),
                        collision_at: Some(square.side),
                        centre: Some(square.centre),
                    })
            })
            .collect()
    }
    fn chunk_has(&self, coord: iso::grid::ChunkCoord) -> bool {
        self.manager.is_discovered(coord)
    }
}

/// Which columns lie in a village, resolved a whole chunk at a time.
pub(crate) struct VillageMap<'a> {
    settlements: Option<&'a iso::settlements::WorldSettlements>,
    /// The columns of every chunk asked about so far, by local index.
    chunks: RefCell<HashMap<iso::grid::ChunkCoord, Vec<bool>>>,
}

impl<'a> VillageMap<'a> {
    /// The map of `settlements`, with no chunk resolved yet.
    pub(crate) fn new(settlements: Option<&'a iso::settlements::WorldSettlements>) -> Self {
        Self {
            settlements,
            chunks: RefCell::default(),
        }
    }

    /// Whether column `(x, y)` is inside a village.
    pub(crate) fn holds(&self, x: i32, y: i32) -> bool {
        let Some(settlements) = self.settlements else {
            return false;
        };
        let cell = iso::grid::WorldCoord { x, y };
        let (chunk, local) = (
            iso::grid::to_chunk_coord(cell),
            iso::grid::to_local_coord(cell),
        );
        self.chunks
            .borrow_mut()
            .entry(chunk)
            .or_insert_with(|| {
                let columns = iso::grid::CHUNK_SIZE;
                let coords: Vec<iso::grid::WorldCoord> = (0..columns)
                    .flat_map(|lx| (0..columns).map(move |ly| iso::grid::LocalCoord { lx, ly }))
                    .map(|local| iso::grid::to_world_coord(chunk, local))
                    .collect();
                settlements
                    .zones_over(&coords)
                    .iter()
                    .map(Option::is_some)
                    .collect()
            })
            .get((local.lx * iso::grid::CHUNK_SIZE + local.ly) as usize)
            .copied()
            .unwrap_or(false)
    }
}

/// How wide a body has to be, as a share of its cell, to stand in a raider's way.
const RAIDER_BLOCK: f64 = 0.45;

impl iso::combat::ArenaGround for ChunkGround<'_> {
    fn column_under(&self, x: i32, y: i32) -> Option<TerrainColumn> {
        self.column_at(x, y)
    }

    fn bodies_on(&self, x: i32, y: i32) -> Vec<PlayerObstacle> {
        self.occupancy_at(x, y)
    }

    fn level_at(&self, x: i32, y: i32) -> Option<i32> {
        self.manager
            .column_at(x, y)
            .filter(|column| column.surface != TerrainMaterial::Water)
            .map(|column| column.elevation)
    }

    fn solids_around(
        &self,
        centre: iso::grid::WorldCoord,
        radius: i32,
    ) -> Vec<iso::grid::WorldCoord> {
        let area = iso::grid::WorldRect {
            min_x: centre.x - radius,
            min_y: centre.y - radius,
            max_x: centre.x + radius,
            max_y: centre.y + radius,
        };
        iso::grid::chunks_in_rect(area)
            .into_iter()
            .filter_map(|coord| self.manager.entities_chunk(coord))
            .flatten()
            .filter(|entity| !entity.walkable())
            .flat_map(|entity| {
                iso::entities::get_entity_footprint_for(entity)
                    .into_iter()
                    .filter(|cell| entity.collision_at(cell.x, cell.y) >= RAIDER_BLOCK)
            })
            .collect()
    }
}

/// The water of a column, or `None` where there is none.
fn water_cell_of(column: Option<TerrainColumn>) -> Option<WaterCell> {
    let column = column?;
    if column.surface != TerrainMaterial::Water {
        return None;
    }
    Some(WaterCell {
        level: f64::from(column.elevation),
        elevation: f64::from(column.elevation),
        shore: [iso::water::SHORE_REACH; 4],
    })
}

/// What the visible chunks held when a [`WaterField`] was built from them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct WaterStamp {
    revision: u64,
    chunks: Vec<(iso::grid::ChunkCoord, usize, usize, usize, usize)>,
}

impl WaterStamp {
    /// The stamp of the chunks in `shown`.
    pub(crate) fn of(manager: &ChunkManager, shown: &[iso::grid::ChunkCoord]) -> Self {
        let chunks = shown
            .iter()
            .filter(|coord| manager.is_visible(**coord))
            .map(|coord| {
                let terrain = manager.terrain_chunk(*coord).unwrap_or(&[]);
                let entities = manager.entities_chunk(*coord).unwrap_or(&[]);
                (
                    *coord,
                    terrain.as_ptr() as usize,
                    terrain.len(),
                    entities.as_ptr() as usize,
                    entities.len(),
                )
            })
            .collect();
        Self {
            revision: manager.revision(),
            chunks,
        }
    }
}

/// The water of every cell drawn this frame, by absolute cell: what the reflections.
pub(crate) struct WaterField {
    cells: HashMap<(i32, i32), WaterCell>,
}

impl WaterField {
    /// The water among `chunks`, the columns of every chunk on screen.
    pub(crate) fn from_chunks<'a>(
        chunks: impl Iterator<Item = &'a [TerrainColumn]>,
        obstacles: impl IntoIterator<Item = (i32, i32)>,
    ) -> Self {
        let mut cells = HashMap::new();
        let mut shown = HashSet::new();
        let mut bounds: Option<((i32, i32), (i32, i32))> = None;
        for columns in chunks {
            if let Some(first) = columns.first() {
                shown.insert(iso::grid::to_chunk_coord(first.coord));
            }
            for column in columns {
                let at = (column.coord.x, column.coord.y);
                bounds = Some(bounds.map_or((at, at), |(min, max)| {
                    (
                        (min.0.min(at.0), min.1.min(at.1)),
                        (max.0.max(at.0), max.1.max(at.1)),
                    )
                }));
                if let Some(cell) = water_cell_of(Some(*column)) {
                    cells.insert(at, cell);
                }
            }
        }
        if let Some((min, max)) = bounds.filter(|_| !cells.is_empty()) {
            let blocked: HashSet<(i32, i32)> = obstacles
                .into_iter()
                .filter(|at| cells.contains_key(at))
                .collect();
            let is_land = |x: i32, y: i32| {
                blocked.contains(&(x, y))
                    || (!cells.contains_key(&(x, y))
                        && shown
                            .contains(&iso::grid::to_chunk_coord(iso::grid::WorldCoord { x, y })))
            };
            let shore = ShoreField::new(min, max, |x, y| !is_land(x, y));
            let corners: Vec<((i32, i32), [f32; 4])> = cells
                .keys()
                .map(|&(x, y)| ((x, y), shore.corners(x, y)))
                .collect();
            for (at, shore) in corners {
                if let Some(cell) = cells.get_mut(&at) {
                    cell.shore = shore;
                }
            }
        }
        Self { cells }
    }

    /// The water at `(x, y)`, or `None` when that cell is dry or off screen.
    pub(crate) fn at(&self, x: i32, y: i32) -> Option<WaterCell> {
        self.cells.get(&(x, y)).copied()
    }

    /// Whether the frame shows any water at all.
    pub(crate) fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }
}

#[cfg(test)]
#[path = "ground.test.rs"]
mod tests;
