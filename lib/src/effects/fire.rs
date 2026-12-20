//! Campfire effects: flickering flame voxels over the fire's coals, sparks that fly off it and
//! smoke that climbs away.

use iso::player::{VoxelFaces, voxel_faces};
use iso::projection::{GridPoint, ProjectionConfig, project_grid_point};
use iso::scene_order::DrawKey;
use macroquad::prelude::Color;

use crate::assets::sprites::{GlowQuad, SpriteDraw, scene_key};
use crate::effects::soft_glow;
use crate::game::config::ENTITY_LAYER;

/// Every spark and wisp of smoke alive at once, across all fires.
pub const MAX_EMBERS: usize = 160;
/// Sparks per second off one fire.
const SPARK_RATE: f64 = 4.5;
/// Wisps of smoke per second off one fire.
const SMOKE_RATE: f64 = 2.4;
/// Blocks above the ground the sparks and the smoke start from: the tip of the flames.
const FLAME_TOP: f64 = 0.42;
/// Blocks per second a spark climbs.
const SPARK_RISE: f64 = 0.85;
/// Blocks per second a wisp of smoke climbs.
const SMOKE_RISE: f64 = 0.42;
/// How far smoke leans downwind, in columns per second.
const SMOKE_DRIFT: (f64, f64) = (0.10, 0.09);
/// Alpha of a wisp of smoke as it leaves the flames; it thins out as it spreads.
const SMOKE_ALPHA: f64 = 0.42;
/// How much of its alpha smoke keeps at night, when it barely shows against the dark.
const SMOKE_AT_NIGHT: f64 = 0.55;
/// The share of its life a wisp of smoke keeps the warm light of the fire under it.
const SMOKE_WARM: f64 = 0.3;

/// The glow around a spark: `(radius as a multiple of the spark's, alpha)`.
pub(crate) const SPARK_HALO: (f64, f32) = (4.5, 0.32);
/// The tone of that glow.
const SPARK_HALO_TONE: u32 = 0xff9a3c;
/// How long the streak under a climbing spark is, as a multiple of its radius.
const SPARK_STREAK: f64 = 4.0;

/// A fire burning on a column: its cell centre in columns and the ground under it in blocks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FireSpot {
    /// Column east of the fire's cell centre, fractional.
    pub x: f64,
    /// Column south of the fire's cell centre, fractional.
    pub y: f64,
    /// Blocks above elevation zero the fire stands on.
    pub ground: f64,
    /// How strongly it lights its surroundings, as a share of a campfire's (`light` in the
    /// blueprint).
    pub light: f32,
    /// Burns at a constant strength, with no flicker.
    pub steady: bool,
}

/// The kinds of thing a fire throws off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EmberKind {
    Spark,
    Smoke,
}

/// A spark or a wisp of smoke, in world columns.
#[derive(Clone, Copy, Debug)]
struct Ember {
    kind: EmberKind,
    /// The fire it came from; it sorts in depth as that fire does, wherever it drifts.
    source: FireSpot,
    x: f64,
    y: f64,
    /// Blocks above elevation zero.
    height: f64,
    /// Columns per second it drifts along.
    vx: f64,
    vy: f64,
    age_ms: f64,
    life_ms: f64,
    phase: f64,
}

/// The sparks and smoke of every fire in view. View state: real time, never saved.
#[derive(Clone, Debug)]
pub struct Fire {
    embers: Vec<Ember>,
    rng: u64,
    spark_carry: f64,
    smoke_carry: f64,
}

impl Default for Fire {
    fn default() -> Self {
        Self::new(0xC0FF_EE15_F1AE_0001)
    }
}

impl Fire {
    /// The empty fire swarm; the scatter of what it throws off comes from `seed`.
    pub fn new(seed: u64) -> Self {
        Self {
            embers: Vec::with_capacity(MAX_EMBERS),
            rng: seed | 1,
            spark_carry: 0.0,
            smoke_carry: 0.0,
        }
    }

    /// How many sparks and wisps are in the air.
    pub fn live(&self) -> usize {
        self.embers.len()
    }

    /// Ages every spark and wisp by `elapsed_ms` of real time, drops the spent ones and lets each
    /// fire in `spots` throw off its share of new ones.
    pub fn update(&mut self, elapsed_ms: f64, spots: &[FireSpot]) {
        let elapsed = elapsed_ms.max(0.0);
        let dt = elapsed / 1000.0;
        for ember in &mut self.embers {
            ember.age_ms += elapsed;
            rise(ember, dt);
        }
        self.embers.retain(|e| e.age_ms < e.life_ms);
        if spots.is_empty() || dt <= 0.0 {
            return;
        }
        let count = spots.len() as f64;
        self.spark_carry += SPARK_RATE * count * dt;
        self.smoke_carry += SMOKE_RATE * count * dt;
        while self.spark_carry >= 1.0 {
            self.spark_carry -= 1.0;
            self.throw(EmberKind::Spark, spots);
        }
        while self.smoke_carry >= 1.0 {
            self.smoke_carry -= 1.0;
            self.throw(EmberKind::Smoke, spots);
        }
    }

