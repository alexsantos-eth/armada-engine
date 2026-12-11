//! The entity placement of a discovered chunk, computed off the frame's critical path.

#[cfg(not(target_arch = "wasm32"))]
use std::thread::JoinHandle;

use crate::biomes::field::WorldBiomes;
use crate::entities::{
    Entity, EntityCatalog, PlacementContent, PlacementPass, PlacementResult, PlacementRules,
    wfc::WfcCatalog,
};
use crate::grid::ChunkCoord;
use crate::paths::pave;
use crate::settlements::WorldSettlements;
use crate::terrain::{TerrainColumn, TerrainMaterial, WORLD_SEED};

use super::terrain_world::connect_roads_into;
use crate::entities::decor::place_decor;
use crate::entities::eviction::evict_unsupported;

/// The outcome of one chunk's placement: the columns with any roads materialized, and its entities
/// in column order.
pub(crate) struct PlacementOutcome {
    pub(crate) columns: Vec<TerrainColumn>,
    pub(crate) entities: Vec<Entity>,
}

/// The content one chunk's placement reads: the world's biomes, its wfc weights and the settlement
/// zones that reshape them.
#[derive(Clone)]
pub(crate) struct ChunkContent {
    pub(crate) biomes: Option<WorldBiomes>,
    pub(crate) wfc: Option<WfcCatalog>,
    pub(crate) settlements: Option<WorldSettlements>,
}

/// Grows grass on the bare ground of every column `blocks` marks, so a village block on a dirt
/// patch can still raise its houses; returns how many columns it turfed.
fn turf(columns: &mut [TerrainColumn], blocks: &[bool]) -> usize {
    let mut turfed = 0;
    for (column, &block) in columns.iter_mut().zip(blocks) {
        if block && column.surface == TerrainMaterial::Ground {
            column.surface = TerrainMaterial::Grass;
            turfed += 1;
        }
    }
    turfed
}

/// Freezes the grass of the snowy biomes that lies in one of their lakes, outside the settlements:
/// walkable ice that grows nothing.
fn freeze(columns: &mut [TerrainColumn], biomes: &WorldBiomes, settled: &[bool]) {
    for (column, &built) in columns.iter_mut().zip(settled) {
        if !built
            && column.surface == TerrainMaterial::Grass
            && biomes.frozen(column.coord.x, column.coord.y)
        {
            column.surface = TerrainMaterial::Ice;
        }
    }
}

/// Where a [`PlacementTask`] is.
enum TaskStage {
    /// Nothing done yet: the settlement turf and streets come first.
    Start,
    /// The biome, lot, wfc and greenery passes, a unit at a time.
    Pass(Box<PlacementPass>),
    /// The roads, the eviction of what lost its footing and the decor remain.
    Finish(Box<PlacementResult>),
    Done(Option<PlacementOutcome>),
}

/// One chunk's placement as steps: every step is a bounded unit of work, so a build without
/// threads can run them a few milliseconds per frame. Running them all is the same placement.
pub(crate) struct PlacementTask {
    columns: Vec<TerrainColumn>,
    catalog: EntityCatalog,
    content: ChunkContent,
    stage: TaskStage,
}

impl PlacementTask {
    pub(crate) fn new(
        columns: Vec<TerrainColumn>,
        catalog: EntityCatalog,
        content: ChunkContent,
    ) -> Self {
        Self {
            columns,
            catalog,
            content,
            stage: TaskStage::Start,
        }
    }

    fn placement_content(content: &ChunkContent) -> PlacementContent<'_> {
        PlacementContent {
            biomes: content.biomes.as_ref(),
            wfc: content.wfc.as_ref(),
            settlements: content.settlements.as_ref(),
            seed: WORLD_SEED,
        }
    }

    pub(crate) fn is_done(&self) -> bool {
        matches!(self.stage, TaskStage::Done(_))
    }

    /// Does the next unit of work; returns whether the task is done.
    pub(crate) fn step(&mut self) -> bool {
        let stage = std::mem::replace(&mut self.stage, TaskStage::Done(None));
        self.stage = match stage {
            TaskStage::Start => {
                if let Some(biomes) = self.content.biomes.as_ref() {
                    let coords: Vec<_> = self.columns.iter().map(|column| column.coord).collect();
                    let settled = match self.content.settlements.as_ref() {
                        Some(settlements) => settlements
                            .zones_over(&coords)
                            .iter()
                            .map(Option::is_some)
                            .collect(),
                        None => vec![false; coords.len()],
                    };
                    freeze(&mut self.columns, biomes, &settled);
                }
                if let Some(settlements) = self.content.settlements.as_ref() {
                    let coords: Vec<_> = self.columns.iter().map(|column| column.coord).collect();
                    let _ = turf(&mut self.columns, &settlements.blocks_over(&coords));
                    let roads = settlements.roads_over(&coords);
                    let streets: Vec<bool> = settlements
                        .streets_over(&coords)
                        .into_iter()
                        .zip(roads)
                        .zip(&self.columns)
                        .map(|((street, road), column)| {
                            // The roads between sites skip the small dirt patches: they stop at one
                            // edge and pick up at the other.
                            street || (road && column.surface != TerrainMaterial::Ground)
                        })
                        .collect();
                    let widenings = crate::paths::level_widenings(
                        &self.columns,
                        &streets,
                        &settlements.widenings_over(&coords),
                    );
                    let streets: Vec<bool> = streets
                        .into_iter()
                        .zip(widenings)
                        .map(|(street, widening)| street || widening)
                        .collect();
                    let _ = pave(&mut self.columns, &streets);
                }
                let content = Self::placement_content(&self.content);
                TaskStage::Pass(Box::new(PlacementPass::new(&self.columns, content)))
            }
            TaskStage::Pass(mut pass) => {
                let content = Self::placement_content(&self.content);
                if pass.advance(
                    &self.columns,
                    &self.catalog,
                    PlacementRules::default(),
                    content,
                ) {
                    TaskStage::Finish(Box::new(pass.finish()))
                } else {
                    TaskStage::Pass(pass)
                }
            }
            TaskStage::Finish(result) => {
                let PlacementResult {
                    mut entities,
                    mut index,
                } = *result;
                let _ = connect_roads_into(&mut self.columns, &entities);
                let _ = evict_unsupported(&self.columns, &mut entities, &mut index);
                entities.append(&mut place_decor(&self.columns, &self.catalog, &mut index));
                TaskStage::Done(Some(PlacementOutcome {
                    columns: std::mem::take(&mut self.columns),
                    entities,
                }))
            }
            done @ TaskStage::Done(_) => done,
        };
        self.is_done()
    }

    /// Steps until `out_of_time` says to stop (after at least one step) or the task is done.
    pub(crate) fn run(&mut self, out_of_time: &mut dyn FnMut() -> bool) -> bool {
        loop {
            if self.step() {
                return true;
            }
            if out_of_time() {
                return false;
            }
        }
    }

    fn take(&mut self) -> Option<PlacementOutcome> {
        match std::mem::replace(&mut self.stage, TaskStage::Done(None)) {
            TaskStage::Done(outcome) => outcome,
            other => {
                self.stage = other;
                None
            }
        }
    }
}

