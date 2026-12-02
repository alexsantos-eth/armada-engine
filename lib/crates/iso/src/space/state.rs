//! `SpaceState`: galaxy, current system, ship, meteors and clock, advanced one step at a time.
//!
//! Per step: ship flight, meteors, collisions (damage, respawn), approach events, then the
//! action button (land on the approached planet, or jump through a nearby gate).

use super::approach::{ApproachTracker, SpaceEvent, gate_in_range, planet_in_range};
use super::collision::{collide_meteors, collide_planets, collide_star};
use super::galaxy::{Galaxy, SystemId};
use super::math::Vec3;
use super::meteors::MeteorField;
use super::ship::{Ship, ShipInput};
use super::system::{PlanetId, StarSystem};

/// Longest step simulated at once; bigger frames are clamped so nothing tunnels through a planet.
pub const MAX_STEP_SECS: f32 = 0.05;

#[derive(Clone, Debug)]
pub struct SpaceState {
    pub galaxy: Galaxy,
    pub system: StarSystem,
    pub ship: Ship,
    pub meteors: MeteorField,
    /// Seconds since the session started; drives planet orbits and meteor spin.
    pub time: f64,
    pub approach: ApproachTracker,
}

impl SpaceState {
    /// Starts at the spawn of the home system.
    pub fn new(galaxy_seed: u64) -> Self {
        let galaxy = Galaxy::from_seed(galaxy_seed);
        let system = galaxy.system(galaxy.home());
        let ship = Ship::new(system.spawn);
        let mut state = Self {
            galaxy,
            system,
            ship,
            meteors: MeteorField::new(),
            time: 0.0,
            approach: ApproachTracker::default(),
        };
        state
            .meteors
            .update(state.ship.pose.position, &state.system, 0.0, 0.0);
        state
    }

    pub fn system_id(&self) -> SystemId {
        self.system.id
    }

    /// The planet whose landing is currently offered.
    pub fn approached(&self) -> Option<PlanetId> {
        self.approach.current
    }

    /// Whether the jump gate is in range.
    pub fn near_gate(&self) -> bool {
        gate_in_range(&self.system, self.ship.pose.position)
    }

    /// Advances `dt` seconds and returns what happened.
    pub fn step(&mut self, input: ShipInput, action_pressed: bool, dt: f32) -> Vec<SpaceEvent> {
        let dt = dt.clamp(0.0, MAX_STEP_SECS);
        let mut events = Vec::new();
        self.time += f64::from(dt);
        self.ship.step(input, dt);
        self.meteors
            .update(self.ship.pose.position, &self.system, self.time, dt);

        let mut hit = collide_meteors(&mut self.ship, self.meteors.meteors()).is_some();
        collide_planets(&mut self.ship, &self.system, self.time);
        hit |= collide_star(&mut self.ship, &self.system).is_some();
        if hit && self.ship.take_hit() {
            events.push(SpaceEvent::Hit);
            if self.ship.hull == 0 {
                self.ship.respawn(self.system.spawn);
                events.push(SpaceEvent::Respawn);
            }
        }

        let nearby = planet_in_range(&self.system, self.ship.pose.position, self.time);
        self.approach.update(nearby, &mut events);

        if action_pressed {
            if let Some(id) = self.approach.current {
                events.push(SpaceEvent::Land(id));
            } else if self.near_gate() {
                self.jump(&mut events);
            }
        }
        events
    }

    fn jump(&mut self, events: &mut Vec<SpaceEvent>) {
        let next = self.galaxy.next(self.system.id);
        self.enter(next);
        self.approach.update(None, events);
        events.push(SpaceEvent::Jump(next));
    }

    /// Moves the ship to the spawn of system `id`, keeping its hull.
    pub fn enter(&mut self, id: SystemId) {
        self.system = self.galaxy.system(id);
        let hull = self.ship.hull;
        self.ship.respawn(self.system.spawn);
        self.ship.hull = hull;
        self.meteors.clear();
        self.meteors
            .update(self.ship.pose.position, &self.system, self.time, 0.0);
    }

    /// Sets the clock (tests, testbed scenes): the planets move to where they are at `seconds`.
    pub fn set_time(&mut self, seconds: f64) {
        self.time = seconds;
        self.refresh_meteors();
    }

    /// Places the ship (tests, testbed scenes); keeps the system unchanged.
    pub fn place_ship(&mut self, position: Vec3, yaw: f32, pitch: f32) {
        self.ship.pose.position = position;
        self.ship.pose.yaw = yaw;
        self.ship.pose.pitch = pitch;
        self.ship.velocity = self.ship.pose.forward() * self.ship.velocity.length();
        self.refresh_meteors();
    }

    /// Seeds the meteors around the ship's place at the current time.
    fn refresh_meteors(&mut self) {
        self.meteors
            .update(self.ship.pose.position, &self.system, self.time, 0.0);
    }
}

#[cfg(test)]
#[path = "state.test.rs"]
mod tests;
