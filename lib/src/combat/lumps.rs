use iso::combat::{Shot, ShotKind, Spark};
use iso::player::voxel_faces;
use iso::projection::{GridPoint, ProjectionConfig};

use crate::assets::sprites::SpriteDraw;
use crate::effects::fire::{VoxelAt, colour};
use crate::effects::flame::{dot, push_blob, screen_of, star};
use crate::effects::soft_glow;
use crate::player::dust_view::{colours, offset};

use super::fx::{FIRE, key_of, over, push_ember};

/// The size of a stone's light and of its red-hot body, in tiles, and the body's tones, `0xRRGGBB`.
const EMBER: (f64, f64) = (0.095, 0.12);
const EMBER_TONES: [u32; 3] = [0xffd870, 0xff9a30, 0xe86a1c];
/// The size of a ball of fire, in tiles; how many flames it drags and the turn between them, in radians.
const FIREBALL: f64 = 0.085;
const TAIL: (u32, f64) = (12, 0.026);
/// The lumps of a dart from its feathers to its point: how far behind the tip, their size and their clay.
const DART: [(f64, f64, u32); 7] = [
    (0.2, 0.042, 0xe2492f),
    (0.17, 0.038, 0xf4e6c8),
    (0.135, 0.028, 0xb07a45),
    (0.105, 0.028, 0xb07a45),
    (0.075, 0.028, 0xb07a45),
    (0.042, 0.033, 0x8d95a3),
    (0.012, 0.025, 0x5d6472),
];
/// The tones of a spark by what it is worth: a common raider's, a brute's and the king's.
const SPARK_TONES: [(u32, u32); 3] = [
    (0x4fd6c4, 0xb8fff4),
    (0xf4b934, 0xfff0b8),
    (0xc9a0ff, 0xf1e4ff),
];
/// Blocks above the ground a spark floats at, how far it bobs and the ticks of a bob.
const SPARK_FLOAT: f64 = 0.16;
const SPARK_BOB: (f64, f64) = (0.05, 22.0);
/// The lights a spark drags behind on its way to the player.
const ECHOES: u32 = 3;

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
    let key = key_of(point, one.size, projection);
    SpriteDraw::voxel(key, offset(faces, x, y), colours(one.colour, one.alpha))
}

/// The way a shot flies, one long over the ground, and the blocks it climbs a column.
fn course(shot: &Shot) -> (GridPoint, f64) {
    let (dx, dy) = (shot.at.x - shot.was.x, shot.at.y - shot.was.y);
    let long = dx.hypot(dy).max(1e-6);
    (
        GridPoint {
            x: dx / long,
            y: dy / long,
        },
        (shot.height - shot.height_was) / long,
    )
}

/// The lumps of a dart `alpha` of the way between two ticks, pitched along its arc: feathers, shaft, point.
pub(crate) fn dart_lumps(shot: &Shot, alpha: f64) -> Vec<Lump> {
    let (at, height) = shot.shown(alpha);
    let (way, climb) = course(shot);
    DART.iter()
        .map(|&(back, size, colour)| Lump {
            at: GridPoint {
                x: at.x - way.x * back,
                y: at.y - way.y * back,
            },
            height: height - climb * back,
            size,
            colour,
            alpha: 1.0,
        })
        .collect()
}

/// Queues what flies `alpha` of the way between two ticks: the stone's ember or the dart; a boulder is a piece.
pub(crate) fn collect_shot(
    shot: &Shot,
    alpha: f64,
    projection: ProjectionConfig,
    (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>),
) {
    match shot.kind {
        ShotKind::Stone => {
            let (at, height) = shot.shown(alpha);
            let at = over(at, height);
            let key = key_of(at, EMBER.0 * 2.0, projection);
            push_ember((key, at), EMBER.0, FIRE, projection, emissive);
            let middle = VoxelAt {
                height: height - EMBER.1 / 2.0,
                ..at
            };
            let tones = EMBER_TONES.map(|tone| colour(tone, 1.0));
            push_blob(key, middle, EMBER.1, tones, projection, emissive);
        }
        ShotKind::Dart => {
            for one in dart_lumps(shot, alpha) {
                draws.push(lump(one, projection));
            }
        }
        ShotKind::Boulder => {}
    }
}

/// Queues a ball of fire at `ball`, `height` blocks up, with the flames it drags on its way around `hero`.
pub(crate) fn collect_fireball(
    ball: GridPoint,
    (hero, height): (GridPoint, f64),
    projection: ProjectionConfig,
    emissive: &mut Vec<SpriteDraw>,
) {
    let (dx, dy) = (ball.x - hero.x, ball.y - hero.y);
    let head = over(ball, height);
    let key = key_of(head, FIREBALL, projection);
    for step in (1..=TAIL.0).rev() {
        let share = 1.0 - f64::from(step) / f64::from(TAIL.0 + 1);
        let (sin, cos) = (-TAIL.1 * f64::from(step)).sin_cos();
        let at = GridPoint {
            x: hero.x + dx * cos - dy * sin,
            y: hero.y + dx * sin + dy * cos,
        };
        let point = over(at, height);
        let radius = FIREBALL * share * projection.tile_width / 2.0;
        let tone = colour(EMBER_TONES[if share > 0.5 { 1 } else { 2 }], share as f32);
        let flame = dot(screen_of(point, projection), (radius, radius));
        emissive.push(SpriteDraw::glow(key, flame, tone).hidden_by_scene(None));
    }
    push_ember((key, head), FIREBALL, FIRE, projection, emissive);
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
    let hop = spark.leap_height(alpha);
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
    if spark.flies() {
        for echo in 1..=ECHOES {
            let back = f64::from(echo) * 0.7;
            let point = GridPoint {
                x: at.x - (spark.at.x - spark.was.x) * back,
                y: at.y - (spark.at.y - spark.was.y) * back,
            };
            let left = size * (0.8 - 0.17 * f64::from(echo));
            push_ember(
                (key, over(point, height)),
                left,
                (light, tone),
                projection,
                emissive,
            );
        }
    }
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
