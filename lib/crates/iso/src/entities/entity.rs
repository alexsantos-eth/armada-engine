use crate::entities::blueprint::{
    CollisionArm, EntityBlueprint, EntityEffect, EntityLengthAxis, EntityShape, EntitySway,
};
use crate::grid::WorldCoord;
use crate::projection::GridPoint;
use iso_engine_core::footprint::Footprint;

pub use iso_engine_core::footprint::{
    Collision as EntityCollision, CollisionSquare, strip_cell, strip_cells, strip_count,
    strip_origin,
};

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
    /// Length of the footprint along its axis, in blocks.
    pub length: i32,
    /// Rows of the footprint across its axis, in blocks.
    pub width: i32,
    /// Axis the footprint runs along. `None` means a single cell.
    pub length_axis: Option<EntityLengthAxis>,
    /// Whether this entity needs an entrance connected to the generated road network.
    pub road_access: bool,
    /// Path to the entity's sprite asset.
    pub texture_source: String,
    /// Chosen color variation index, kept in the data so it survives saves.
    pub color_variant: Option<u32>,
    /// Wind sway parameters.
    pub sway: Option<EntitySway>,
    /// Whether the sprite is ground decor, always drawn under the player.
    pub draw_under_player: bool,
    /// Whether the entity is a fire the client animates.
    pub fire: bool,
    /// What the client animates over the sprite, if anything.
    pub effect: Option<EntityEffect>,
    /// How strongly it lights its surroundings; unset is 1, a campfire's.
    pub light: Option<f64>,
    /// Per-cell or whole-footprint collision fraction.
    pub collision: Option<EntityCollision>,
    /// The sides of its cell that collision reaches.
    pub arms: Vec<CollisionArm>,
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

/// The mark of what the player put up, among the metadata.
const BUILT: &str = "built";

/// The most an entity's light can be raised to, as a share of a campfire's.
pub const MAX_LIGHT: f64 = 7.0;

/// What an entity blocks when nothing says otherwise.
const SOLID: EntityCollision = EntityCollision::Uniform(1.0);

impl Entity {
    /// Creates a standing entity anchored at `(x, y)` on `elevation`, from a validated blueprint.
    pub fn new(x: i32, y: i32, blueprint: &EntityBlueprint, elevation: i32) -> Self {
        let collision = match blueprint.shape.collision.as_slice() {
            [size] if blueprint.shape.whole_collision => Some(EntityCollision::Whole(*size)),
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
            width: blueprint.shape.width.max(1),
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
            arms: blueprint.shape.arms.clone(),
            reflection_source: blueprint.asset.reflection.clone(),
            metadata: serde_json::Value::Object(Default::default()),
        };
        Self { x, y, data }
    }

    /// The same entity, marked as put up by the player; the mark goes in its save.
    pub fn built(mut self) -> Self {
        if let serde_json::Value::Object(fields) = &mut self.data.metadata {
            fields.insert(BUILT.to_owned(), serde_json::Value::Bool(true));
        }
        self
    }

    /// Whether the player put it up.
    pub fn is_built(&self) -> bool {
        self.data.metadata.get(BUILT) == Some(&serde_json::Value::Bool(true))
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
    pub fn width(&self) -> i32 {
        self.data.width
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
    /// How strongly it lights its surroundings, as a share of a campfire's.
    pub fn light(&self) -> f64 {
        self.data.light.unwrap_or(1.0).clamp(0.0, MAX_LIGHT)
    }
    pub fn reflection_source(&self) -> Option<&str> {
        self.data.reflection_source.as_deref()
    }
    pub fn metadata(&self) -> &serde_json::Value {
        &self.data.metadata
    }

    /// The cells it covers from its anchor.
    pub fn footprint(&self) -> Footprint {
        let axis = self.data.length_axis.unwrap_or_default();
        Footprint::new(self.data.length, self.data.width, axis)
    }

    /// Cells the footprint covers along grid `x` and along grid `y`.
    pub fn size(&self) -> (i32, i32) {
        self.footprint().size()
    }

    /// Whether the entity's drawing is cut into strips from left to right across the screen.
    pub fn strips_from_left(&self) -> bool {
        self.footprint().strips_from_left()
    }

    /// The column it is anchored at.
    fn anchor(&self) -> WorldCoord {
        WorldCoord {
            x: self.x,
            y: self.y,
        }
    }

    /// How it blocks the way: its whole footprint when its blueprint says nothing.
    fn collision(&self) -> &EntityCollision {
        self.data.collision.as_ref().unwrap_or(&SOLID)
    }

    /// Where the collision square of footprint column `(x, y)` is centred, when it is not the column's own middle.
    pub fn collision_centre(&self, x: i32, y: i32) -> Option<GridPoint> {
        let cell = WorldCoord { x, y };
        self.collision()
            .centre_at(self.footprint(), self.anchor(), cell)
    }

    /// Side of the square, centred on column `(x, y)`, the entity blocks movement in, as a fraction of the block.
    pub fn collision_at(&self, x: i32, y: i32) -> f64 {
        self.collision()
            .side_at(self.footprint(), (x - self.x, y - self.y))
    }

    /// The squares it blocks the way in on column `(x, y)`: its own and one more for each arm it stretches.
    pub fn collision_squares(&self, x: i32, y: i32) -> Vec<CollisionSquare> {
        let cell = WorldCoord { x, y };
        self.collision()
            .squares_at(self.footprint(), self.anchor(), cell, &self.data.arms)
    }
}

/// Columns a `shape` covers when anchored at `anchor`.
pub fn get_shape_footprint(anchor: WorldCoord, shape: &EntityShape) -> Vec<WorldCoord> {
    shape.footprint().cells(anchor)
}

/// Columns covered by an entity.
pub fn get_entity_footprint_for(entity: &Entity) -> Vec<WorldCoord> {
    entity.footprint().cells(entity.anchor())
}

#[cfg(test)]
#[path = "entity.test.rs"]
mod tests;
