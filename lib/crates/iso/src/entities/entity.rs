use crate::entities::blueprint::{
    CollisionArm, EntityBlueprint, EntityEffect, EntityLengthAxis, EntityShape, EntitySway,
    footprint_size,
};
use crate::grid::WorldCoord;
use crate::projection::GridPoint;

/// How an entity blocks movement, block by block: a single fraction for the whole footprint.
#[derive(Clone, Debug, PartialEq)]
pub enum EntityCollision {
    /// Same fraction for every occupied cell.
    Uniform(f64),
    /// One fraction per cell along the footprint axis, or per cell.
    PerCell(Vec<f64>),
    /// One square over the middle of the whole footprint: its side as a fraction of the footprint's longer side.
    Whole(f64),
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

    /// Cells the footprint covers along grid `x` and along grid `y`.
    pub fn size(&self) -> (i32, i32) {
        footprint_size(
            self.data.length,
            self.data.width,
            self.data.length_axis.unwrap_or(EntityLengthAxis::X),
        )
    }

    /// Where the cell at grid `(x, y)` sits in the footprint, as (cells along the axis, cells across it).
    fn slot_at(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        let (nx, ny) = self.size();
        let (dx, dy) = (x - self.x, y - self.y);
        if dx < 0 || dy < 0 || dx >= nx || dy >= ny {
            return None;
        }
        Some(match self.data.length_axis {
            Some(EntityLengthAxis::Y) => (dy, dx),
            _ => (dx, dy),
        })
    }

    /// Whether the entity's drawing is cut into strips from left to right across the screen.
    pub fn strips_from_left(&self) -> bool {
        self.data.length_axis != Some(EntityLengthAxis::Y)
    }

    /// Where the collision square of footprint column `(x, y)` is centred, when it is not the column's own middle.
    pub fn collision_centre(&self, x: i32, y: i32) -> Option<GridPoint> {
        let Some(EntityCollision::Whole(_)) = self.data.collision else {
            return None;
        };
        self.slot_at(x, y)?;
        let (nx, ny) = self.size();
        Some(GridPoint {
            x: f64::from(self.x) + f64::from(nx - 1) / 2.0,
            y: f64::from(self.y) + f64::from(ny - 1) / 2.0,
        })
    }

    /// Side of the square, centred on column `(x, y)`, the entity blocks movement in, as a fraction of the block.
    pub fn collision_at(&self, x: i32, y: i32) -> f64 {
        let Some((along, across)) = self.slot_at(x, y) else {
            return 0.0;
        };
        match &self.data.collision {
            None => 1.0,
            Some(EntityCollision::Uniform(size)) => *size,
            Some(EntityCollision::Whole(share)) => {
                let (nx, ny) = self.size();
                share * f64::from(nx.max(ny))
            }
            Some(EntityCollision::PerCell(sizes)) => {
                let index = if sizes.len() > self.data.length.max(1) as usize {
                    (across * self.data.length.max(1) + along) as usize
                } else {
                    along as usize
                };
                sizes.get(index).copied().unwrap_or(1.0)
            }
        }
    }
}

/// A square that blocks the way: where it is centred and its side, in columns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CollisionSquare {
    pub centre: GridPoint,
    pub side: f64,
}

impl Entity {
    /// The squares it blocks the way in on column `(x, y)`: its own and one more for each arm it stretches.
    pub fn collision_squares(&self, x: i32, y: i32) -> Vec<CollisionSquare> {
        let side = self.collision_at(x, y);
        let middle = GridPoint {
            x: f64::from(x),
            y: f64::from(y),
        };
        let own = CollisionSquare {
            centre: self.collision_centre(x, y).unwrap_or(middle),
            side,
        };
        let reach = 0.5 - side / 2.0;
        let arms = self.data.arms.iter().map(|arm| {
            let (dx, dy) = arm.step();
            CollisionSquare {
                centre: GridPoint {
                    x: middle.x + dx * reach,
                    y: middle.y + dy * reach,
                },
                side,
            }
        });
        std::iter::once(own)
            .chain(arms.filter(|_| side > 0.0))
            .collect()
    }
}

/// Strips a footprint of `size` cells along grid `x` and `y` is drawn in: one per screen column its cells cover.
pub fn strip_count(size: (i32, i32)) -> i32 {
    size.0 + size.1 - 1
}

/// The footprint cell, as an offset from the anchor.
pub fn strip_origin(size: (i32, i32), from_left: bool) -> (i32, i32) {
    if from_left {
        (0, size.1 - 1)
    } else {
        (size.0 - 1, 0)
    }
}

/// The footprint cell, as an offset from the anchor, that keys the `index`-th strip of the drawing.
pub fn strip_cell(size: (i32, i32), from_left: bool, index: i32) -> (i32, i32) {
    strip_cells(size, from_left, index)
        .last()
        .copied()
        .unwrap_or((0, 0))
}

/// Every footprint cell (offsets from the anchor) in the screen column of the `index`-th strip.
pub fn strip_cells(size: (i32, i32), from_left: bool, index: i32) -> Vec<(i32, i32)> {
    let column = if from_left {
        index - (size.1 - 1)
    } else {
        (size.0 - 1) - index
    };
    let first = column.max(0);
    let last = (size.0 - 1).min(column + size.1 - 1);
    (first..=last).map(|i| (i, i - column)).collect()
}

/// Columns covered by a one-row footprint of `length` blocks anchored at `anchor`, along `axis`.
pub fn get_entity_footprint(
    anchor: WorldCoord,
    length: i32,
    axis: EntityLengthAxis,
) -> Vec<WorldCoord> {
    get_area_footprint(anchor, length, 1, axis)
}

/// Columns covered by a footprint of `length` blocks along `axis` and `width` rows across it.
pub fn get_area_footprint(
    anchor: WorldCoord,
    length: i32,
    width: i32,
    axis: EntityLengthAxis,
) -> Vec<WorldCoord> {
    let mut footprint = Vec::with_capacity((length.max(1) * width.max(1)) as usize);
    for across in 0..width.max(1) {
        for along in 0..length.max(1) {
            let (dx, dy) = match axis {
                EntityLengthAxis::X => (along, across),
                EntityLengthAxis::Y => (across, along),
            };
            footprint.push(WorldCoord {
                x: anchor.x + dx,
                y: anchor.y + dy,
            });
        }
    }
    footprint
}

/// Columns a `shape` covers when anchored at `anchor`.
pub fn get_shape_footprint(anchor: WorldCoord, shape: &EntityShape) -> Vec<WorldCoord> {
    get_area_footprint(anchor, shape.length, shape.width, shape.axis)
}

/// Columns covered by an entity.
pub fn get_entity_footprint_for(entity: &Entity) -> Vec<WorldCoord> {
    get_area_footprint(
        WorldCoord {
            x: entity.x,
            y: entity.y,
        },
        entity.length(),
        entity.width(),
        entity.data.length_axis.unwrap_or(EntityLengthAxis::X),
    )
}

#[cfg(test)]
#[path = "entity.test.rs"]
mod tests;
