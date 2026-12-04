//! Shafts of sunlight: soft diagonal bands over a few zones of the world, each with a pool of
//! light where it lands. They show at dawn and, fainter, by day.

use iso::lighting::BakePhase;
use macroquad::prelude::*;

/// Side of a zone, in tiles: each zone holds at most one shaft.
pub const ZONE_TILES: i32 = 3;

/// How many zones in a hundred get a shaft.
pub const ZONE_CHANCE: u32 = 36;

/// How many zones around the player are looked at, per axis.
pub const REACH_ZONES: i32 = 6;

/// How fast the shafts fade in or out when the phase changes, in strength per second.
pub const FADE_PER_SECOND: f32 = 0.8;

/// A shaft is as long as this many tile widths.
const LENGTH_TILES: f32 = 2.4;

/// How much the shaft leans, as a share of its length, for a sun fully to one side.
const LEAN: f32 = 0.9;

/// Opacity of the broad band, the narrow one and the pool at full strength.
const BROAD_ALPHA: f32 = 0.45;
const NARROW_ALPHA: f32 = 0.5;
const POOL_ALPHA: f32 = 0.55;

/// The light's colour, before the phase grade tints the scene.
const LIGHT: (f32, f32, f32) = (1.0, 0.94, 0.76);

/// A shaft's place in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shaft {
    pub x: f64,
    pub y: f64,
    /// Width of the broad band, in tile widths.
    pub width: f32,
    /// Share of the full length, in `[0.7, 1.0]`.
    pub length: f32,
    /// Where it is in its slow breathing, in `[0, 1)`.
    pub phase: f64,
}

/// A shaft over a cell whose ground level is known, ready to be drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedShaft {
    pub shaft: Shaft,
    pub level: f32,
}

