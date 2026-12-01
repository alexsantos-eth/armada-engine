//! Entity instances and their spatial footprint, independent of rendering.

use crate::entities::blueprint::{EntityBlueprint, EntityEffect, EntityLengthAxis, EntitySway};
use crate::grid::WorldCoord;

/// How an entity blocks movement, block by block: a single fraction for the whole footprint, or one
/// fraction per occupied cell along the footprint axis.
#[derive(Clone, Debug, PartialEq)]
pub enum EntityCollision {
    /// Same fraction for every occupied cell.
    Uniform(f64),
    /// One fraction per cell, in order from the anchor along the footprint axis.
    PerCell(Vec<f64>),
}

/// All serializable data of one entity instance.
#[derive(Clone, Debug)]
pub struct EntityData {
    /// Stable instance id, unique within a world. Assigned once at creation and never changed.
    pub id: String,
    /// Stable blueprint id this instance was created from.
    pub type_: String,
    /// Whether other entities (including the player) can walk on this entity.
    pub walkable: bool,
    /// World elevation of the entity's base.
    pub elevation: i32,
    /// Height of the entity's body, in blocks.
    pub height: i32,
    /// Length of the footprint, in blocks.
    pub length: i32,
    /// Axis the footprint runs along. `None` means a single cell.
    pub length_axis: Option<EntityLengthAxis>,
    /// Whether this entity needs an entrance connected to the generated road network.
    pub road_access: bool,
    /// Path to the entity's sprite asset.
    pub texture_source: String,
    /// Chosen color variation index, kept in the data so it survives saves.
    pub color_variant: Option<u32>,
    /// Wind sway parameters, single-tile entities only.
    pub sway: Option<EntitySway>,
    /// Whether the sprite is ground decor, always drawn under the player.
    pub draw_under_player: bool,
    /// Whether the entity is a fire the client animates.
    pub fire: bool,
    /// What the client animates over the sprite, if anything.
    pub effect: Option<EntityEffect>,
    /// How strongly the light shades the voxels of its effect; unset is 1.
    pub light: Option<f64>,
    /// Per-cell or whole-footprint collision fraction.
    pub collision: Option<EntityCollision>,
    /// Sprite reflected in water, multi-tile entities only.
    pub reflection_source: Option<String>,
    /// Free-form metadata.
    pub metadata: serde_json::Value,
}

/// Builds the default id of an entity spawned with its anchor at `(x, y)`.
pub fn create_entity_id(type_: &str, x: i32, y: i32) -> String {
    format!("{}@{},{}", type_, x, y)
}

/// One configured non-terrain entity in the world grid.
#[derive(Clone)]
pub struct Entity {
    x: i32,
    y: i32,
    data: EntityData,
}

impl PartialEq for Entity {
    fn eq(&self, other: &Self) -> bool {
        self.data.id == other.data.id
    }
}
impl Eq for Entity {}
impl std::hash::Hash for Entity {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.data.id.hash(state);
    }
}

/// The most the light of an entity's effect can be raised to (the shader packs it in an eighth).
pub const MAX_LIGHT: f64 = 7.0;

impl Entity {
    /// Creates a standing entity anchored at `(x, y)` on `elevation`, from a validated blueprint.
    pub fn new(x: i32, y: i32, blueprint: &EntityBlueprint, elevation: i32) -> Self {
        let collision = match blueprint.shape.collision.as_slice() {
            [size] => Some(EntityCollision::Uniform(*size)),
            sizes => Some(EntityCollision::PerCell(sizes.to_vec())),
        };
        let data = EntityData {
            id: create_entity_id(&blueprint.id, x, y),
            type_: blueprint.id.clone(),
            walkable: false,
            elevation,
            height: blueprint.shape.height,
            length: blueprint.shape.length,
            length_axis: Some(blueprint.shape.axis),
            road_access: blueprint.placement.road_access,
            texture_source: blueprint.asset.sprite.clone(),
            color_variant: None,
            sway: blueprint.asset.sway.clone(),
            draw_under_player: blueprint.asset.draw_under_player,
            fire: blueprint.asset.fire,
            effect: blueprint.asset.effect,
            light: blueprint.asset.light,
            collision,
            reflection_source: blueprint.asset.reflection.clone(),
            metadata: serde_json::Value::Object(Default::default()),
        };
        Self { x, y, data }
    }

