use std::collections::HashMap;

use iso_engine_core::debris::{DebrisConfig, EntityParts, ModelUnits, PartsError};

use crate::drops::{DropPiece, inked_sprite, model_to_grid_pair};

/// How the entities of the game come apart and go together: the engine's own values.
pub const DEBRIS: DebrisConfig = DebrisConfig::DEFAULT;

/// The voxels of the asset pipeline: 128 per tile and 85 per block.
pub const MODEL: ModelUnits = ModelUnits::DEFAULT;

/// The parts of every entity that can be blown apart, found by their sprite.
#[derive(Clone, Debug, Default)]
pub struct PartsCatalog {
    entities: HashMap<String, EntityParts>,
    looks: HashMap<String, DropPiece>,
}

/// The key a sprite is found by: its path without the `/assets/` in front or the extension behind.
pub fn parts_key(sprite: &str) -> &str {
    let path = sprite.strip_prefix("/assets/").unwrap_or(sprite);
    path.rsplit_once('.').map_or(path, |(stem, _)| stem)
}

/// Reads `content/json/entity-parts.json`.
pub fn parse_parts(json: &str) -> Result<PartsCatalog, PartsError> {
    let catalog = iso_engine_core::debris::PartsCatalog::parse(json, MODEL)?;
    let looks = catalog
        .looks
        .into_iter()
        .map(|(key, look)| {
            let piece = DropPiece {
                sprite: inked_sprite(&look.sprite),
                shift: model_to_grid_pair(look.shift),
            };
            (key, piece)
        })
        .collect();
    Ok(PartsCatalog {
        entities: catalog.entities,
        looks,
    })
}

impl PartsCatalog {
    /// The parts of the entity drawn with `sprite` (`/assets/tree/block_2.png`), if it has any.
    pub fn of_sprite(&self, sprite: &str) -> Option<&EntityParts> {
        self.entities.get(parts_key(sprite))
    }

    /// The piece an item, or a boon of the raids, lies on the ground as.
    pub fn look(&self, key: &str) -> Option<&DropPiece> {
        self.looks.get(key)
    }

    /// How many entities the catalog knows.
    pub fn len(&self) -> usize {
        self.entities.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entities.is_empty()
    }
}

#[cfg(test)]
#[path = "parts.test.rs"]
mod tests;
