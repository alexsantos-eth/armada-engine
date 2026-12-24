use super::shadow::{ShadowProjection, block_height_in_tiles};

/// How far back along the light the ground is searched, in tiles.
pub const TERRAIN_RAY_REACH: f64 = 12.0;

/// How far under the horizon a surface has to be before it counts as shaded, in blocks.
const SURFACE_BIAS: f64 = 0.04;

/// What the ground between a point and the sun comes to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Horizon {
    pub elevation: f64,
    pub width: f64,
}

impl Horizon {
    /// A horizon that shades nothing, for a point the walk never found ground for.
    pub const CLEAR: Self = Self {
        elevation: f64::NEG_INFINITY,
        width: 0.1,
    };

    /// How shaded a receiver `elevation` blocks up is, in `[0, 1]`.
    pub fn coverage(&self, elevation: f64) -> f64 {
        if !self.elevation.is_finite() {
            return 0.0;
        }
        ((self.elevation - elevation - SURFACE_BIAS) / self.width).clamp(0.0, 1.0)
    }
}

/// The drawn heights of an area of ground, ready to be walked along a light ray.
#[derive(Clone, Debug)]
pub struct HeightField {
    min_x: i32,
    min_y: i32,
    width: i32,
    height: i32,
    /// Drawn top level of each column, or [`f64::NEG_INFINITY`] where there is no ground.
    levels: Vec<f64>,
    highest: f64,
    /// Which corners of each column are rounded, as a mask of [`ROUNDED_CORNERS`] bits; empty if none are.
    rounded: Vec<u8>,
}

/// How far a rounded corner reaches into its cell, as a share of the cell's side.
pub const CORNER_RADIUS: f64 = 0.3;

/// One corner a cell can round: its bit, where it lies in the cell and the two neighbours at its sides.
pub type RoundedCorner = (u8, (f64, f64), [(i32, i32); 2]);

/// The corners a cell can round: their bit, where they lie in the cell and the two neighbours at their sides.
pub const ROUNDED_CORNERS: [RoundedCorner; 4] = [
    (1, (0.0, 0.0), [(-1, 0), (0, -1)]),
    (2, (0.0, 1.0), [(-1, 0), (0, 1)]),
    (4, (1.0, 0.0), [(1, 0), (0, -1)]),
    (8, (1.0, 1.0), [(1, 0), (0, 1)]),
];

/// Whether the point `(fx, fy)` of a cell is inside it once the corners in `mask` are rounded.
pub fn inside_rounded(mask: u8, fx: f64, fy: f64) -> bool {
    inside_rounded_by(mask, fx, fy, CORNER_RADIUS)
}

/// How much further a shadow's corner rounds for every cell the light has travelled to reach it.
pub const SOFTENING: f64 = 0.2;

/// How much wider a shadow's edge gets for every cell of a rounded corner the light cuts through.
pub const CORNER_BLUR: f64 = 0.3;

/// Whether `(fx, fy)` is inside a cell whose corners in `mask` are rounded by `radius`, at most half the cell.
pub fn inside_rounded_by(mask: u8, fx: f64, fy: f64, radius: f64) -> bool {
    let radius = radius.min(0.5);
    ROUNDED_CORNERS.iter().all(|&(bit, (cx, cy), _)| {
        if mask & bit == 0 {
            return true;
        }
        let centre = (
            if cx < 0.5 { radius } else { 1.0 - radius },
            if cy < 0.5 { radius } else { 1.0 - radius },
        );
        let in_corner = (fx - cx).abs() < radius && (fy - cy).abs() < radius;
        !in_corner || (fx - centre.0).hypot(fy - centre.1) <= radius
    })
}

impl HeightField {
    /// Reads every column of `min_x..=max_x` by `min_y..=max_y`, grown by the ray's reach.
    pub fn new(
        min_x: i32,
        min_y: i32,
        max_x: i32,
        max_y: i32,
        level_at: impl Fn(i32, i32) -> Option<f64>,
    ) -> Self {
        let reach = TERRAIN_RAY_REACH.ceil() as i32 + 1;
        let (min_x, min_y) = (min_x - reach, min_y - reach);
        let (width, height) = (max_x + reach - min_x + 1, max_y + reach - min_y + 1);
        let mut levels = Vec::with_capacity((width.max(0) * height.max(0)) as usize);
        let mut highest = f64::NEG_INFINITY;
        for y in 0..height {
            for x in 0..width {
                let level = level_at(min_x + x, min_y + y).unwrap_or(f64::NEG_INFINITY);
                highest = highest.max(level);
                levels.push(level);
            }
        }
        Self {
            min_x,
            min_y,
            width,
            height,
            levels,
            highest,
            rounded: Vec::new(),
        }
    }

    /// The field with the corners `rounds` picks rounded where both neighbours `lowers` picks are lower.
    pub fn with_rounding(
        mut self,
        rounds: impl Fn(i32, i32) -> bool,
        lowers: impl Fn(i32, i32) -> bool,
    ) -> Self {
        let mut rounded = vec![0u8; self.levels.len()];
        for y in 0..self.height {
            for x in 0..self.width {
                let level = self.level(x, y);
                if !level.is_finite() || !rounds(self.min_x + x, self.min_y + y) {
                    continue;
                }
                let lower = |dx: i32, dy: i32| {
                    let other = self.level(x + dx, y + dy);
                    other.is_finite()
                        && other < level
                        && lowers(self.min_x + x + dx, self.min_y + y + dy)
                };
                for (bit, _, sides) in ROUNDED_CORNERS {
                    if sides.iter().all(|&(dx, dy)| lower(dx, dy)) {
                        rounded[(y * self.width + x) as usize] |= bit;
                    }
                }
            }
        }
        if rounded.iter().any(|&mask| mask != 0) {
            self.rounded = rounded;
        }
        self
    }

