use macroquad::prelude::*;

use crate::lighting::fire_light::FireLight;

/// The side of both maps, in texels: they stretch over the whole screen, whatever its size.
pub const FIRE_MAP_SIDE: usize = 96;

/// The strongest light, on each axis, the map of directions holds.
pub const AIM_RANGE: f32 = 0.6;

/// What the map of glows divides the pool of light by, so the strongest lamp fits a byte.
pub const WASH_RANGE: f32 = 0.5;

/// What the map of glows divides the bloom by.
pub const BLOOM_RANGE: f32 = 1.5;

/// How high over the ground a fire's light comes from, in tiles.
const FIRE_HEIGHT: f32 = 0.4;

/// How fast the halo over the coals dies with the squared distance.
const HALO_FALLOFF: f32 = 14.0;

/// How fast the bloom dies with the squared distance.
const BLOOM_FALLOFF: f32 = 9.0;

/// The samples of the falloff table.
const STEPS: usize = 256;

/// How soon the pool of a fire lets a warm face keep its colour through the grade's night.
const EMBER_REACH: f32 = 8.0;

/// How much of a window's light lands on what stands up from above, so it shows on tops and edges.
const PANE_TOP: f32 = 0.5;

/// A light of no strength, in the map of directions.
const NO_AIM: [u8; 4] = [128; 4];

/// How a lamp fades with the squared share of its reach.
#[derive(Clone, Copy, Default)]
struct Fade {
    /// The light on a face.
    face: f32,
    /// The pool on the ground.
    wash: f32,
    /// The halo over the coals.
    halo: f32,
    /// The bloom.
    bloom: f32,
}

impl Fade {
    fn at(squared: f32) -> Self {
        let reach = squared.sqrt();
        let pool = 1.0 - reach * reach * (3.0 - 2.0 * reach);
        Self {
            face: (1.0 - reach) * (1.0 - reach),
            wash: pool * pool,
            halo: (-squared * HALO_FALLOFF).exp(),
            bloom: (-squared * BLOOM_FALLOFF).exp(),
        }
    }
}

/// The light of a lit window or door: it falls on what stands in front, never on its own wall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaneLight {
    /// Where it shines from, how strong and how far.
    pub lamp: FireLight,
    /// The unit way out of the wall, on the screen measured in tiles.
    pub out: Vec2,
}

impl PaneLight {
    /// How much of its light goes `away`: none back into the wall, all of it straight out.
    fn share(&self, away: Vec2) -> f32 {
        let ahead = away.normalize_or_zero().dot(self.out).clamp(0.0, 1.0);
        ahead * (2.0 - ahead)
    }
}

/// The light of the fires on screen, worked out once per texel instead of once per pixel and lamp.
pub struct FireMap {
    aim: Texture2D,
    glow: Texture2D,
    aim_image: Image,
    glow_image: Image,
    fades: Vec<Fade>,
}

impl FireMap {
    /// Two dark maps.
    pub fn new() -> Self {
        let side = FIRE_MAP_SIDE as u16;
        let blank = Image::gen_image_color(side, side, BLACK);
        let texture = || {
            let texture = Texture2D::from_image(&blank);
            texture.set_filter(FilterMode::Linear);
            texture
        };
        Self {
            aim: texture(),
            glow: texture(),
            aim_image: blank.clone(),
            glow_image: blank.clone(),
            fades: (0..STEPS)
                .map(|step| Fade::at(step as f32 / (STEPS - 1) as f32))
                .collect(),
        }
    }

    /// Where the light comes from at each point of the screen: its direction, as long as it is strong.
    pub fn aim(&self) -> &Texture2D {
        &self.aim
    }

    /// The pool, the halo and the bloom of the fires at each point of the screen.
    pub fn glow(&self) -> &Texture2D {
        &self.glow
    }

    /// Paints the light that shapes faces, thrown by `lamps` and `panes` over a `screen` of `tile`s.
    pub fn paint_aim(
        &mut self,
        (lamps, panes): (&[FireLight], &[PaneLight]),
        screen: (f32, f32),
        tile: (f32, f32),
    ) {
        if lamps.is_empty() && panes.is_empty() {
            return;
        }
        let field = aim_field((lamps, panes), screen, tile, &self.fades);
        let texels = self.aim_image.get_image_data_mut();
        for (texel, aim) in texels.iter_mut().zip(&field) {
            *texel = aim_texel(*aim);
        }
        self.aim.update(&self.aim_image);
    }

    /// Paints the glow of `lamps`, whose bloom ignores the phase's `response`, and the reach of `panes`.
    pub fn paint_glow(
        &mut self,
        (lamps, panes): (&[FireLight], &[PaneLight]),
        screen: (f32, f32),
        tile: (f32, f32),
        response: f32,
    ) {
        if lamps.is_empty() && panes.is_empty() {
            return;
        }
        let field = glow_field((lamps, panes), screen, tile, response, &self.fades);
        let texels = self.glow_image.get_image_data_mut();
        for (texel, glow) in texels.iter_mut().zip(&field) {
            *texel = glow_texel(*glow);
        }
        self.glow.update(&self.glow_image);
    }
}

