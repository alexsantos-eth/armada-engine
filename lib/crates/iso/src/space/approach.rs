//! Proximity to planets and the gate, and the events the minigame emits.

use super::galaxy::SystemId;
use super::math::Vec3;
use super::system::{PlanetId, StarSystem, planet_position};

/// What happened during a step; the client reacts with sound, HUD and scene changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpaceEvent {
    /// Entered the approach radius of a planet (landing is offered).
    Approach(PlanetId),
    /// Left the approach radius.
    Leave,
    /// The action was pressed while approaching a planet.
    Land(PlanetId),
    /// The ship jumped through the gate into this system.
    Jump(SystemId),
    /// The ship lost a hull point.
    Hit,
    /// Hull reached zero; the ship is back at spawn with a full hull.
    Respawn,
}

/// The nearest planet whose approach radius contains `ship_pos` at time `t`.
pub fn planet_in_range(system: &StarSystem, ship_pos: Vec3, t: f64) -> Option<PlanetId> {
    system
        .planets
        .iter()
        .map(|p| (p, planet_position(p, t).distance(ship_pos)))
        .filter(|(p, d)| *d <= p.approach_radius)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(p, _)| p.id)
}

/// Whether the gate trigger sphere contains `ship_pos`.
pub fn gate_in_range(system: &StarSystem, ship_pos: Vec3) -> bool {
    system.gate.position.distance(ship_pos) <= system.gate.trigger_radius
}

/// Remembers the approached planet to emit `Approach` / `Leave` on changes only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ApproachTracker {
    pub current: Option<PlanetId>,
}

impl ApproachTracker {
    /// Updates from the new nearest planet and pushes the transition events.
    pub fn update(&mut self, now: Option<PlanetId>, events: &mut Vec<SpaceEvent>) {
        if now == self.current {
            return;
        }
        if self.current.is_some() {
            events.push(SpaceEvent::Leave);
        }
        if let Some(id) = now {
            events.push(SpaceEvent::Approach(id));
        }
        self.current = now;
    }
}

#[cfg(test)]
#[path = "approach.test.rs"]
mod tests;
