use iso_engine_core::biomes::{PatchConfig, Patches, WorldBiomes as Regions};

use super::catalog::{Biome, BiomeCatalog};

/// The frozen lakes of a snowy biome: small ones, a few per region.
pub const LAKES: PatchConfig = PatchConfig::DEFAULT;
/// Label for the field the frozen lakes are cut from.
const LAKE_LABEL: &str = "biomes-ice-lakes";

/// The biomes of a world: where each one is, what its groves grow in it and its frozen lakes.
#[derive(Clone, Debug)]
pub struct WorldBiomes {
    regions: Regions<Biome>,
    lakes: Patches,
}

impl WorldBiomes {
    /// Builds the regions and groves for `catalog`, already validated, in the world of `seed`.
    pub fn new(seed: u64, catalog: &BiomeCatalog) -> Self {
        Self {
            regions: Regions::new(seed, catalog.biomes.clone())
                .expect("a parsed catalogue makes a world"),
            lakes: Patches::new(seed, LAKE_LABEL, LAKES),
        }
    }

    /// The biome covering column `(x, y)`.
    pub fn biome(&self, x: i32, y: i32) -> &Biome {
        self.regions.biome(x, y)
    }

    /// Whether column `(x, y)` lies in a frozen lake: a snowy biome, inside one of its lakes.
    pub fn frozen(&self, x: i32, y: i32) -> bool {
        self.biome(x, y).snowy && self.lakes.covers(x, y)
    }

    /// The biomes of the catalogue, in catalogue order; tint slot sets are indexed the same.
    pub fn biomes(&self) -> &[Biome] {
        self.regions.biomes()
    }

    /// The index into the catalogue of the biome covering column `(x, y)`.
    pub fn biome_index(&self, x: i32, y: i32) -> usize {
        self.regions.biome_index(x, y)
    }

    /// The species index the column's biome grows there, or `None` for open ground.
    pub fn formation(&self, x: i32, y: i32) -> Option<usize> {
        self.regions.formation(x, y)
    }

    /// Every `(biome index, species index)` pair naming `blueprint` as an eligible species.
    pub fn species_of(&self, blueprint: &str) -> Vec<(usize, usize)> {
        self.regions.species_of(blueprint)
    }
}

#[cfg(test)]
#[path = "field.test.rs"]
mod tests;
