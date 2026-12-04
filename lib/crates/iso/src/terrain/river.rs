//! Rivers as a band of warped ridged noise, sampled in absolute world coordinates.

use super::appearance::derive_seed;
use super::noise::value_noise;

/// How far from a river, in bank units (see [`RiverField::bank`]), the land is shaped into its bank.
pub const RIVER_REACH: f64 = 8.0;

const WARP_SCALE: f64 = 40.0;
const WARP_AMOUNT: f64 = 26.0;
const MAIN_SCALE: f64 = 70.0;
const DETAIL_SCALE: f64 = 28.0;
const WIDTH_SCALE: f64 = 55.0;
const WIDTH_MIN: f64 = 0.018;
const WIDTH_SPAN: f64 = 0.022;
/// How much low ground pulls the river towards it.
const VALLEY_BIAS: f64 = 0.55;
/// The most a river reaches to either side of its middle line, in cells: where the ridge is flat
/// its band would spread into a lake, so past this the water gives way to flat land.
const MAX_HALF_WIDTH: f64 = 3.5;
/// The gradient below which a cell is taken to be far from the middle line.
const MIN_GRADIENT: f64 = 1e-4;

/// The ridge distance one bank unit stands for. The ridge never changes by more than 0.046 from
/// one cell to the next, so a cell is at most two units from its neighbour and the bank, which
/// rises a block every two units, never steps by more than a block.
const BANK_STEP: f64 = 0.025;

/// The ridge field of one world: its contour at one half is the river's middle line.
#[derive(Clone, Copy, Debug)]
pub struct RiverField {
    broad_seed: u64,
    broad_scale: f64,
    warp_x: u64,
    warp_y: u64,
    main: u64,
    detail: u64,
    width: u64,
}

impl RiverField {
    /// `broad_seed` and `broad_scale` are the terrain's own broad height noise, which the rivers
    /// lean towards the low side of.
    pub fn new(seed: u64, broad_seed: u64, broad_scale: f64) -> Self {
        Self {
            broad_seed,
            broad_scale,
            warp_x: derive_seed(seed, "river-warp-x"),
            warp_y: derive_seed(seed, "river-warp-y"),
            main: derive_seed(seed, "river-main"),
            detail: derive_seed(seed, "river-detail"),
            width: derive_seed(seed, "river-width"),
        }
    }

    fn ridge(&self, x: f64, y: f64) -> f64 {
        let wx = value_noise(self.warp_x, x, y, WARP_SCALE) * 2.0 - 1.0;
        let wy = value_noise(self.warp_y, x, y, WARP_SCALE) * 2.0 - 1.0;
        let (wx, wy) = (x + WARP_AMOUNT * wx, y + WARP_AMOUNT * wy);
        let shape = 0.65 * value_noise(self.main, wx, wy, MAIN_SCALE)
            + 0.35 * value_noise(self.detail, wx, wy, DETAIL_SCALE);
        let broad = value_noise(self.broad_seed, x, y, self.broad_scale);
        (shape - VALLEY_BIAS * (broad - 0.5) - 0.5).abs()
    }

    /// How far `(x, y)` is from the edge of the river in bank units, negative inside it. Narrow,
    /// steep banks cover few cells and broad ones many, which is what makes valleys.
    pub fn bank(&self, x: f64, y: f64) -> f64 {
        let half_width = WIDTH_MIN + WIDTH_SPAN * value_noise(self.width, x, y, WIDTH_SCALE);
        (self.ridge(x, y) - half_width) / BANK_STEP
    }

    /// Whether `(x, y)` is no farther than [`MAX_HALF_WIDTH`] cells from the river's middle line:
    /// only asked of cells inside the band, so the two extra samples are paid where the water is.
    pub fn is_channel(&self, x: f64, y: f64) -> bool {
        let here = self.ridge(x, y);
        let dx = self.ridge(x + 1.0, y) - here;
        let dy = self.ridge(x, y + 1.0) - here;
        here <= MAX_HALF_WIDTH * dx.hypot(dy).max(MIN_GRADIENT)
    }
}

#[cfg(test)]
#[path = "river.test.rs"]
mod tests;