    /// How far along the ray `(px, py) + t * (ray_x, ray_y)` the cell `(x, y)` is first met, entering at `entry`.
    fn first_met(
        &self,
        cell: (i32, i32),
        (px, py): (f64, f64),
        ray: (f64, f64),
        entry: f64,
        exit: f64,
    ) -> Option<f64> {
        let mask = if self.rounded.is_empty() {
            0
        } else {
            self.rounded[(cell.1 * self.width + cell.0) as usize]
        };
        if mask == 0 {
            return Some(entry);
        }
        let (home_x, home_y) = (
            f64::from(self.min_x + cell.0),
            f64::from(self.min_y + cell.1),
        );
        let span = exit - entry;
        let steps = ((span * ray.0.hypot(ray.1) / 0.04).ceil() as usize).clamp(1, 64);
        (0..=steps)
            .map(|step| entry + span * step as f64 / steps as f64)
            .find(|&t| {
                let radius = CORNER_RADIUS + SOFTENING * t;
                inside_rounded_by(
                    mask,
                    px + ray.0 * t - home_x,
                    py + ray.1 * t - home_y,
                    radius,
                )
            })
    }

    /// Whether no column of the field has any ground, so every walk would come back clear.
    pub fn is_empty(&self) -> bool {
        !self.highest.is_finite()
    }

    fn level(&self, x: i32, y: i32) -> f64 {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return f64::NEG_INFINITY;
        }
        self.levels[(y * self.width + x) as usize]
    }

    /// Walks back towards the sun from the cell under `(px, py)` and returns what it finds.
    pub fn horizon(
        &self,
        px: f64,
        py: f64,
        light: &ShadowProjection,
        box_height: f64,
        tile_width: f64,
    ) -> Horizon {
        let mut found = Horizon::CLEAR;
        if light.stretch <= 0.0 || self.is_empty() {
            return found;
        }
        let (ray_x, ray_y) = (-light.dir_x, -light.dir_y);
        let (step_x, step_y) = (signum(ray_x), signum(ray_y));
        let mut x = px.floor() as i32 - self.min_x;
        let mut y = py.floor() as i32 - self.min_y;
        let delta_x = if step_x == 0 {
            f64::INFINITY
        } else {
            1.0 / ray_x.abs()
        };
        let delta_y = if step_y == 0 {
            f64::INFINITY
        } else {
            1.0 / ray_y.abs()
        };
        let mut next_x = if step_x == 0 {
            f64::INFINITY
        } else {
            (f64::from(self.min_x + x + step_x.max(0)) - px) / ray_x
        };
        let mut next_y = if step_y == 0 {
            f64::INFINITY
        } else {
            (f64::from(self.min_y + y + step_y.max(0)) - py) / ray_y
        };
        let per_tile = light.stretch * block_height_in_tiles(box_height, tile_width);
        if per_tile <= 0.0 {
            return found;
        }
        let mut distance = 0.0_f64;
        while distance <= TERRAIN_RAY_REACH {
            if x < 0 || y < 0 || x >= self.width || y >= self.height {
                break;
            }
            let exit = next_x.min(next_y);
            let level = self.level(x, y);
            let met = if level.is_finite() {
                self.first_met((x, y), (px, py), (ray_x, ray_y), distance, exit)
            } else {
                None
            };
            if let Some(met) = met {
                let elevation = level - met / per_tile;
                if elevation > found.elevation {
                    found = Horizon {
                        elevation,
                        width: 0.1 + met * 0.02 + (met - distance) * CORNER_BLUR,
                    };
                }
            }
            distance = exit;
            if self.highest - distance / per_tile <= found.elevation {
                break;
            }
            if next_x == distance {
                x += step_x;
                next_x += delta_x;
            }
            if next_y == distance {
                y += step_y;
                next_y += delta_y;
            }
        }
        found
    }
}

fn signum(value: f64) -> i32 {
    if value > 0.0 {
        1
    } else if value < 0.0 {
        -1
    } else {
        0
    }
}

/// A point in the world a shadow can fall on: a cell position and a height in blocks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowPoint {
    pub x: f64,
    pub y: f64,
    pub elevation: f64,
}

/// Where a pixel of an upright sprite is in the world, so the ground's horizon can be asked about it.
pub fn receiver_point(
    foot: ShadowPoint,
    screen_foot: (f64, f64),
    screen: (f64, f64),
    light: &ShadowProjection,
    tile_width: f64,
    box_height: f64,
) -> ShadowPoint {
    let across = (screen.0 - screen_foot.0) * super::shadow::tiles_per_pixel_across(tile_width);
    ShadowPoint {
        x: foot.x + light.dir_y * across,
        y: foot.y - light.dir_x * across,
        elevation: foot.elevation + (screen_foot.1 - screen.1).max(0.0) / box_height,
    }
}

#[cfg(test)]
#[path = "terrain.test.rs"]
mod tests;
