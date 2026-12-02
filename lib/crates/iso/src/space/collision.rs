//! Sphere collisions for the ship against meteors, planets and the star.
//!
//! The ship is pushed out along the contact normal and its velocity is reflected, so it cannot
//! pass through anything solid. Damage is decided by the caller (`Ship::take_hit`).

use super::math::{Vec3, forward_from};
use super::meteors::Meteor;
use super::ship::{SHIP_RADIUS, Ship};
use super::system::{StarSystem, planet_position};

/// Minimum separation speed after bouncing off a meteor.
pub const METEOR_BOUNCE_SPEED: f32 = 25.0;
const METEOR_RESTITUTION: f32 = 0.6;
const SOLID_RESTITUTION: f32 = 0.3;

/// A contact: unit `normal` pointing from the obstacle to the ship, and the closing speed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Impact {
    pub normal: Vec3,
    pub strength: f32,
}

/// Resolves the ship against one sphere; `min_bounce` is the least separation speed afterwards.
pub fn collide_sphere(
    ship: &mut Ship,
    center: Vec3,
    radius: f32,
    restitution: f32,
    min_bounce: f32,
) -> Option<Impact> {
    let offset = ship.pose.position - center;
    let dist = offset.length();
    let min_dist = radius + SHIP_RADIUS;
    if dist >= min_dist {
        return None;
    }
    let normal = if dist > 1e-4 {
        offset * (1.0 / dist)
    } else {
        -forward_from(ship.pose.yaw, ship.pose.pitch)
    };
    ship.pose.position = center + normal * min_dist;
    let closing = -ship.velocity.dot(normal);
    if closing > 0.0 {
        ship.velocity += normal * (closing * (1.0 + restitution));
    }
    let away = ship.velocity.dot(normal);
    if away < min_bounce {
        ship.velocity += normal * (min_bounce - away);
    }
    Some(Impact {
        normal,
        strength: closing.max(0.0),
    })
}

/// Ship against all meteors; returns the strongest impact, if any.
pub fn collide_meteors(ship: &mut Ship, meteors: &[Meteor]) -> Option<Impact> {
    let mut best: Option<Impact> = None;
    for m in meteors {
        let hit = collide_sphere(
            ship,
            m.position,
            m.radius,
            METEOR_RESTITUTION,
            METEOR_BOUNCE_SPEED,
        );
        if let Some(i) = hit
            && best.is_none_or(|b| i.strength > b.strength)
        {
            best = Some(i);
        }
    }
    best
}

/// Ship against all planets at time `t`; planets are solid but harmless.
pub fn collide_planets(ship: &mut Ship, system: &StarSystem, t: f64) -> Option<Impact> {
    let mut best: Option<Impact> = None;
    for p in &system.planets {
        let hit = collide_sphere(
            ship,
            planet_position(p, t),
            p.radius,
            SOLID_RESTITUTION,
            0.0,
        );
        if let Some(i) = hit
            && best.is_none_or(|b| i.strength > b.strength)
        {
            best = Some(i);
        }
    }
    best
}

/// Ship against the star; contact is solid and the caller applies damage.
pub fn collide_star(ship: &mut Ship, system: &StarSystem) -> Option<Impact> {
    collide_sphere(
        ship,
        Vec3::ZERO,
        system.star.radius,
        SOLID_RESTITUTION,
        METEOR_BOUNCE_SPEED,
    )
}

#[cfg(test)]
#[path = "collision.test.rs"]
mod tests;
