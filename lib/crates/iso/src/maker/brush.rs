use iso_engine_core::maker::{self as engine, MakerConfig};

use crate::entities::Entity;
use crate::terrain::TerrainMaterial;

/// The tool in hand and what it works with.
pub type MakerBrush = engine::MakerBrush<TerrainMaterial>;

/// Someone editing the world of Armada.
pub type MakerEditor = engine::MakerEditor<Entity, TerrainMaterial>;

/// How some chunks were before they were changed.
pub type MakerStep = engine::MakerStep<Entity, TerrainMaterial>;

/// The limits of a stroke, and what the ground turns into at the shore.
pub const MAKER_CONFIG: MakerConfig<TerrainMaterial> =
    MakerConfig::new(TerrainMaterial::Water, TerrainMaterial::Sand);

/// The brush an editor starts with.
pub const MAKER_BRUSH: MakerBrush = MakerBrush::new(TerrainMaterial::Grass);

/// The surfaces a stroke can paint, in the order the panel lists them.
pub const MAKER_SURFACES: [TerrainMaterial; 6] = [
    TerrainMaterial::Grass,
    TerrainMaterial::Sand,
    TerrainMaterial::Ground,
    TerrainMaterial::Path,
    TerrainMaterial::Stairs,
    TerrainMaterial::Water,
];

#[cfg(test)]
#[path = "brush.test.rs"]
mod tests;