    /// Queues the flames of every fire in `spots` and every spark and wisp as voxels in the scene's
    /// depth order, so they sort with the campfire sprite they belong to.
    pub fn collect(
        &self,
        spots: &[FireSpot],
        time_ms: f64,
        projection: ProjectionConfig,
        (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>),
        night: f32,
    ) {
        let box_height = projection.elevation_step.unwrap_or(projection.tile_height);
        let from = emissive.len();
        for spot in spots {
            let at = VoxelAt {
                x: spot.x,
                y: spot.y,
                height: spot.ground,
            };
            crate::effects::flame::push_fire(
                sort_key(spot, projection),
                at,
                (1.0, 1.0),
                (time_ms, spot_phase(spot)),
                projection,
                emissive,
            );
        }
        for ember in &self.embers {
            let fade = fade(ember.age_ms, ember.life_ms);
            let (size, colours) = match ember.kind {
                EmberKind::Spark => {
                    let glow = 0.6
                        + 0.4 * (ember.age_ms / 70.0 + ember.phase * std::f64::consts::TAU).sin();
                    (
                        0.02,
                        [0xffe08au32, 0xffa638, 0xe5701c].map(|c| colour(c, (fade * glow) as f32)),
                    )
                }
                EmberKind::Smoke => {
                    let grow = (ember.age_ms / ember.life_ms).clamp(0.0, 1.0);
                    (0.05 + 0.15 * grow, smoke_colours(grow, fade, night))
                }
            };
            let at = VoxelAt {
                x: ember.x,
                y: ember.y,
                height: ember.height,
            };
            let key = sort_key(&ember.source, projection);
            if ember.kind == EmberKind::Smoke {
                draws.push(voxel_draw(at, key, size, colours, projection, box_height).cloud());
                continue;
            }
            push_spark(emissive, (at, key, size), colours, projection);
        }
        crate::effects::flame::light_by_day((draws, emissive), from, night);
    }

    /// Throws one `kind` of ember off a random fire of `spots`, if there is room for it.
    fn throw(&mut self, kind: EmberKind, spots: &[FireSpot]) {
        if self.embers.len() >= MAX_EMBERS {
            return;
        }
        let spot = spots[(self.next() % spots.len() as u64) as usize];
        let scatter = self.unit() * std::f64::consts::TAU;
        let reach = self.unit() * 0.08;
        let phase = self.unit();
        let (vx, vy, life_ms) = match kind {
            EmberKind::Spark => {
                let side = self.range(-0.25, 0.25);
                (side, self.range(-0.25, 0.25), self.range(650.0, 1300.0))
            }
            EmberKind::Smoke => (
                SMOKE_DRIFT.0 * self.range(0.6, 1.4),
                SMOKE_DRIFT.1 * self.range(0.6, 1.4),
                self.range(2200.0, 3300.0),
            ),
        };
        self.embers.push(Ember {
            kind,
            source: spot,
            x: spot.x + reach * scatter.cos(),
            y: spot.y + reach * scatter.sin(),
            height: spot.ground + FLAME_TOP,
            vx,
            vy,
            age_ms: 0.0,
            life_ms,
            phase,
        });
    }

    /// A uniform in `[0, 1)`.
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A uniform in `[lo, hi)`.
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }

    /// xorshift64*, the one source of scatter the fire has.
    fn next(&mut self) -> u64 {
        let mut value = self.rng;
        value ^= value >> 12;
        value ^= value << 25;
        value ^= value >> 27;
        self.rng = value;
        value.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

/// A stable offset in `[0, 1)` for one fire, so neighbours flicker out of step.
pub(crate) fn spot_phase(spot: &FireSpot) -> f64 {
    let hash = (spot.x * 12.9898 + spot.y * 78.233).sin() * 43758.5453;
    hash - hash.floor()
}

/// Moves one ember over `dt` seconds: sparks climb quickly and waver, smoke climbs slowly and leans
/// downwind.
fn rise(ember: &mut Ember, dt: f64) {
    match ember.kind {
        EmberKind::Spark => {
            let waver = (ember.age_ms / 90.0 + ember.phase * std::f64::consts::TAU).sin();
            ember.x += (ember.vx + 0.12 * waver) * dt;
            ember.y += (ember.vy + 0.12 * waver.cos()) * dt;
            ember.height += SPARK_RISE * dt;
        }
        EmberKind::Smoke => {
            let sway = (ember.age_ms / 520.0 + ember.phase * std::f64::consts::TAU).sin();
            ember.x += (ember.vx + 0.035 * sway) * dt;
            ember.y += (ember.vy + 0.035 * sway.cos()) * dt;
            ember.height += SMOKE_RISE * dt;
        }
    }
}

/// 0 at birth and at the end of life, 1 across the middle.
pub(crate) fn fade(age_ms: f64, life_ms: f64) -> f64 {
    let edge = 350.0_f64.min(life_ms / 2.0);
    let smooth = |t: f64| t * t * (3.0 - 2.0 * t);
    let rising = smooth((age_ms / edge).clamp(0.0, 1.0));
    let falling = smooth(((life_ms - age_ms) / edge).clamp(0.0, 1.0));
    rising.min(falling)
}

/// The colours of a wisp of smoke `grow` of the way through its life at `fade` of its alpha: lit
/// warm by the flames under it at first, then a pale grey that thins out as it spreads, thinner
/// still at night.
pub(crate) fn smoke_colours(grow: f64, fade: f64, night: f32) -> [Color; 3] {
    let warm = (1.0 - grow / SMOKE_WARM).clamp(0.0, 1.0) as f32;
    let night = f64::from(night.clamp(0.0, 1.0));
    let alpha = fade * SMOKE_ALPHA * (1.0 - 0.6 * grow) * (1.0 - (1.0 - SMOKE_AT_NIGHT) * night);
    [
        (0xc2bbb4u32, 0xffc07a),
        (0xa59e97, 0xf29a58),
        (0x8a847e, 0xd97c44),
    ]
    .map(|(grey, hot)| {
        let (grey, hot) = (colour(grey, 1.0), colour(hot, 1.0));
        let mix = |a: f32, b: f32| a + (b - a) * warm;
        Color::new(
            mix(grey.r, hot.r),
            mix(grey.g, hot.g),
            mix(grey.b, hot.b),
            alpha as f32,
        )
    })
}

/// Where a voxel stands: a column point and the blocks above elevation zero.
#[derive(Clone, Copy, Debug)]
pub(crate) struct VoxelAt {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) height: f64,
}