fn zone_hash(zx: i32, zy: i32) -> u32 {
    let mut h = (zx as u32).wrapping_mul(0x9E37_79B1) ^ (zy as u32).wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

/// The shaft of zone `(zx, zy)`, if it has one.
pub fn shaft_of_zone(zx: i32, zy: i32) -> Option<Shaft> {
    let h = zone_hash(zx, zy);
    if h % 100 >= ZONE_CHANCE {
        return None;
    }
    let unit = |shift: u32| f64::from((h >> shift) & 0xFF) / 255.0;
    let inner = |unit: f64| 0.8 + unit * (f64::from(ZONE_TILES) - 1.6);
    Some(Shaft {
        x: f64::from(zx * ZONE_TILES) + inner(unit(8)),
        y: f64::from(zy * ZONE_TILES) + inner(unit(16)),
        width: 0.6 + unit(24) as f32 * 0.4,
        length: 0.7 + unit(4) as f32 * 0.3,
        phase: unit(20),
    })
}

/// The shafts of the zones within [`REACH_ZONES`] of the cell `(x, y)`.
pub fn shafts_around(x: i32, y: i32) -> Vec<Shaft> {
    let (cx, cy) = (x.div_euclid(ZONE_TILES), y.div_euclid(ZONE_TILES));
    let mut shafts = Vec::new();
    for zx in cx - REACH_ZONES..=cx + REACH_ZONES {
        for zy in cy - REACH_ZONES..=cy + REACH_ZONES {
            shafts.extend(shaft_of_zone(zx, zy));
        }
    }
    shafts
}

/// How strong the shafts want to be in a phase: full at dawn, fainter by day, none otherwise.
pub fn strength_for(phase: BakePhase) -> f32 {
    match phase {
        BakePhase::Dawn => 1.0,
        BakePhase::Day => 0.55,
        BakePhase::Sunset | BakePhase::Night => 0.0,
    }
}

/// `strength` moved towards `target` by `elapsed_ms` of real time.
pub fn approach(strength: f32, target: f32, elapsed_ms: f64) -> f32 {
    let step = FADE_PER_SECOND * (elapsed_ms / 1000.0) as f32;
    if strength < target {
        (strength + step).min(target)
    } else {
        (strength - step).max(target)
    }
}

/// How far, in lengths, the tip of a shaft sits to the side of its foot under `sun`: the sun's
/// horizontal pull on screen, so the shafts lean the way opposite to the shadows.
pub fn lean_for(sun: Vec3) -> f32 {
    ((sun.x - sun.y) * LEAN).clamp(-LEAN, LEAN)
}

/// The slow breathing of a shaft's light at `seconds`: between 0.7 and 1.0.
pub fn breath(shaft: &Shaft, seconds: f64) -> f32 {
    let wave = ((seconds * 0.45 + shaft.phase * std::f64::consts::TAU).sin() + 1.0) / 2.0;
    0.7 + 0.3 * wave as f32
}

fn smooth(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A white texture whose alpha is `alpha(u, v)`.
fn gradient(width: u16, height: u16, alpha: impl Fn(f32, f32) -> f32) -> Texture2D {
    let mut image = Image::gen_image_color(width, height, Color::new(1.0, 1.0, 1.0, 0.0));
    let data = image.get_image_data_mut();
    for row in 0..usize::from(height) {
        for col in 0..usize::from(width) {
            let u = (col as f32 + 0.5) / f32::from(width);
            let v = (row as f32 + 0.5) / f32::from(height);
            data[row * usize::from(width) + col] =
                [255, 255, 255, (alpha(u, v).clamp(0.0, 1.0) * 255.0) as u8];
        }
    }
    let texture = Texture2D::from_image(&image);
    texture.set_filter(FilterMode::Linear);
    texture
}

/// The shafts and the textures they are drawn from.
pub struct LightShafts {
    band: Texture2D,
    pool: Texture2D,
    /// How strong they show now, `0.0` to `1.0`.
    pub strength: f32,
}

impl LightShafts {
    /// The shafts, hidden, with their textures built.
    pub fn new() -> Self {
        // Across: a soft edge on both sides. Along: nothing at the top, building up and easing
        // off at the foot where the pool takes over.
        let band = gradient(32, 96, |u, v| {
            let edge = smooth(0.0, 0.5, u.min(1.0 - u));
            edge * smooth(0.0, 0.5, v) * (1.0 - 0.95 * smooth(0.72, 1.0, v))
        });
        let pool = gradient(64, 64, |u, v| {
            let r = ((u - 0.5) * 2.0).hypot((v - 0.5) * 2.0);
            let falloff = 1.0 - smooth(0.0, 1.0, r);
            falloff * falloff
        });
        Self {
            band,
            pool,
            strength: 0.0,
        }
    }

    /// Whether anything shows.
    pub fn visible(&self) -> bool {
        self.strength > 0.001
    }

    /// Draws `shafts` under `sun` at `seconds`. `foot` projects a shaft to the screen point where
    /// it lands; `tile` is the size of a tile on screen; shafts further than `margin` outside the
    /// `width` × `height` view are skipped.
    pub fn draw(
        &self,
        shafts: &[PlacedShaft],
        sun: Vec3,
        seconds: f64,
        tile: (f32, f32),
        foot: impl Fn(&PlacedShaft) -> Vec2,
        (width, height, margin): (f32, f32, f32),
    ) {
        let lean = lean_for(sun);
        for placed in shafts {
            let shaft = placed.shaft;
            let at = foot(placed);
            if at.x < -margin
                || at.x > width + margin
                || at.y < -margin
                || at.y > height + margin * 2.0
            {
                continue;
            }
            let level = self.strength * breath(&shaft, seconds);
            let length = LENGTH_TILES * tile.0 * shaft.length;
            let sway = (seconds * 0.25 + shaft.phase * 9.0).sin() as f32 * 0.025;
            let tip = vec2((lean + sway) * length, -length);
            let width = shaft.width * tile.0 * 0.5;
            // The narrow band rides along one side of the broad one.
            self.band_quad(at, tip, width, BROAD_ALPHA * level);
            let side = vec2(width * 0.55, 0.0);
            self.band_quad(at + side, tip * 0.82, width * 0.42, NARROW_ALPHA * level);
            let size = vec2(
                tile.0 * (1.0 + shaft.width),
                tile.0 * (0.5 + shaft.width * 0.5),
            );
            draw_texture_ex(
                &self.pool,
                at.x - size.x / 2.0,
                at.y - size.y / 2.0,
                colour(POOL_ALPHA * level),
                DrawTextureParams {
                    dest_size: Some(size),
                    ..Default::default()
                },
            );
        }
    }

    fn band_quad(&self, foot: Vec2, tip: Vec2, width: f32, alpha: f32) {
        let tint = colour(alpha);
        let top = foot + tip;
        let wide = width * 1.3;
        let corners = [
            (vec2(top.x - wide, top.y), vec2(0.0, 0.0)),
            (vec2(top.x + wide, top.y), vec2(1.0, 0.0)),
            (vec2(foot.x + width, foot.y), vec2(1.0, 1.0)),
            (vec2(foot.x - width, foot.y), vec2(0.0, 1.0)),
        ];
        draw_mesh(&Mesh {
            vertices: corners
                .iter()
                .map(|(at, uv)| Vertex::new2(vec3(at.x, at.y, 0.0), *uv, tint))
                .collect(),
            indices: vec![0, 1, 2, 0, 2, 3],
            texture: Some(self.band.clone()),
        });
    }
}

fn colour(alpha: f32) -> Color {
    Color::new(LIGHT.0, LIGHT.1, LIGHT.2, alpha)
}

#[cfg(test)]
#[path = "light_shafts.test.rs"]
mod tests;
