//! Staging a scene's flight: the system, the clock and where the ship starts.

use crate::space::{SpaceState, SystemId, Vec3, cos, planet_position, sin, yaw_toward};
use crate::testbed::scene::SceneSpace;

/// How deep inside its approach radius an approach placement puts the ship, as a share of it.
const APPROACH_DEPTH: f32 = 0.85;
/// How far from the planet's centre the ship's path passes, in planet radii.
const PASS_RADII: f32 = 1.7;
/// How deep inside the gate's trigger sphere the ship starts, as a share of its radius.
const GATE_DEPTH: f32 = 0.9;
/// The angle around the star where a belt placement puts the ship, radians.
const BELT_ANGLE: f32 = 0.7;

/// Puts `state` as `setup` asks and returns what it could not honour, for the report.
pub fn stage_space(state: &mut SpaceState, setup: &SceneSpace) -> Vec<String> {
    let mut notes = Vec::new();
    if SystemId(setup.system) != state.system_id() {
        state.enter(SystemId(setup.system));
    }
    state.set_time(setup.t);
    let pose = state.ship.pose;
    let (position, yaw, pitch) =
        placement(state, setup, &mut notes).unwrap_or((pose.position, pose.yaw, pose.pitch));
    let (yaw, pitch) = setup
        .facing
        .map_or((yaw, pitch), |[yaw, pitch]| (yaw, pitch));
    state.place_ship(position, yaw, pitch);
    notes
}

/// Where the first of `approach`, `gate`, `belt` and `ship` that is set puts the ship, with the
/// heading that suits it.
fn placement(
    state: &SpaceState,
    setup: &SceneSpace,
    notes: &mut Vec<String>,
) -> Option<(Vec3, f32, f32)> {
    let system = &state.system;
    if setup.approach {
        let Some(planet) = system.planets.get(setup.planet) else {
            notes.push(format!(
                "space.planet {} does not exist: the system has {} planets",
                setup.planet,
                system.planets.len()
            ));
            return None;
        };
        let at = planet_position(planet, state.time);
        let outward = Vec3::new(at.x, 0.0, at.z).normalized();
        let distance = planet.approach_radius * APPROACH_DEPTH;
        let ship = at + outward * distance;
        let share = (PASS_RADII * planet.radius / distance).min(1.0);
        let miss = yaw_toward(share, (1.0 - share * share).sqrt());
        return Some((ship, yaw_toward(-outward.x, -outward.z) + miss, 0.0));
    }
    if setup.gate {
        let gate = &system.gate;
        let outward = Vec3::new(gate.position.x, 0.0, gate.position.z).normalized();
        let ship = gate.position - outward * (gate.trigger_radius * GATE_DEPTH);
        return Some((ship, yaw_toward(outward.x, outward.z), 0.0));
    }
    if let Some(index) = setup.belt {
        let Some(belt) = system.belts.get(index) else {
            notes.push(format!(
                "space.belt {index} does not exist: the system has {} belts",
                system.belts.len()
            ));
            return None;
        };
        let radius = (belt.inner_radius + belt.outer_radius) / 2.0;
        let (s, c) = (sin(BELT_ANGLE), cos(BELT_ANGLE));
        let ship = Vec3::new(radius * c, 0.0, radius * s);
        return Some((ship, yaw_toward(-s, c), 0.0));
    }
    setup.ship.map(|[x, y, z]| {
        (
            Vec3::new(x, y, z),
            state.ship.pose.yaw,
            state.ship.pose.pitch,
        )
    })
}

#[cfg(test)]
#[path = "space.test.rs"]
mod tests;
