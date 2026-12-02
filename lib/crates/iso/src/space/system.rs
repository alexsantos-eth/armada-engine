//! One star system: star, planets on circular orbits, meteor belts, a jump gate and a spawn pose.
//!
//! Units are world units and seconds. Orbits lie around the y axis. Generation lays out radial
//! slots outward from the star, so planet orbit bands (orbit ± approach radius) and belts never
//! overlap each other or the star.

use super::galaxy::SystemId;
use super::math::{Pose, Rng, Vec3, cos, sin, yaw_toward};
use std::f32::consts::TAU;

/// Unique planet id: its system plus its index there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlanetId {
    pub system: SystemId,
    pub index: u8,
}

/// Radius of the unit planet mesh in world units; `Planet::scale` is `radius / this`.
pub const PLANET_MESH_RADIUS: f32 = 10.0;
/// Radius of the jump gate trigger sphere.
pub const GATE_TRIGGER_RADIUS: f32 = 40.0;
const FIRST_ORBIT_GAP: f32 = 180.0;
const SLOT_MARGIN: f32 = 25.0;
const BELT_PAD: f32 = 40.0;
const GATE_MARGIN: f32 = 70.0;
const SPAWN_MARGIN: f32 = 140.0;
const STAR_COLORS: [[u8; 3]; 4] = [
    [255, 214, 140],
    [255, 236, 180],
    [255, 170, 110],
    [200, 220, 255],
];
const PLANET_TINTS: [[u8; 3]; 6] = [
    [255, 255, 255],
    [255, 200, 170],
    [180, 220, 255],
    [200, 255, 190],
    [255, 230, 150],
    [220, 190, 255],
];

