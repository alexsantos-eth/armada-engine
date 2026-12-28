use crate::terrain::TerrainMaterial;

/// Horizontal axis followed by a multi-tile footprint from its anchor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityLengthAxis {
    #[default]
    X,
    Y,
}

/// How an entity sways in the wind (a tree): its sprite is cut in two at `cut`, the trunk stays still.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EntitySway {
    /// Where the sprite is cut, as a fraction of its height from its top (`0`–`1`, both excluded).
    pub cut: f64,
    /// How far the top of the sprite leans to each side, in world pixels.
    pub amplitude: f64,
    /// Milliseconds of one sway there and back.
    pub period: f64,
}

/// What the client animates over an entity's still sprite, in real time: flames, a swinging lantern.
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
    /// The brazier's flame, held high on a tower.
    Pyre,
    /// A crystal that shines on its own, a spark drifting off it now and then.
    Crystal,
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
    /// Ground decor that is always drawn under the player (the small rocks).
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
    /// How strongly it lights its surroundings when it burns.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub light: Option<f64>,
}

/// Physical footprint of an entity: `length` cells along `axis` times `width` cells across it.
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
    /// One square over the middle of the whole footprint instead of one per cell.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub whole_collision: bool,
    /// The sides of its cell its collision reaches, as thick as it is: a fence runs, it is not a post.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub arms: Vec<CollisionArm>,
}

/// A side of a cell the collision of what stands on it reaches: towards `+x`, `-x`, `+y` or `-y`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CollisionArm {
    Px,
    Mx,
    Py,
    My,
}

impl CollisionArm {
    /// The way it goes from the middle of the cell.
    pub const fn step(self) -> (f64, f64) {
        match self {
            Self::Px => (1.0, 0.0),
            Self::Mx => (-1.0, 0.0),
            Self::Py => (0.0, 1.0),
            Self::My => (0.0, -1.0),
        }
    }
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

    /// Which entry of a per-cell list (`collision`.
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
    /// Whether only the player puts it down: the world never grows one by itself.
    #[serde(default, skip_serializing_if = "std::ops::Not::not", rename = "byHand")]
    pub by_hand: bool,
}

impl EntityPlacement {
    /// Whether the entity may stand on `material`: the terrain must bear entities.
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
    /// The NPC logic that drives it, when it is a character that wanders rather than a thing that is placed.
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