/// Queues one spark as light, by day and by night: a soft warm halo, a short streak trailing below
/// it as it climbs and a hot point at its head, hidden by whatever stands in front. The alpha of the
/// first of `colours` is the spark's own brightness; the first is its head, the second its streak.
pub(crate) fn push_spark(
    emissive: &mut Vec<SpriteDraw>,
    (at, key, size): (VoxelAt, DrawKey, f64),
    colours: [Color; 3],
    projection: ProjectionConfig,
) {
    let glow = colours[0].a;
    if glow <= 0.0 {
        return;
    }
    let head = crate::effects::flame::screen_of(at, projection);
    let radius = (size * projection.tile_width / 2.0).max(0.8);
    let (halo_scale, halo_alpha) = SPARK_HALO;
    let halo = soft_glow::spot(head, (radius * halo_scale, radius * halo_scale), 1.0);
    emissive.push(
        SpriteDraw::glow(key, halo, colour(SPARK_HALO_TONE, glow * halo_alpha))
            .hidden_by_scene(None),
    );
    let tail = radius * SPARK_STREAK;
    let streak = vec![GlowQuad {
        corners: [
            (head.0 - radius * 0.8, head.1),
            (head.0 + radius * 0.8, head.1),
            (head.0 + radius * 0.2, head.1 + tail),
            (head.0 - radius * 0.2, head.1 + tail),
        ],
        alphas: [1.0, 1.0, 0.0, 0.0],
    }];
    let tone = |c: Color, alpha: f32| Color::new(c.r, c.g, c.b, alpha);
    emissive
        .push(SpriteDraw::glow(key, streak, tone(colours[1], glow * 0.85)).hidden_by_scene(None));
    let point = crate::effects::flame::dot(head, (radius * 0.8, radius * 0.8));
    emissive.push(SpriteDraw::glow(key, point, tone(colours[0], glow)).hidden_by_scene(None));
}

/// A voxel of `size` tiles at `at`, sorted with whatever stands on its column.
pub(crate) fn voxel_draw(
    at: VoxelAt,
    key: DrawKey,
    size: f64,
    colours: [Color; 3],
    projection: ProjectionConfig,
    box_height: f64,
) -> SpriteDraw {
    let screen = project_grid_point(GridPoint { x: at.x, y: at.y }, projection);
    let faces = shifted(
        voxel_faces(
            size,
            projection.tile_width,
            projection.tile_height,
            box_height,
        ),
        screen.x,
        screen.y - at.height * box_height,
    );
    SpriteDraw::voxel(key, faces, colours)
}

/// The depth key every flame, spark and wisp of a fire shares: exactly the sprite's own, so the
/// stable sort keeps them just after it.
pub(crate) fn sort_key(spot: &FireSpot, projection: ProjectionConfig) -> DrawKey {
    scene_key(
        spot.x,
        spot.y,
        spot.ground,
        ENTITY_LAYER,
        projection.tile_height,
    )
}

/// The faces of a voxel moved by `(x, y)`.
fn shifted(faces: VoxelFaces, x: f64, y: f64) -> VoxelFaces {
    let move_face = |face: [(f64, f64); 4]| face.map(|point| (point.0 + x, point.1 + y));
    VoxelFaces {
        top: move_face(faces.top),
        left: move_face(faces.left),
        right: move_face(faces.right),
    }
}

/// An `0xRRGGBB` colour at `alpha`.
pub(crate) fn colour(rgb: u32, alpha: f32) -> Color {
    Color::new(
        ((rgb >> 16) & 0xff) as f32 / 255.0,
        ((rgb >> 8) & 0xff) as f32 / 255.0,
        (rgb & 0xff) as f32 / 255.0,
        alpha,
    )
}

#[cfg(test)]
#[path = "fire.test.rs"]
mod tests;
