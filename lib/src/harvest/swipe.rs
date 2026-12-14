//! The arc a blow sweeps where the hands land: a crescent of little clouds, drawn from one end to
//! the other in a moment and fading behind the sweep.

use iso::player::DUST_COLORS;
use iso::projection::ProjectionConfig;
use iso::scene_order::DrawKey;

use crate::assets::sprites::SpriteDraw;
use crate::effects::fire::{FireSpot, VoxelAt, colour, sort_key, voxel_draw};
use crate::game::config::PLAYER_FRONT_LAYER;

/// Real milliseconds the sweep takes from one end of the arc to the other.
pub(crate) const SWEEP_MS: f64 = 90.0;
/// Real milliseconds each cloud of the arc stays after the sweep reaches it.
pub(crate) const CLOUD_MS: f64 = 130.0;
/// Clouds along one arc.
pub(crate) const CLOUDS: usize = 7;
/// Arcs alive at once.
pub(crate) const MAX_ARCS: usize = 4;
/// Half-width of the arc across the screen, in tile widths.
pub(crate) const REACH: f64 = 0.16;
/// How high the arc rises over where it starts and ends, in blocks.
pub(crate) const RISE: f64 = 0.2;
/// Blocks over the ground at the player's feet where the arc's ends sit: about the hands.
pub(crate) const LIFT: f64 = -0.2;
/// Size of a cloud at the thick middle of the crescent, in tiles.
pub(crate) const THICK: f64 = 0.07;
/// Size of a cloud at either tip of the crescent, in tiles.
pub(crate) const TIP: f64 = 0.025;
/// Opacity of a cloud the instant the sweep reaches it.
pub(crate) const ALPHA: f32 = 0.8;

#[derive(Clone, Copy, Debug)]
struct Arc {
    x: f64,
    y: f64,
    level: f64,
    /// The player's feet, which the clouds sort with so that they draw over the hands.
    front: (f64, f64),
    /// `1.0` sweeps left to right across the screen, `-1.0` right to left.
    way: f64,
    age_ms: f64,
}

/// The arcs of the blows in flight. View state: real time, never saved.
#[derive(Clone, Debug, Default)]
pub(crate) struct Swipes {
    arcs: Vec<Arc>,
    flip: bool,
}

/// Where cloud `index` of an arc stands relative to its centre: across the screen in tile widths
/// and up in blocks. The arc is an overhead crescent.
pub(crate) fn cloud_offset(index: usize, way: f64) -> (f64, f64) {
    let along = index as f64 / (CLOUDS - 1) as f64;
    let angle = std::f64::consts::PI * along;
    (-way * REACH * angle.cos(), LIFT + RISE * angle.sin())
}

/// How big cloud `index` is: thin at the tips, thickest in the middle.
pub(crate) fn cloud_size(index: usize) -> f64 {
    let along = index as f64 / (CLOUDS - 1) as f64;
    TIP + (THICK - TIP) * (std::f64::consts::PI * along).sin()
}

/// Opacity of cloud `index` of an arc `age_ms` old: zero until the sweep reaches it, then fading.
pub(crate) fn cloud_alpha(index: usize, age_ms: f64) -> f32 {
    let reached = SWEEP_MS * index as f64 / (CLOUDS - 1) as f64;
    let since = age_ms - reached;
    if !(0.0..CLOUD_MS).contains(&since) {
        return 0.0;
    }
    let left = 1.0 - since / CLOUD_MS;
    ALPHA * (left * left) as f32
}

impl Swipes {
    /// Starts an arc at column point (`x`, `y`) over ground at `level`; each one sweeps the other
    /// way from the last, as the fists take turns.
    pub(crate) fn start(&mut self, (x, y): (f64, f64), level: f64, front: (f64, f64)) {
        self.flip = !self.flip;
        if self.arcs.len() >= MAX_ARCS {
            self.arcs.remove(0);
        }
        let way = if self.flip { 1.0 } else { -1.0 };
        self.arcs.push(Arc {
            x,
            y,
            level,
            front,
            way,
            age_ms: 0.0,
        });
    }

    /// Ages the arcs by `elapsed_ms` of real time and drops the ones that are over.
    pub(crate) fn advance(&mut self, elapsed_ms: f64) {
        for arc in &mut self.arcs {
            arc.age_ms += elapsed_ms.max(0.0);
        }
        self.arcs.retain(|arc| arc.age_ms < SWEEP_MS + CLOUD_MS);
    }

    /// How many arcs are alive.
    #[cfg(test)]
    pub(crate) fn live(&self) -> usize {
        self.arcs.len()
    }

    /// Queues the clouds of every arc, just after whatever stands on their column.
    pub(crate) fn collect(&self, projection: ProjectionConfig, draws: &mut Vec<SpriteDraw>) {
        let box_height = projection.elevation_step.unwrap_or(projection.tile_height);
        for arc in &self.arcs {
            let key = DrawKey {
                layer: PLAYER_FRONT_LAYER,
                ..sort_key(
                    &FireSpot {
                        x: arc.front.0,
                        y: arc.front.1,
                        ground: arc.level,
                        light: 1.0,
                        steady: false,
                    },
                    projection,
                )
            };
            for index in 0..CLOUDS {
                let alpha = cloud_alpha(index, arc.age_ms);
                if alpha <= 0.0 {
                    continue;
                }
                let (across, up) = cloud_offset(index, arc.way);
                // A step of `a` along +x and -y moves a point `a` tile widths across the screen.
                let at = VoxelAt {
                    x: arc.x + across,
                    y: arc.y - across,
                    height: arc.level + up,
                };
                let tones = [DUST_COLORS.0, DUST_COLORS.0, DUST_COLORS.1].map(|c| colour(c, alpha));
                let draw =
                    voxel_draw(at, key, cloud_size(index), tones, projection, box_height).cloud();
                draws.push(draw);
            }
        }
    }
}

#[cfg(test)]
#[path = "swipe.test.rs"]
mod tests;