    /// Restores a saved instance of `blueprint`.
    pub fn restore(
        x: i32,
        y: i32,
        blueprint: &EntityBlueprint,
        elevation: i32,
        id: String,
        color_variant: Option<u32>,
        metadata: serde_json::Value,
    ) -> Self {
        let mut entity = Self::new(x, y, blueprint, elevation);
        entity.data.id = id;
        entity.data.color_variant = color_variant;
        entity.data.metadata = metadata;
        entity
    }

    pub fn x(&self) -> i32 {
        self.x
    }
    pub fn y(&self) -> i32 {
        self.y
    }
    pub fn id(&self) -> &str {
        &self.data.id
    }
    pub fn type_(&self) -> &str {
        &self.data.type_
    }
    pub fn walkable(&self) -> bool {
        self.data.walkable
    }
    pub fn elevation(&self) -> i32 {
        self.data.elevation
    }
    pub fn height(&self) -> i32 {
        self.data.height
    }
    pub fn length(&self) -> i32 {
        self.data.length
    }
    pub fn length_axis(&self) -> Option<EntityLengthAxis> {
        self.data.length_axis
    }
    /// Whether this entity needs a generated road entrance.
    pub fn road_access(&self) -> bool {
        self.data.road_access
    }
    pub fn texture_source(&self) -> &str {
        &self.data.texture_source
    }
    pub fn color_variant(&self) -> Option<u32> {
        self.data.color_variant
    }
    pub fn sway(&self) -> Option<&EntitySway> {
        self.data.sway.as_ref()
    }
    /// Whether the sprite is ground decor, always drawn under the player.
    pub fn draw_under_player(&self) -> bool {
        self.data.draw_under_player
    }
    /// Whether the entity is a fire the client animates with flames, sparks and smoke.
    pub fn fire(&self) -> bool {
        self.data.fire
    }
    /// What the client animates over the sprite: flames, a lantern, flies, steam or leaves.
    pub fn effect(&self) -> Option<EntityEffect> {
        self.data.effect
    }
    /// How strongly the sun and the fires shade the voxels of its effect: 1 as a sprite is shaded.
    pub fn light(&self) -> f64 {
        self.data.light.unwrap_or(1.0).clamp(0.0, MAX_LIGHT)
    }
    pub fn reflection_source(&self) -> Option<&str> {
        self.data.reflection_source.as_deref()
    }
    pub fn metadata(&self) -> &serde_json::Value {
        &self.data.metadata
    }

    /// Side of the square, centred on column `(x, y)`, the entity blocks movement in, as a fraction
    /// of the block.
    pub fn collision_at(&self, x: i32, y: i32) -> f64 {
        let along_x = self.data.length_axis != Some(EntityLengthAxis::Y);
        let index = if along_x { x - self.x } else { y - self.y };
        if (along_x && y != self.y)
            || (!along_x && x != self.x)
            || index < 0
            || index as usize >= self.data.length as usize
        {
            return 0.0;
        }
        let index = index as usize;
        match &self.data.collision {
            None => 1.0,
            Some(EntityCollision::Uniform(size)) => *size,
            Some(EntityCollision::PerCell(sizes)) => sizes.get(index).copied().unwrap_or(1.0),
        }
    }
}

/// Columns covered by a footprint of `length` blocks anchored at `anchor`, along `lengthAxis`
pub fn get_entity_footprint(
    anchor: WorldCoord,
    length: i32,
    axis: EntityLengthAxis,
) -> Vec<WorldCoord> {
    let mut footprint = Vec::with_capacity(length as usize);
    for index in 0..length {
        footprint.push(WorldCoord {
            x: if axis == EntityLengthAxis::X {
                anchor.x + index
            } else {
                anchor.x
            },
            y: if axis == EntityLengthAxis::Y {
                anchor.y + index
            } else {
                anchor.y
            },
        });
    }
    footprint
}

/// Columns covered by an entity.
pub fn get_entity_footprint_for(entity: &Entity) -> Vec<WorldCoord> {
    get_entity_footprint(
        WorldCoord {
            x: entity.x,
            y: entity.y,
        },
        entity.length(),
        entity.data.length_axis.unwrap_or(EntityLengthAxis::X),
    )
}

#[cfg(test)]
#[path = "entity.test.rs"]
mod tests;
