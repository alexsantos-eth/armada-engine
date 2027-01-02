use iso_engine_core::testbed::{ReportEntity, ReportPlayer};
use serde::Serialize;

use crate::grid::ChunkCoord;
use crate::terrain::TerrainColumn;
use crate::world::ChunkManager;

/// Where a flight through space ended.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ReportSpace {
    /// The star system, by number from zero.
    pub system: u32,
    pub ship: [f32; 3],
    pub hull: u8,
    /// The verb the action button offered, if it offered one.
    pub prompt: Option<String>,
    /// Seconds since the flight began.
    pub time: f64,
}

/// What a report says about an edit that changed nothing.
pub fn refusal_note(at: [i32; 2], column: Option<TerrainColumn>, standing: Option<&str>) -> String {
    let [x, y] = at;
    let cell = match column {
        Some(column) => format!(
            "the cell is {:?} at elevation {}",
            column.surface, column.elevation
        ),
        None => "the cell is outside the loaded world".to_owned(),
    };
    let occupied = match standing {
        Some(blueprint) => format!(", and {blueprint} already stands on it"),
        None => String::new(),
    };
    format!("an edit on [{x}, {y}] changed nothing: {cell}{occupied}")
}

/// The player's own line of the report.
pub fn player_of(x: f64, y: f64, elevation: f64) -> ReportPlayer {
    ReportPlayer {
        x,
        y,
        elevation,
        cell: [x.floor() as i32, y.floor() as i32],
    }
}

/// What stands in `chunks`, sorted by cell so two runs of the same scene answer the same way.
pub fn entities_in(manager: &ChunkManager, chunks: &[ChunkCoord]) -> Vec<ReportEntity> {
    let mut standing: Vec<ReportEntity> = chunks
        .iter()
        .filter_map(|coord| manager.entities_chunk(*coord))
        .flatten()
        .map(|entity| ReportEntity {
            blueprint: entity.type_().to_owned(),
            cell: [entity.x(), entity.y()],
            elevation: entity.elevation(),
        })
        .collect();
    standing.sort();
    standing.dedup();
    standing
}

#[cfg(test)]
#[path = "report.test.rs"]
mod tests;
