use std::collections::HashMap;

use serde::Deserialize;

use crate::drops::{DropPiece, inked_sprite, model_to_grid_pair};
use crate::projection::GridPoint;

/// Voxels across one tile: the unit the pieces are measured in, along the ground.
pub const VOXELS_PER_TILE: f64 = 128.0;

/// Voxels in one block of height.
pub const VOXELS_PER_BLOCK: f64 = 85.0;

/// One piece of the kit placed in an entity.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    /// The kit's name for it (`trunk`, `leaf_block`…), `box` for a loose box of the model.
    pub piece: String,
    /// Where it stands, in voxels from the anchor tile's foot: the middle of its footprint, on its lowest point.
    pub at: [f64; 3],
    /// The sprite it is drawn with, `debris/p_<hash>`: rendered with its own origin at the foot of the anchor tile.
    pub sprite: String,
    /// Voxels along the model's x and y that a piece too wide for the 1x1x1 canvas was moved off the foot.
    pub shift: [f64; 2],
    /// Whether the piece stays floating as an item to pick up when the entity is gathered.
    pub collect: bool,
}

/// An entity as the pieces it is made of, in the order they were assembled.
#[derive(Clone, Debug, PartialEq)]
pub struct EntityParts {
    /// Tiles along x and y and blocks of height of the volume the entity fills.
    pub tiles: [u32; 3],
    pub parts: Vec<Part>,
}

/// Why the parts of the entities could not be read.
#[derive(Debug)]
pub enum PartsError {
    /// Not the JSON this module reads.
    Json(serde_json::Error),
    /// A file measured in other units than the engine's.
    Units,
}

impl std::fmt::Display for PartsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(error) => write!(f, "entity parts: {error}"),
            Self::Units => write!(f, "entity parts: voxels per tile or block do not match"),
        }
    }
}

impl std::error::Error for PartsError {}

#[derive(Deserialize)]
struct RawPart {
    piece: String,
    at: [f64; 3],
    sprite: String,
    #[serde(default)]
    shift: [f64; 2],
    #[serde(default)]
    collect: bool,
}

#[derive(Deserialize)]
struct RawEntity {
    tiles: [u32; 3],
    parts: Vec<RawPart>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawCatalog {
    voxels_per_tile: f64,
    voxels_per_block: f64,
    entities: HashMap<String, RawEntity>,
    #[serde(default)]
    looks: HashMap<String, RawLook>,
}

#[derive(Deserialize)]
struct RawLook {
    sprite: String,
    #[serde(default)]
    shift: [f64; 2],
}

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
    let raw: RawCatalog = serde_json::from_str(json).map_err(PartsError::Json)?;
    if raw.voxels_per_tile != VOXELS_PER_TILE || raw.voxels_per_block != VOXELS_PER_BLOCK {
        return Err(PartsError::Units);
    }
    let mut entities = HashMap::new();
    for (key, entity) in raw.entities {
        let parts = entity
            .parts
            .into_iter()
            .map(|part| Part {
                piece: part.piece,
                at: part.at,
                sprite: part.sprite,
                shift: part.shift,
                collect: part.collect,
            })
            .collect();
        entities.insert(
            key,
            EntityParts {
                tiles: entity.tiles,
                parts,
            },
        );
    }
    let looks = raw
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
    Ok(PartsCatalog { entities, looks })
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

/// How far the entity's volume sits from its anchor tile's centre, in columns: a footprint runs towards +x.
pub fn footprint_offset(tiles: [u32; 3]) -> GridPoint {
    GridPoint {
        x: f64::from(tiles[1].saturating_sub(1)),
        y: f64::from(tiles[0].saturating_sub(1)),
    }
}

/// The columns a wide piece's sprite was rendered off its foot: it sits on the 2x2 canvas.
pub fn shift_to_grid(shift: [f64; 2]) -> GridPoint {
    if shift == [0.0, 0.0] {
        return GridPoint { x: 0.0, y: 0.0 };
    }
    let moved = model_to_grid(shift[0], shift[1]);
    let canvas = footprint_offset([2, 2, 1]);
    GridPoint {
        x: moved.x + canvas.x,
        y: moved.y + canvas.y,
    }
}

/// Where a point of the model, `(x, y)` voxels from the anchor tile's foot, lies on the ground.
pub fn model_to_grid(x: f64, y: f64) -> GridPoint {
    GridPoint {
        x: -y / VOXELS_PER_TILE,
        y: -x / VOXELS_PER_TILE,
    }
}

#[cfg(test)]
#[path = "parts.test.rs"]
mod tests;
