mod phases;

pub use iso_engine_core::lighting::*;
pub use phases::*;

/// One exposed side of a block of the land.
pub type TerrainFace = iso_engine_core::lighting::TerrainFace<crate::terrain::TerrainMaterial>;
