//! Version 2 entity blueprint types.

use crate::terrain::TerrainMaterial;

/// Horizontal axis followed by a multi-tile footprint from its anchor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityLengthAxis {
    #[default]
    X,
    Y,
}

/// How an entity sways in the wind (a tree): its sprite is cut in two at `cut`, the trunk stays
/// still and the canopy leans.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EntitySway {
    /// Where the sprite is cut, as a fraction of its height from its top (`0`–`1`, both excluded).
    pub cut: f64,
    /// How far the top of the sprite leans to each side, in world pixels.
    pub amplitude: f64,
    /// Milliseconds of one sway there and back.
    pub period: f64,
}

/// What the client animates over an entity's still sprite, in real time: flames, a swinging
/// lantern, flies or falling leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityEffect {
    /// A small flame in the fire cup on a post's head, with sparks and a thread of smoke.
    Torch,
    /// A broad flame over a bowl of coals, throwing sparks but no smoke.
    Brazier,
    /// A lantern swinging on a chain under an arm, its light flickering.
    Lantern,
    /// A cloud of flies hovering and drifting over the spot.
    Flies,
    /// Quiet steam, then every few seconds a burst of water and steam straight up.
    Geyser,
    /// Leaves drifting down from the canopy overhead onto the spot.
    Leaves,
    /// Small flames on a handful of candles, each flickering out of step.
    Candles,
    /// Smoke drifting up from the nozzles of a crashed ship's two engines.
    Engines,
}

/// Visual asset of an entity blueprint.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EntityAsset {
    pub sprite: String,
    pub reflection: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "colorReplacements"
    )]
    pub color_replacements: Option<std::sync::Arc<serde_json::Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sway: Option<EntitySway>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "contactShadow"
    )]
    pub contact_shadow: Option<bool>,
    /// Ground decor that is always drawn under the player (the small rocks): the player's sprite
    /// sorts just after it whenever they are close, so it never covers the player.
    #[serde(
        default,
        skip_serializing_if = "std::ops::Not::not",
        rename = "drawUnderPlayer"
    )]
    pub draw_under_player: bool,
    /// Whether the entity is a fire: the client draws flames, sparks and smoke over its coals.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fire: bool,
    /// What the client animates over the sprite (`"effect": "torch"`), if anything.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect: Option<EntityEffect>,
    /// How strongly it lights its surroundings when it burns (`fire` or an `effect` that does:
    /// torch, brazier, lantern, candles), as a share of a campfire's: radius and brightness.
    /// Unset is 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub light: Option<f64>,
}

/// Physical footprint of an entity: `length` cells along `axis` times `width` cells across it
/// (towards `+y` for an `x` axis, towards `+x` for a `y` axis), one collision size per occupied
/// cell. `collision` (and the placement `surfaces`) hold either one value per cell along the axis,
/// shared by every row, or one per cell of the whole footprint, row by row from the anchor's row.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EntityShape {
    pub height: i32,
    pub length: i32,
    /// Rows of the footprint across the axis; `1` is the single line every entity used to be.
    #[serde(default = "one_row", skip_serializing_if = "is_one_row")]
    pub width: i32,
    #[serde(default)]
    pub axis: EntityLengthAxis,
    pub collision: Vec<f64>,
    /// One square over the middle of the whole footprint instead of one per cell: `collision` then
    /// holds a single value, the square's side as a fraction of the footprint's longer side.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub whole_collision: bool,
}

fn one_row() -> i32 {
    1
}

fn is_one_row(width: &i32) -> bool {
    *width == 1
}

impl EntityShape {
    /// Cells the footprint covers along grid `x` and along grid `y`.
    pub fn size(&self) -> (i32, i32) {
        footprint_size(self.length, self.width, self.axis)
    }

    /// Cells of the whole footprint.
    pub fn cell_count(&self) -> usize {
        (self.length.max(1) * self.width.max(1)) as usize
    }

    /// Where the cell at (`along`, `across`) of the footprint sits from the anchor, in grid cells.
    pub fn offset_of(&self, along: i32, across: i32) -> (i32, i32) {
        match self.axis {
            EntityLengthAxis::X => (along, across),
            EntityLengthAxis::Y => (across, along),
        }
    }

    /// Which entry of a per-cell list (`collision`, `surfaces`) of `entries` values belongs to the
    /// cell at (`along`, `across`): the whole-footprint list is read row by row, a per-axis list
    /// repeats across the rows.
    pub fn slot_of(&self, entries: usize, along: i32, across: i32) -> usize {
        if entries > self.length.max(1) as usize {
            (across * self.length.max(1) + along) as usize
        } else {
            along as usize
        }
    }
}

/// Cells along grid `x` and along grid `y` of a footprint of `length` by `width` cells.
pub fn footprint_size(length: i32, width: i32, axis: EntityLengthAxis) -> (i32, i32) {
    let (length, width) = (length.max(1), width.max(1));
    match axis {
        EntityLengthAxis::X => (length, width),
        EntityLengthAxis::Y => (width, length),
    }
}

/// Placement rule: the surface required beneath each footprint cell, starting at the anchor.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EntityPlacement {
    pub surfaces: Vec<TerrainMaterial>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        rename = "additionalSurfaces"
    )]
    pub additional_surfaces: Vec<TerrainMaterial>,
    #[serde(default, rename = "roadAccess")]
    pub road_access: bool,
    /// Surfaces the entity never stands on, whatever the lists above admit.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        rename = "excludedSurfaces"
    )]
    pub excluded_surfaces: Vec<TerrainMaterial>,
}

impl EntityPlacement {
    /// Whether the entity may stand on `material`: the terrain must bear entities and the
    /// blueprint must not exclude it.
    pub fn allows_on(&self, material: TerrainMaterial) -> bool {
        material.bears_entities() && !self.excluded_surfaces.contains(&material)
    }
}

/// One entry of the versioned entity catalog.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EntityBlueprint {
    pub id: String,
    pub asset: EntityAsset,
    pub shape: EntityShape,
    pub placement: EntityPlacement,
    /// The NPC logic that drives it, when it is a character that wanders rather than a thing that
    /// is placed: `"npc": "basic"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub npc: Option<crate::npc::NpcLogic>,
}

/// Versioned entity catalog. `schema_version` is `1`; changes to the schema raise it.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EntityCatalog {
    #[serde(rename = "schemaVersion")]
    pub schema_version: u32,
    pub entities: Vec<EntityBlueprint>,
}

#[cfg(test)]
#[path = "blueprint.test.rs"]
mod tests;
