//! Tunable first terrain generator. Saved chunks store results rather than relying on seed replay.

use super::columns::{TerrainColumn, TerrainMaterial};
use super::noise::value_noise;
use super::river::{RIVER_REACH, RiverField};
use crate::grid::{ChunkCoord, WorldCoord, chunk_rect};

/// The elevation of every column of sea: the sea has a single level, however deep the noise would
/// dig. Rivers sit at the level of the land they cross instead.
pub const WATER_LEVEL: i32 = -1;

/// The seed of the world the game boots with: the domain default and the client's configuration pin it.
pub const WORLD_SEED: u64 = 937516841;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TerrainConfig {
    /// Repeats a chosen landscape for testing; saved worlds keep materialized chunks.
    pub seed: u64,
    /// Lowest and highest top elevation; zero is the shore, negative is water.
    pub min_elevation: i32,
    pub max_elevation: i32,
    /// Sampling distances in world columns.
    pub height_scale: f64,
    pub detail_scale: f64,
    /// Higher values produce fewer bare-ground patches.
    pub ground_threshold: f64,
}

impl Default for TerrainConfig {
    fn default() -> Self {
        Self {
            seed: WORLD_SEED,
            min_elevation: -3,
            max_elevation: 4,
            height_scale: 48.0,
            detail_scale: 16.0,
            ground_threshold: 0.74,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidTerrainConfig;

impl TerrainConfig {
    pub fn validate(self) -> Result<Self, InvalidTerrainConfig> {
        if self.min_elevation < -128
            || self.max_elevation > 128
            || self.min_elevation >= 0
            || self.max_elevation < 1
            || self.min_elevation >= self.max_elevation
            || !self.height_scale.is_finite()
            || self.height_scale < 1.0
            || !self.detail_scale.is_finite()
            || self.detail_scale < 1.0
            || !self.ground_threshold.is_finite()
            || !(0.0..=1.0).contains(&self.ground_threshold)
        {
            Err(InvalidTerrainConfig)
        } else {
            Ok(self)
        }
    }
}

#[derive(Clone, Debug)]
pub struct TerrainGenerator {
    config: TerrainConfig,
    rivers: RiverField,
}

/// A column before its surface is chosen: how high it stands and whether a river runs over it.
struct Shape {
    elevation: i32,
    river: bool,
}

impl TerrainGenerator {
    pub fn new(config: TerrainConfig) -> Result<Self, InvalidTerrainConfig> {
        let config = config.validate()?;
        Ok(Self {
            config,
            rivers: RiverField::new(config.seed, config.seed, config.height_scale),
        })
    }

    /// The elevation a noise value in `[0, 1]` stands for, before the sea flattens what is below it.
    fn quantize(&self, value: f64) -> i32 {
        let span = f64::from(self.config.max_elevation - self.config.min_elevation + 1);
        (f64::from(self.config.min_elevation) + (value.clamp(0.0, 1.0) * span).floor()).clamp(
            f64::from(self.config.min_elevation),
            f64::from(self.config.max_elevation),
        ) as i32
    }

    fn shape_at(&self, coord: WorldCoord) -> Shape {
        let x = f64::from(coord.x);
        let y = f64::from(coord.y);
        let broad = value_noise(self.config.seed, x, y, self.config.height_scale);
        let detail = value_noise(
            self.config.seed ^ 0xa39e_51bf_0d27_6c42,
            x,
            y,
            self.config.detail_scale,
        );
        let land = self.quantize(0.76 * broad + 0.24 * detail);
        let elevation = if land < 0 { WATER_LEVEL } else { land };
        // The river runs at the level of the smooth land, which steps down a block at a time as the
        // land does, and the land around it is graded into a bank that is never lower than the
        // water: flush with it at its edge, then rising with the land. A river never stands over
        // its banks, and never falls into a cliff. Where the smooth land is under the sea there is
        // no river: it has reached the sea.
        let level = self.quantize(broad);
        if level < 0 {
            return Shape {
                elevation,
                river: false,
            };
        }
        let distance = self.rivers.bank(x, y);
        if distance <= 0.0 && self.rivers.is_channel(x, y) {
            return Shape {
                elevation: level,
                river: true,
            };
        }
        if distance >= RIVER_REACH {
            return Shape {
                elevation,
                river: false,
            };
        }
        // The bank is as high as the water of any cell beside it, so no water is ever above it.
        let base = [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)]
            .iter()
            .map(|(dx, dy)| {
                self.quantize(value_noise(
                    self.config.seed,
                    x + dx,
                    y + dy,
                    self.config.height_scale,
                ))
            })
            .fold(level, i32::max);
        let slope = (distance.max(0.0) / 2.0).floor() as i32;
        let graded = land.clamp(base - (slope - 1).max(0), base + slope);
        Shape {
            elevation: if graded < 0 { WATER_LEVEL } else { graded },
            river: false,
        }
    }

    /// Height at an absolute world column, independent of chunk traversal order.
    pub fn height_at(&self, coord: WorldCoord) -> i32 {
        self.shape_at(coord).elevation
    }

    pub fn column_at(&self, coord: WorldCoord) -> TerrainColumn {
        let Shape { elevation, river } = self.shape_at(coord);
        let surface = if elevation < 0 || river {
            TerrainMaterial::Water
        } else if elevation == 0
            || (elevation == 1
                && [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|(dx, dy)| {
                    self.height_at(WorldCoord {
                        x: coord.x.saturating_add(*dx),
                        y: coord.y.saturating_add(*dy),
                    }) < 0
                }))
        {
            TerrainMaterial::Sand
        } else if value_noise(
            self.config.seed ^ 0x70fa_c41e_392b_9d68,
            f64::from(coord.x),
            f64::from(coord.y),
            12.0,
        ) > self.config.ground_threshold
        {
            TerrainMaterial::Ground
        } else {
            TerrainMaterial::Grass
        };
        TerrainColumn {
            coord,
            elevation,
            surface,
            walkable: surface != TerrainMaterial::Water,
        }
    }

    /// Columns in x-major order, including chunk boundaries and signed coordinates.
    pub fn generate_chunk(&self, chunk: ChunkCoord) -> Vec<TerrainColumn> {
        let rect = chunk_rect(chunk);
        let mut columns = Vec::with_capacity(32 * 32);
        for x in rect.min_x..=rect.max_x {
            for y in rect.min_y..=rect.max_y {
                columns.push(self.column_at(WorldCoord { x, y }));
            }
        }
        columns
    }
}

/// A chunk of flat columns at one level, all of the same surface: the ground the maker starts from,
/// laid out in the same x-major order the generator produces.
pub fn flat_chunk(
    chunk: ChunkCoord,
    elevation: i32,
    surface: TerrainMaterial,
) -> Vec<TerrainColumn> {
    let rect = chunk_rect(chunk);
    let mut columns = Vec::with_capacity(32 * 32);
    for x in rect.min_x..=rect.max_x {
        for y in rect.min_y..=rect.max_y {
            columns.push(TerrainColumn {
                coord: WorldCoord { x, y },
                elevation,
                surface,
                walkable: surface != TerrainMaterial::Water,
            });
        }
    }
    columns
}

#[cfg(test)]
#[path = "generation.test.rs"]
mod tests;
