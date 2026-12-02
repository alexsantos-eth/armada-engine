use super::*;
use crate::space::{CRUISE_SPEED, MAX_HULL, SHIP_RADIUS, planet_position, yaw_toward};

const DT: f32 = 1.0 / 60.0;

/// Puts the ship `dist` from planet 0 on its sunward side, facing away, so nothing moves into it.
fn near_planet(state: &mut SpaceState, dist_factor: f32) -> PlanetId {
    let p = state.system.planets[0].clone();
    let c = planet_position(&p, state.time);
    let out = Vec3::new(c.x, 0.0, c.z).normalized();
    let dist = p.radius + (p.approach_radius - p.radius) * dist_factor;
    state.place_ship(c + out * dist, yaw_toward(out.x, out.z), 0.0);
    state.meteors.clear();
    p.id
}

#[test]
fn same_seed_same_run() {
    let run = || {
        let mut s = SpaceState::new(11);
        let mut all = Vec::new();
        for i in 0..600 {
            let input = ShipInput {
                yaw: (i % 90) as f32 / 90.0 - 0.5,
                ..ShipInput::default()
            };
            all.extend(s.step(input, false, DT));
        }
        (s.ship.pose, s.meteors.meteors().to_vec(), all)
    };
    assert_eq!(run(), run());
}

#[test]
fn starts_at_spawn_facing_star() {
    let s = SpaceState::new(1);
    assert_eq!(s.system_id(), SystemId(0));
    assert_eq!(s.ship.pose.position, s.system.spawn.position);
    assert_eq!(s.ship.hull, MAX_HULL);
    assert!((s.ship.speed() - CRUISE_SPEED).abs() < 1e-3);
}

#[test]
fn ship_cannot_enter_a_planet() {
    let mut s = SpaceState::new(2);
    let p = s.system.planets[1].clone();
    let c = planet_position(&p, 0.0);
    let from = c + Vec3::new(1.0, 0.0, 0.0).normalized() * (p.approach_radius + 60.0);
    let yaw = yaw_toward(c.x - from.x, c.z - from.z);
    s.place_ship(from, yaw, 0.0);
    s.meteors.clear();
    for _ in 0..600 {
        s.ship.hull = MAX_HULL;
        s.step(ShipInput::default(), false, DT);
        let d = s.ship.pose.position.distance(planet_position(&p, s.time));
        assert!(d >= p.radius + SHIP_RADIUS - 1e-2, "inside planet: {d}");
    }
}

#[test]
fn approach_then_land() {
    let mut s = SpaceState::new(3);
    let id = near_planet(&mut s, 0.6);
    assert_eq!(
        s.step(ShipInput::default(), false, DT),
        vec![SpaceEvent::Approach(id)]
    );
    assert_eq!(s.approached(), Some(id));
    let ev = s.step(ShipInput::default(), true, DT);
    assert!(ev.contains(&SpaceEvent::Land(id)));
}

#[test]
fn leaving_emits_leave() {
    let mut s = SpaceState::new(3);
    near_planet(&mut s, 0.6);
    s.step(ShipInput::default(), false, DT);
    let p = s.system.planets[0].clone();
    let c = planet_position(&p, s.time);
    s.place_ship(c + Vec3::new(p.approach_radius * 3.0, 0.0, 0.0), 0.0, 0.0);
    assert_eq!(
        s.step(ShipInput::default(), false, DT),
        vec![SpaceEvent::Leave]
    );
}

#[test]
fn action_far_from_anything_does_nothing() {
    let mut s = SpaceState::new(3);
    assert!(s.step(ShipInput::default(), true, DT).is_empty());
}

#[test]
fn action_at_gate_jumps_to_next_system() {
    let mut s = SpaceState::new(4);
    let gate = s.system.gate.position;
    s.place_ship(gate, 0.0, 0.0);
    assert!(s.near_gate());
    let ev = s.step(ShipInput::default(), true, DT);
    assert_eq!(ev, vec![SpaceEvent::Jump(SystemId(1))]);
    assert_eq!(s.system_id(), SystemId(1));
    assert_eq!(s.ship.pose.position, s.system.spawn.position);
    assert_eq!(s.system, Galaxy::from_seed(4).system(SystemId(1)));
}

#[test]
fn hull_zero_respawns_with_full_hull() {
    let mut s = SpaceState::new(5);
    let r = s.system.star.radius;
    s.place_ship(Vec3::new(r - 1.0, 0.0, 0.0), 0.0, 0.0);
    s.ship.hull = 1;
    s.ship.invulnerable = 0.0;
    let ev = s.step(ShipInput::default(), false, DT);
    assert_eq!(ev, vec![SpaceEvent::Hit, SpaceEvent::Respawn]);
    assert_eq!(s.ship.hull, MAX_HULL);
    assert_eq!(s.ship.pose.position, s.system.spawn.position);
}

#[test]
fn star_contact_hits_once_per_invulnerability_window() {
    let mut s = SpaceState::new(5);
    let r = s.system.star.radius;
    s.place_ship(Vec3::new(r - 1.0, 0.0, 0.0), 0.0, 0.0);
    let ev = s.step(ShipInput::default(), false, DT);
    assert_eq!(ev, vec![SpaceEvent::Hit]);
    assert_eq!(s.ship.hull, MAX_HULL - 1);
    s.place_ship(Vec3::new(r - 1.0, 0.0, 0.0), 0.0, 0.0);
    assert!(s.step(ShipInput::default(), false, DT).is_empty());
    assert_eq!(s.ship.hull, MAX_HULL - 1);
}

#[test]
fn pitch_stays_clamped_in_full_state() {
    let mut s = SpaceState::new(6);
    for _ in 0..1200 {
        s.step(
            ShipInput {
                pitch: 1.0,
                ..ShipInput::default()
            },
            false,
            DT,
        );
        assert!(s.ship.pose.pitch <= crate::space::PITCH_LIMIT + 1e-5);
    }
}
