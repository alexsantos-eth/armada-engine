use iso::debris::{Body, DEBRIS, EntityParts, Floor, MODEL, blast};
use iso::grid::WorldCoord;
use iso::projection::{GridPoint, ProjectionConfig, ScreenPoint, project_block};
use iso::terrain::TerrainMaterial;
use macroquad::prelude::Color;

use crate::assets::sprites::{SpriteAtlas, SpriteDraw, scene_key};
use crate::game::config::ENTITY_LAYER;
use crate::harvest::assembly::Assembly;
use iso::assets::SpriteLayout;

/// Entities coming apart at once; the oldest gives way to a new one when they are all alive.
pub(crate) const MAX_BLASTS: usize = 12;

/// One piece, where it is in the scene at this moment.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Placed {
    /// The piece's sprite, `debris/p_<hash>`.
    pub(crate) sprite: String,
    /// Columns (x, y) of the piece's origin and blocks above sea level (the entity's base plus the piece's height).
    pub(crate) at: [f64; 3],
    /// Share of its size it is drawn at.
    pub(crate) scale: f64,
    pub(crate) alpha: f64,
}

/// What the piece finds under column `(x, y)`: the top of its terrain, or the water's surface.
pub(crate) fn floor_at(manager: &iso::world::ChunkManager, x: i32, y: i32) -> Option<Floor> {
    manager.column_at(x, y).map(|column| Floor {
        top: f64::from(column.elevation),
        water: column.surface == TerrainMaterial::Water,
    })
}

/// One entity coming apart.
#[derive(Clone, Debug)]
struct Blast {
    parts: EntityParts,
    /// Each piece in flight, by its index in `parts`, falling over the terrain.
    bodies: Vec<(usize, Body)>,
    /// Real milliseconds since it went.
    ms: f64,
    /// Milliseconds of the fall that have not been stepped yet.
    owed: f64,
}

/// The entities going apart.
#[derive(Clone, Debug, Default)]
pub(crate) struct DebrisView {
    blasts: Vec<Blast>,
    builds: Vec<Assembly>,
}

impl Blast {
    /// Steps every piece's fall to catch up with the clock.
    fn fall(&mut self, ground: &dyn Fn(i32, i32) -> Option<Floor>) {
        let step_ms = DEBRIS.fall_step * 1000.0;
        while self.owed >= step_ms {
            self.owed -= step_ms;
            for (_, body) in &mut self.bodies {
                body.step(&DEBRIS, ground);
            }
        }
    }

    /// Every piece that is still there, put where its fall has taken it.
    fn placed(&self) -> Vec<Placed> {
        let Some((scale, alpha)) = DEBRIS.look_at(self.ms) else {
            return Vec::new();
        };
        self.bodies
            .iter()
            .map(|(index, body)| {
                let part = &self.parts.parts[*index];
                let moved = MODEL.shift_to_grid(part.shift);
                Placed {
                    sprite: part.sprite.clone(),
                    at: [body.at[0] - moved.x, body.at[1] - moved.y, body.at[2]],
                    scale,
                    alpha,
                }
            })
            .collect()
    }
}

impl DebrisView {
    /// Starts the blast of an entity of `parts` that stood on the tile `anchor`, on the block `elevation`.
    pub(crate) fn spawn(
        &mut self,
        parts: &EntityParts,
        anchor: WorldCoord,
        elevation: i32,
        seed: u64,
        kept: &[usize],
    ) {
        if self.blasts.len() >= MAX_BLASTS {
            self.blasts.remove(0);
        }
        let origin = [f64::from(anchor.x) + 0.5, f64::from(anchor.y) + 0.5];
        self.blasts.push(Blast {
            bodies: blast(parts, seed)
                .iter()
                .filter(|fragment| !kept.contains(&fragment.part))
                .map(|fragment| {
                    (
                        fragment.part,
                        Body::thrown(fragment, origin, f64::from(elevation)),
                    )
                })
                .collect(),
            parts: parts.clone(),
            ms: 0.0,
            owed: 0.0,
        });
    }