/// The byte for `share` of a channel.
fn byte(share: f32) -> u8 {
    (share.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// The colour that stands for the light `aim`; no light is exactly [`NO_AIM`].
fn aim_texel(aim: Vec4) -> [u8; 4] {
    if aim == Vec4::ZERO {
        return NO_AIM;
    }
    let channel = |v: f32| (128.0 + (v / AIM_RANGE).clamp(-1.0, 1.0) * 127.0).round() as u8;
    [
        channel(aim.x),
        channel(aim.y),
        channel(aim.z),
        channel(aim.w),
    ]
}

/// The colour that stands for a pool, a halo, a bloom and how far a warm face keeps its colour.
fn glow_texel(glow: Vec4) -> [u8; 4] {
    [
        byte(glow.x / WASH_RANGE),
        byte(glow.y / WASH_RANGE),
        byte(glow.z / BLOOM_RANGE),
        byte(glow.w),
    ]
}

/// Calls `visit` with every texel within reach of `lamp`: its index, its way from the lamp in tiles, its fade.
fn each_lit(
    lamp: &FireLight,
    screen: (f32, f32),
    tile: (f32, f32),
    fades: &[Fade],
    mut visit: impl FnMut(usize, Vec2, Fade),
) {
    if lamp.radius <= 0.0 {
        return;
    }
    let root = std::f32::consts::FRAC_1_SQRT_2;
    let axes = vec2(tile.0 * root, tile.1 * root);
    let texel = vec2(screen.0, screen.1) / FIRE_MAP_SIDE as f32;
    let centre = vec2(lamp.x, lamp.y) / texel;
    let reach = axes * lamp.radius / texel;
    let span = |middle: f32, half: f32| {
        let from = (middle - half - 0.5).floor().max(0.0) as usize;
        let to = (middle + half + 0.5).ceil().max(0.0) as usize;
        from..to.min(FIRE_MAP_SIDE)
    };
    for row in span(centre.y, reach.y) {
        for column in span(centre.x, reach.x) {
            let at = vec2(column as f32 + 0.5, row as f32 + 0.5);
            let away = (at - centre) * texel / axes;
            let squared = away.length_squared() / (lamp.radius * lamp.radius);
            if squared < 1.0 {
                let step = (squared * (fades.len() - 1) as f32).round() as usize;
                visit(row * FIRE_MAP_SIDE + column, away, fades[step]);
            }
        }
    }
}

/// The light on each texel, summed: a face takes `dot(normal, xyz)`; `w` is light from above, less the cold.
fn aim_field(
    (lamps, panes): (&[FireLight], &[PaneLight]),
    screen: (f32, f32),
    tile: (f32, f32),
    fades: &[Fade],
) -> Vec<Vec4> {
    let mut field = vec![Vec4::ZERO; FIRE_MAP_SIDE * FIRE_MAP_SIDE];
    for lamp in lamps {
        each_lit(lamp, screen, tile, fades, |index, away, fade| {
            let towards = vec3(
                -(away.x + away.y),
                -(away.x - away.y),
                FIRE_HEIGHT * std::f32::consts::SQRT_2,
            );
            field[index] += {
                let light = fade.face * lamp.intensity;
                (towards.normalize() * light).extend(if lamp.cold { -light } else { 0.0 })
            };
        });
    }
    for pane in panes {
        each_lit(&pane.lamp, screen, tile, fades, |index, away, fade| {
            let light = fade.face * pane.lamp.intensity * pane.share(away);
            let towards = vec2(-(away.x + away.y), -(away.x - away.y)).normalize_or_zero();
            field[index] += vec4(towards.x, towards.y, 0.0, PANE_TOP) * light;
        });
    }
    field
}

/// The pool, the halo, the bloom and the warmth kept on each texel: the strongest light's, never a sum.
fn glow_field(
    (lamps, panes): (&[FireLight], &[PaneLight]),
    screen: (f32, f32),
    tile: (f32, f32),
    response: f32,
    fades: &[Fade],
) -> Vec<Vec4> {
    let mut field = vec![Vec4::ZERO; FIRE_MAP_SIDE * FIRE_MAP_SIDE];
    for lamp in lamps {
        each_lit(lamp, screen, tile, fades, |index, _, fade| {
            let glow = vec3(fade.wash, fade.halo, fade.bloom / response.max(1e-3));
            let glow = glow * lamp.intensity;
            let kept = if lamp.cold {
                0.0
            } else {
                (glow.x * EMBER_REACH).min(1.0)
            };
            field[index] = field[index].max(glow.extend(kept));
        });
    }
    for pane in panes {
        each_lit(&pane.lamp, screen, tile, fades, |index, away, fade| {
            let kept = fade.wash * pane.lamp.intensity * pane.share(away) * EMBER_REACH;
            field[index].w = field[index].w.max(kept.min(1.0));
        });
    }
    field
}

#[cfg(test)]
#[path = "fire_map.test.rs"]
mod tests;
