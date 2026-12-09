//! Where an entity's smoke comes from: the points of `data/emitters.json`, one list per effect.
//! Moving a point, its drift or its draw order is an edit of that file, not of the code.

use std::collections::HashMap;
use std::sync::OnceLock;

use iso::entities::EntityEffect;

use crate::effects::emitters::{VOX_PER_BLOCK, VOX_PER_COLUMN};

/// One place an effect throws smoke from.
#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)]
pub struct EmitPoint {
    /// Voxels from the cell centre (x, y) and the ground (z), in the model's own axes.
    pub at: [f64; 3],
    /// Motes per second from this point.
    pub rate: f64,
    /// How much bigger than a torch's wisp the mote is drawn.
    #[serde(default = "one")]
    pub scale: f64,
    /// Columns of random scatter around the point.
    #[serde(default)]
    pub spread: f64,
    /// Columns per second along x and y, and blocks per second up.
    #[serde(default)]
    pub drift: [f64; 3],
    /// Columns added to the cell centre the mote sorts in depth by: moves it behind (positive)
    /// or in front of (negative) the sprite without moving it.
    #[serde(default)]
    pub sort: [f64; 2],
}

fn one() -> f64 {
    1.0
}

impl EmitPoint {
    /// The point in columns and blocks, as the motes move.
    pub fn anchor(&self) -> (f64, f64, f64) {
        (
            self.at[0] / VOX_PER_COLUMN,
            self.at[1] / VOX_PER_COLUMN,
            self.at[2] / VOX_PER_BLOCK,
        )
    }
}

/// The points of `kind`, if the file lists any.
pub fn points(kind: EntityEffect) -> &'static [EmitPoint] {
    static TABLE: OnceLock<HashMap<String, Vec<EmitPoint>>> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        serde_json::from_str(include_str!("../../data/emitters.json")).expect("emitters.json")
    });
    let name = match kind {
        EntityEffect::Engines => "engines",
        _ => return &[],
    };
    table.get(name).map_or(&[], Vec::as_slice)
}

#[cfg(test)]
#[path = "emit_points.test.rs"]
mod tests;