    /// Drives the pieces of the last entity that came apart `push` columns a second faster.
    pub(crate) fn drive(&mut self, push: GridPoint) {
        for (_, body) in self
            .blasts
            .last_mut()
            .into_iter()
            .flat_map(|one| &mut one.bodies)
        {
            body.velocity[0] += push.x;
            body.velocity[1] += push.y;
        }
    }

    /// Starts raising an entity of `parts` on the tile `cell` and the block `elevation`, in `length_ms`.
    pub(crate) fn assemble(
        &mut self,
        parts: &EntityParts,
        cell: WorldCoord,
        elevation: i32,
        (length_ms, seed): (f64, u64),
    ) {
        self.builds.retain(|build| build.cell() != cell);
        let base = f64::from(elevation);
        self.builds
            .push(Assembly::new(parts, cell, base, (length_ms, seed)));
    }

    /// Whether the entity on `cell` is still flying together, so it is not drawn itself.
    pub(crate) fn raises(&self, cell: WorldCoord) -> bool {
        self.builds.iter().any(|build| build.cell() == cell)
    }

    /// Ages every blast by `elapsed_ms` of real time, lets its pieces fall over `ground` and drops the blasts.
    pub(crate) fn advance(&mut self, elapsed_ms: f64, ground: &dyn Fn(i32, i32) -> Option<Floor>) {
        for build in &mut self.builds {
            build.age(elapsed_ms);
        }
        self.builds.retain(|build| !build.done());
        for blast in &mut self.blasts {
            let elapsed = elapsed_ms.max(0.0);
            blast.ms += elapsed;
            blast.owed += elapsed;
            blast.fall(ground);
        }
        self.blasts.retain(|blast| blast.ms < DEBRIS.duration_ms);
    }

    /// Every piece still in flight, put where its fall has taken it.
    pub(crate) fn pieces(&self) -> Vec<Placed> {
        self.blasts
            .iter()
            .flat_map(Blast::placed)
            .chain(self.builds.iter().flat_map(Assembly::placed))
            .collect()
    }

    /// Queues every piece in flight into `draws`, each sorted where it is.
    pub(crate) fn collect(
        &self,
        projection: ProjectionConfig,
        atlas: &SpriteAtlas,
        draws: &mut Vec<SpriteDraw>,
    ) {
        for placed in self.pieces() {
            let source = format!("/assets/{}.png", placed.sprite);
            let projected = project_block(
                GridPoint {
                    x: placed.at[0],
                    y: placed.at[1],
                },
                placed.at[2],
                projection,
            );
            let ground = ScreenPoint {
                x: projected.screen_x,
                y: projected.screen_y,
            };
            let Some((frame, layout)) = atlas.standing(&source, ground, projection.tile_width)
            else {
                continue;
            };
            let layout = scaled_about(layout, ground, placed.scale);
            if !SpriteAtlas::on_screen(layout) {
                continue;
            }
            let texture = atlas.asset(&source).map_or(0, |asset| asset.texture);
            let key = scene_key(
                placed.at[0],
                placed.at[1],
                placed.at[2],
                ENTITY_LAYER,
                projection.tile_height,
            );
            draws.push(
                SpriteDraw::whole(key, texture, frame, layout).tinted_by(Color::new(
                    1.0,
                    1.0,
                    1.0,
                    placed.alpha as f32,
                )),
            );
        }
    }
}

/// `layout` scaled by `scale` about the point `about`, so a shrinking piece stays on its spot.
pub(crate) fn scaled_about(layout: SpriteLayout, about: ScreenPoint, scale: f64) -> SpriteLayout {
    SpriteLayout {
        x: about.x + (layout.x - about.x) * scale,
        y: about.y + (layout.y - about.y) * scale,
        width: layout.width * scale,
        height: layout.height * scale,
    }
}

#[cfg(test)]
#[path = "debris_view.test.rs"]
mod tests;
