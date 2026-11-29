//! The shadow a fire casts: a point of light on the ground, seen from an entity near it.
//!
//! The sun's shadows are baked once per phase. A fire is close enough that its light comes from
//! a different side for every entity, so each caster near one gets a shadow of its own, laid with
//! the same volume stamps as the sun's but along the line that runs away from the flames.

use super::ShadowProjection;

/// How far a fire's light reaches over the ground, in tiles. Beyond it nothing is shaded.
pub const FIRE_SHADOW_REACH: f64 = 3.6;

/// Closest a caster is treated as being: any nearer and the direction and length blow up.
const MIN_DISTANCE: f64 = 0.7;

/// The longest a shadow can run per tile of height, in tiles. Shorter than the dawn sun's.
const MAX_STRETCH: f64 = 1.5;

/// The shortest, so a far caster still reads as lit from the side.
const MIN_STRETCH: f64 = 0.35;

/// Angle steps a direction is rounded to, in radians, so a stamp can be reused; about 3°.
const ANGLE_STEP: f64 = 0.052;

/// Ground length steps a stretch is rounded to.
const STRETCH_STEP: f64 = 0.1;

/// How a fire at `fire` (cell-centre tiles) lays the shadow of a caster standing at `foot`, or
/// `None` when the caster is out of its reach. Direction and length are rounded to coarse steps:
/// two casters of one kind in nearly the same place share a stamp.
pub fn fire_projection(foot: (f64, f64), fire: (f64, f64)) -> Option<ShadowProjection> {
    let (dx, dy) = (foot.0 - fire.0, foot.1 - fire.1);
    let distance = dx.hypot(dy);
    if distance >= FIRE_SHADOW_REACH {
        return None;
    }
    let distance = distance.max(MIN_DISTANCE);
    let angle = if dx == 0.0 && dy == 0.0 {
        0.0
    } else {
        dy.atan2(dx)
    };
    let angle = (angle / ANGLE_STEP).round() * ANGLE_STEP;
    let stretch = (2.2 / (distance + 0.6)).clamp(MIN_STRETCH, MAX_STRETCH);
    let stretch = (stretch / STRETCH_STEP).round() * STRETCH_STEP;
    Some(ShadowProjection {
        dir_x: angle.cos(),
        dir_y: angle.sin(),
        stretch,
        alpha: 1.0,
    })
}

/// How dark a fire's shadow is at `distance` tiles from the fire, `0.0..=1.0`: full over the
/// inner half of its reach, gone at the edge.
pub fn fire_shadow_strength(distance: f64) -> f64 {
    let t = ((1.0 - distance / FIRE_SHADOW_REACH) * 1.8).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
#[path = "fire.test.rs"]
mod tests;