/// Places a chunk start to finish, inline.
#[cfg(not(target_arch = "wasm32"))]
fn place(
    columns: Vec<TerrainColumn>,
    catalog: EntityCatalog,
    content: ChunkContent,
) -> PlacementOutcome {
    let mut task = PlacementTask::new(columns, catalog, content);
    while !task.step() {}
    task.take()
        .expect("a finished placement task holds its outcome")
}

/// One chunk's placement, listed from spawn until it is applied or dropped.
pub(crate) struct PlacementJob {
    pub(crate) coord: ChunkCoord,
    state: State,
}

enum State {
    /// Steps run on the frame's own thread, for the builds and platforms without threads.
    Stepped(Box<PlacementTask>),
    #[cfg(not(target_arch = "wasm32"))]
    Thread(JoinHandle<PlacementOutcome>),
    /// Placeholder taken by [`PlacementJob::take_outcome`], which never leaves it behind.
    Taken,
}

impl PlacementJob {
    /// Spawns the placement of `columns` on a thread; on `wasm32` it is computed inline instead.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn spawn(
        coord: ChunkCoord,
        columns: Vec<TerrainColumn>,
        catalog: EntityCatalog,
        content: ChunkContent,
    ) -> Self {
        let handle = std::thread::spawn(move || place(columns, catalog, content));
        Self {
            coord,
            state: State::Thread(handle),
        }
    }

    /// Lines the placement up as steps, for the builds and platforms without threads; nothing runs
    /// until [`PlacementJob::advance`] or a wait.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn spawn(
        coord: ChunkCoord,
        columns: Vec<TerrainColumn>,
        catalog: EntityCatalog,
        content: ChunkContent,
    ) -> Self {
        Self::stepped(coord, columns, catalog, content)
    }

    /// A job whose steps run on the caller's thread.
    pub(crate) fn stepped(
        coord: ChunkCoord,
        columns: Vec<TerrainColumn>,
        catalog: EntityCatalog,
        content: ChunkContent,
    ) -> Self {
        Self {
            coord,
            state: State::Stepped(Box::new(PlacementTask::new(columns, catalog, content))),
        }
    }

    /// Runs a stepped job until `out_of_time` says stop (after at least one step); threads need
    /// nothing. Returns whether the outcome is ready.
    pub(crate) fn advance(&mut self, out_of_time: &mut dyn FnMut() -> bool) -> bool {
        match &mut self.state {
            State::Stepped(task) => task.run(out_of_time),
            _ => self.is_finished(),
        }
    }

    /// Whether the outcome is ready, inline or not.
    pub(crate) fn is_finished(&self) -> bool {
        match &self.state {
            State::Stepped(task) => task.is_done(),
            #[cfg(not(target_arch = "wasm32"))]
            State::Thread(handle) => handle.is_finished(),
            State::Taken => true,
        }
    }

    /// Takes the outcome if it is ready, waiting for threads when `wait` is set.
    pub(crate) fn take_outcome(&mut self, wait: bool) -> Option<PlacementOutcome> {
        let state = std::mem::replace(&mut self.state, State::Taken);
        match state {
            State::Stepped(mut task) => {
                if wait {
                    while !task.step() {}
                }
                let outcome = task.take();
                if outcome.is_none() {
                    self.state = State::Stepped(task);
                }
                outcome
            }
            #[cfg(not(target_arch = "wasm32"))]
            State::Thread(handle) => {
                if !wait && !handle.is_finished() {
                    self.state = State::Thread(handle);
                    return None;
                }
                match handle.join() {
                    Ok(outcome) => Some(outcome),
                    Err(_) => {
                        eprintln!(
                            "placement job panicked; the chunk keeps its terrain and grows no entities"
                        );
                        None
                    }
                }
            }
            State::Taken => None,
        }
    }
}

#[cfg(test)]
#[path = "placement_job.test.rs"]
mod tests;
