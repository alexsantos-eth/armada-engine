//! Meteor field seeded per 3D cell around the ship.
//!
//! Each cell near the ship is seeded once from `(system seed, cell)`, so the same seed always
//! yields the same meteors. Cells entering range spawn meteors, cells leaving range drop them.
//! Belts are dense, the rest of space is sparse, and the total is capped (nearest kept).

use super::math::{Rng, Vec3, hash3};
use super::system::StarSystem;
use std::collections::BTreeSet;
use std::f32::consts::TAU;

/// Edge length of a seeding cell.
pub const CELL_SIZE: f32 = 80.0;
/// Cells kept alive around the ship, as a radius in cells.
pub const CELL_RANGE: i32 = 2;
/// Maximum live meteors.
pub const METEOR_CAP: usize = 60;
/// Number of mesh variants (`mesh_variant` is `0..MESH_VARIANTS`).
pub const MESH_VARIANTS: u8 = 4;
const BELT_PER_CELL: f32 = 2.5;
const SPARSE_PER_CELL: f32 = 0.06;
const SPAWN_CLEAR: f32 = 80.0;
const SALT: u64 = 0x4d45_5445;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MeteorId(pub u64);

#[derive(Clone, Debug, PartialEq)]
pub struct Meteor {
    pub id: MeteorId,
    pub position: Vec3,
    pub radius: f32,
    pub mesh_variant: u8,
    pub spin_axis: Vec3,
    /// Spin in rad/s.
    pub spin_speed: f32,
    /// Current spin angle, `spin_phase + spin_speed * t`.
    pub angle: f32,
    pub spin_phase: f32,
    /// Drift in world units per second.
    pub drift: Vec3,
    /// Colour shade multiplier in `0.6..1.0`.
    pub shade: f32,
}

type Cell = (i32, i32, i32);

#[derive(Clone, Debug, Default)]
pub struct MeteorField {
    system_seed: Option<u64>,
    cells: BTreeSet<Cell>,
    meteors: Vec<Meteor>,
}

fn cell_of(p: Vec3) -> Cell {
    (
        (p.x / CELL_SIZE).floor() as i32,
        (p.y / CELL_SIZE).floor() as i32,
        (p.z / CELL_SIZE).floor() as i32,
    )
}

fn in_range(cell: Cell, center: Cell) -> bool {
    let d = (cell.0 - center.0, cell.1 - center.1, cell.2 - center.2);
    d.0 * d.0 + d.1 * d.1 + d.2 * d.2 <= CELL_RANGE * CELL_RANGE + 2
}

fn seed_cell(system: &StarSystem, cell: Cell) -> Vec<Meteor> {
    let mut rng = Rng::new(hash3(
        system.seed ^ SALT,
        i64::from(cell.0),
        i64::from(cell.1),
        i64::from(cell.2),
    ));
    let min = Vec3::new(cell.0 as f32, cell.1 as f32, cell.2 as f32) * CELL_SIZE;
    let center = min + Vec3::new(1.0, 1.0, 1.0) * (CELL_SIZE * 0.5);
    let density = system.belt_density_at(center, CELL_SIZE * 0.5);
    let expected = if density > 0.0 {
        density * BELT_PER_CELL
    } else {
        SPARSE_PER_CELL
    };
    let n = expected.floor() as u32 + u32::from(rng.unit() < expected.fract());
    let mut out = Vec::new();
    for _ in 0..n {
        let position = min
            + Vec3::new(
                rng.unit() * CELL_SIZE,
                rng.unit() * CELL_SIZE,
                rng.unit() * CELL_SIZE,
            );
        let meteor = Meteor {
            id: MeteorId(rng.next_u64()),
            position,
            radius: rng.range(2.0, 6.0),
            mesh_variant: rng.below(u32::from(MESH_VARIANTS)) as u8,
            spin_axis: rng.direction(),
            spin_speed: rng.range(-1.2, 1.2),
            angle: 0.0,
            spin_phase: rng.range(0.0, TAU),
            drift: rng.direction() * rng.range(0.0, 3.0),
            shade: rng.range(0.6, 1.0),
        };
        let clear_star = position.length() > system.star.radius + 10.0 + meteor.radius;
        let clear_spawn = position.distance(system.spawn.position) > SPAWN_CLEAR;
        if clear_star && clear_spawn {
            out.push(meteor);
        }
    }
    out
}

impl MeteorField {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn meteors(&self) -> &[Meteor] {
        &self.meteors
    }

    pub fn meteors_mut(&mut self) -> &mut [Meteor] {
        &mut self.meteors
    }

    /// Drops every meteor and seeded cell.
    pub fn clear(&mut self) {
        self.system_seed = None;
        self.cells.clear();
        self.meteors.clear();
    }

    /// Advances meteors by `dt`, then spawns/despawns cells around `ship_pos`. `t` is system time.
    pub fn update(&mut self, ship_pos: Vec3, system: &StarSystem, t: f64, dt: f32) {
        if self.system_seed != Some(system.seed) {
            self.clear();
            self.system_seed = Some(system.seed);
        }
        let center = cell_of(ship_pos);
        for m in &mut self.meteors {
            m.position += m.drift * dt;
            m.angle =
                ((f64::from(m.spin_phase) + f64::from(m.spin_speed) * t) % f64::from(TAU)) as f32;
        }
        self.meteors
            .retain(|m| in_range(cell_of(m.position), center));
        self.cells.retain(|c| in_range(*c, center));

        for dz in -CELL_RANGE..=CELL_RANGE {
            for dy in -CELL_RANGE..=CELL_RANGE {
                for dx in -CELL_RANGE..=CELL_RANGE {
                    let cell = (center.0 + dx, center.1 + dy, center.2 + dz);
                    if !in_range(cell, center) || !self.cells.insert(cell) {
                        continue;
                    }
                    for mut m in seed_cell(system, cell) {
                        if self.meteors.iter().all(|o| o.id != m.id) {
                            m.angle = m.spin_phase;
                            self.meteors.push(m);
                        }
                    }
                }
            }
        }

        if self.meteors.len() > METEOR_CAP {
            self.meteors.sort_by(|a, b| {
                let da = a.position.distance(ship_pos);
                let db = b.position.distance(ship_pos);
                da.total_cmp(&db).then(a.id.cmp(&b.id))
            });
            self.meteors.truncate(METEOR_CAP);
        }
    }
}

#[cfg(test)]
#[path = "meteors.test.rs"]
mod tests;