#[derive(Clone, Debug, PartialEq)]
pub struct Star {
    pub radius: f32,
    pub color: [u8; 3],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Planet {
    pub id: PlanetId,
    pub orbit_radius: f32,
    /// Orbital angular speed in rad/s.
    pub orbit_speed: f32,
    /// Orbital angle at `t = 0`.
    pub phase: f32,
    /// Constant offset above the orbital plane.
    pub height: f32,
    pub radius: f32,
    /// Axial spin in rad/s.
    pub spin: f32,
    pub tint: [u8; 3],
    /// Mesh scale: `radius / PLANET_MESH_RADIUS`.
    pub scale: f32,
    /// Distance from the centre at which landing is offered.
    pub approach_radius: f32,
}

/// A ring-shaped meteor belt around the star.
#[derive(Clone, Debug, PartialEq)]
pub struct Belt {
    pub inner_radius: f32,
    pub outer_radius: f32,
    /// Total vertical thickness, centred on the orbital plane.
    pub thickness: f32,
    /// Meteor density factor in `(0, 1]`.
    pub density: f32,
}

impl Belt {
    /// Whether `p` lies within the belt grown by `pad` on every side.
    pub fn contains(&self, p: Vec3, pad: f32) -> bool {
        let r = (p.x * p.x + p.z * p.z).sqrt();
        r >= self.inner_radius - pad
            && r <= self.outer_radius + pad
            && p.y.abs() <= self.thickness * 0.5 + pad
    }
}

/// Portal to the next system.
#[derive(Clone, Debug, PartialEq)]
pub struct Gate {
    pub position: Vec3,
    /// Visual ring radius.
    pub radius: f32,
    /// Distance within which the jump is offered.
    pub trigger_radius: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StarSystem {
    pub id: SystemId,
    pub seed: u64,
    pub star: Star,
    pub planets: Vec<Planet>,
    pub belts: Vec<Belt>,
    pub gate: Gate,
    pub spawn: Pose,
}

enum Slot {
    Planet,
    Belt,
}

impl StarSystem {
    /// Builds the system from its own seed; pure and platform independent.
    pub fn generate(id: SystemId, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let star = Star {
            radius: rng.range(40.0, 70.0),
            color: STAR_COLORS[rng.below(STAR_COLORS.len() as u32) as usize],
        };
        let n_planets = 3 + rng.below(4) as usize;
        let n_belts = 1 + rng.below(2) as usize;
        let mut slots: Vec<Slot> = (0..n_planets).map(|_| Slot::Planet).collect();
        for _ in 0..n_belts {
            let at = 1 + rng.below(slots.len() as u32) as usize;
            slots.insert(at, Slot::Belt);
        }

        let mut cursor = star.radius + FIRST_ORBIT_GAP;
        let mut planets = Vec::new();
        let mut belts = Vec::new();
        for slot in slots {
            match slot {
                Slot::Planet => {
                    let radius = rng.range(7.0, 16.0);
                    let approach_radius = radius + rng.range(30.0, 45.0);
                    let half = approach_radius + SLOT_MARGIN;
                    let orbit_radius = cursor + half;
                    cursor = orbit_radius + half;
                    let index = planets.len() as u8;
                    planets.push(Planet {
                        id: PlanetId { system: id, index },
                        orbit_radius,
                        orbit_speed: rng.range(0.006, 0.03) * (300.0 / orbit_radius).min(1.5),
                        phase: rng.range(0.0, TAU),
                        height: rng.range(-8.0, 8.0),
                        radius,
                        spin: rng.range(0.1, 0.5),
                        tint: PLANET_TINTS[rng.below(PLANET_TINTS.len() as u32) as usize],
                        scale: radius / PLANET_MESH_RADIUS,
                        approach_radius,
                    });
                }
                Slot::Belt => {
                    let inner_radius = cursor + BELT_PAD;
                    let outer_radius = inner_radius + rng.range(90.0, 160.0);
                    cursor = outer_radius + BELT_PAD;
                    belts.push(Belt {
                        inner_radius,
                        outer_radius,
                        thickness: rng.range(50.0, 90.0),
                        density: rng.range(0.5, 1.0),
                    });
                }
            }
        }

        let gate_angle = rng.range(0.0, TAU);
        let gate_r = cursor + GATE_MARGIN;
        let gate = Gate {
            position: Vec3::new(gate_r * cos(gate_angle), 0.0, gate_r * sin(gate_angle)),
            radius: 14.0,
            trigger_radius: GATE_TRIGGER_RADIUS,
        };
        let spawn_angle = gate_angle + rng.range(0.25, 0.75) * TAU;
        let spawn_r = cursor + SPAWN_MARGIN;
        let position = Vec3::new(spawn_r * cos(spawn_angle), 0.0, spawn_r * sin(spawn_angle));
        let spawn = Pose {
            position,
            yaw: yaw_toward(-position.x, -position.z),
            pitch: 0.0,
            roll: 0.0,
        };
        Self {
            id,
            seed,
            star,
            planets,
            belts,
            gate,
            spawn,
        }
    }

    /// Outer edge of everything generated (belts and planet bands).
    pub fn extent(&self) -> f32 {
        self.gate.position.length()
    }

    /// Belt density at `p` (0 outside belts), with belts grown by `pad`.
    pub fn belt_density_at(&self, p: Vec3, pad: f32) -> f32 {
        self.belts
            .iter()
            .filter(|b| b.contains(p, pad))
            .map(|b| b.density)
            .fold(0.0, f32::max)
    }

    pub fn planet(&self, id: PlanetId) -> Option<&Planet> {
        self.planets.iter().find(|p| p.id == id)
    }
}

/// World position of `planet` at `t_seconds`.
pub fn planet_position(planet: &Planet, t_seconds: f64) -> Vec3 {
    let a = f64::from(planet.phase) + f64::from(planet.orbit_speed) * t_seconds;
    let a = (a % f64::from(TAU)) as f32;
    Vec3::new(
        planet.orbit_radius * cos(a),
        planet.height,
        planet.orbit_radius * sin(a),
    )
}

#[cfg(test)]
#[path = "system.test.rs"]
mod tests;
