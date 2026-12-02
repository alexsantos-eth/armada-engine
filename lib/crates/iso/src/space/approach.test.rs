use super::*;
use crate::space::{Galaxy, planet_position};

fn system() -> StarSystem {
    Galaxy::from_seed(5).system(SystemId(0))
}

#[test]
fn nearest_planet_within_radius_only() {
    let s = system();
    let p = &s.planets[0];
    let c = planet_position(p, 0.0);
    let near = c + Vec3::new(p.approach_radius * 0.5, 0.0, 0.0);
    assert_eq!(planet_in_range(&s, near, 0.0), Some(p.id));
    let far = c + Vec3::new(p.approach_radius + 1.0, 0.0, 0.0);
    assert_eq!(planet_in_range(&s, far, 0.0), None);
}

#[test]
fn gate_range() {
    let s = system();
    assert!(gate_in_range(&s, s.gate.position));
    assert!(!gate_in_range(&s, s.spawn.position));
}

#[test]
fn tracker_emits_transitions_once() {
    let s = system();
    let a = s.planets[0].id;
    let b = s.planets[1].id;
    let mut tr = ApproachTracker::default();
    let mut ev = Vec::new();
    tr.update(Some(a), &mut ev);
    tr.update(Some(a), &mut ev);
    assert_eq!(ev, vec![SpaceEvent::Approach(a)]);
    ev.clear();
    tr.update(Some(b), &mut ev);
    assert_eq!(ev, vec![SpaceEvent::Leave, SpaceEvent::Approach(b)]);
    ev.clear();
    tr.update(None, &mut ev);
    assert_eq!(ev, vec![SpaceEvent::Leave]);
}
