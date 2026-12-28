use iso::combat::{Shot, ShotKind, Spark};
use iso::player::voxel_faces;
use iso::projection::{GridPoint, ProjectionConfig};

use crate::assets::sprites::{SpriteDraw, scene_key};
use crate::effects::fire::{VoxelAt, colour};
use crate::effects::flame::{screen_of, star};
use crate::effects::soft_glow;
use crate::game::config::ENTITY_LAYER;
use crate::player::dust_view::{colours, offset};

/// The clay of a stone, of a dart's shaft and of its point, `0xRRGGBB`.
const STONE: u32 = 0xb4b1a8;
const SHAFT: u32 = 0x9a6a3c;
const POINT: u32 = 0x4a4f5a;
/// The tones of a spark by what it is worth: a common raider's, a brute's and the king's.
const SPARK_TONES: [(u32, u32); 3] = [
    (0x4fd6c4, 0xb8fff4),
    (0xf4b934, 0xfff0b8),
    (0xc9a0ff, 0xf1e4ff),
];
/// Blocks above the ground a spark floats at, how far it bobs and the ticks of a bob.
const SPARK_FLOAT: f64 = 0.16;
const SPARK_BOB: (f64, f64) = (0.05, 22.0);

/// A round lump of clay in the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Lump {
    pub(crate) at: GridPoint,
    /// Its height in blocks over elevation zero.
    pub(crate) height: f64,
    /// Its side as a share of a tile.
    pub(crate) size: f64,
    pub(crate) colour: u32,
    pub(crate) alpha: f64,
}

/// The draw of a lump, sorted where it is over the ground.
pub(crate) fn lump(one: Lump, projection: ProjectionConfig) -> SpriteDraw {
    let point = VoxelAt {
        x: one.at.x + 0.5,
        y: one.at.y + 0.5,
        height: one.height,
    };
    let (x, y) = screen_of(point, projection);
    let faces = voxel_faces(
        one.size,
        projection.tile_width,
        projection.tile_height,
        projection.elevation_step.unwrap_or(projection.tile_height),
    );
    let key = scene_key(
        point.x,
        point.y,
        one.height,
        ENTITY_LAYER,
        projection.tile_height,
    );
    SpriteDraw::voxel(key, offset(faces, x, y), colours(one.colour, one.alpha))
}

/// The lumps of a stone or a dart `alpha` of the way between two ticks; a boulder is drawn from its piece.
pub(crate) fn shot_lumps(shot: &Shot, alpha: f64) -> Vec<Lump> {
    let (at, height) = shot.shown(alpha);
    let one = |back: f64, size: f64, colour: u32| {
        let (dx, dy) = (shot.at.x - shot.was.x, shot.at.y - shot.was.y);
        let long = dx.hypot(dy).max(1e-6);
        Lump {
            at: GridPoint {
                x: at.x - dx / long * back,
                y: at.y - dy / long * back,
            },
            height,
            size,
            colour,
            alpha: 1.0,
        }
    };
    match shot.kind {
        ShotKind::Stone => vec![one(0.0, 0.12, STONE), one(0.14, 0.07, STONE)],
        ShotKind::Dart => vec![
            one(0.27, 0.05, SHAFT),
            one(0.18, 0.05, SHAFT),
            one(0.09, 0.05, SHAFT),
            one(0.0, 0.075, POINT),
        ],
        ShotKind::Boulder => Vec::new(),
    }
}

/// The step of [`SPARK_TONES`] a spark worth `worth` is drawn with.
pub(crate) const fn spark_step(worth: u32) -> usize {
    match worth {
        0..=4 => 0,
        5..=19 => 1,
        _ => 2,
    }
}

/// Queues a spark: its bead with the scene and its glint with the glows.
pub(crate) fn collect_spark(
    spark: &Spark,
    alpha: f64,
    projection: ProjectionConfig,
    (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>),
) {
    let step = spark_step(spark.worth);
    let (tone, light) = SPARK_TONES[step];
    let age = f64::from(spark.age) + alpha;
    let hop = (1.0 - age / 8.0).max(0.0) * 0.35;
    let bob = (age / SPARK_BOB.1 * std::f64::consts::TAU + spark.was.x).sin() * SPARK_BOB.0;
    let at = GridPoint {
        x: spark.was.x + (spark.at.x - spark.was.x) * alpha,
        y: spark.was.y + (spark.at.y - spark.was.y) * alpha,
    };
    let size = 0.1 + 0.035 * step as f64;
    let height = spark.level + SPARK_FLOAT + bob + hop;
    let bead = lump(
        Lump {
            at,
            height,
            size,
            colour: tone,
            alpha: 1.0,
        },
        projection,
    );
    let key = bead.key;
    draws.push(bead);
    let centre = screen_of(
        VoxelAt {
            x: at.x + 0.5,
            y: at.y + 0.5,
            height: height + size * 0.5,
        },
        projection,
    );
    let radius = size * projection.tile_width;
    let halo = soft_glow::spot(centre, (radius * 1.6, radius * 1.6), 1.0);
    emissive.push(SpriteDraw::glow(key, halo, colour(tone, 0.28)).hidden_by_scene(None));
    let twinkle = 0.55 + 0.35 * (age / 5.0 + spark.was.y).sin();
    let glint = star(centre, radius * twinkle, 0.4);
    emissive.push(SpriteDraw::glow(key, glint, colour(light, 0.9)).hidden_by_scene(None));
}

#[cfg(test)]
#[path = "lumps.test.rs"]
mod tests;
