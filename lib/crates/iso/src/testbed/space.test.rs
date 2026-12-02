use super::*;
use crate::space::{ShipInput, gate_in_range};

fn setup() -> SceneSpace {
    SceneSpace::default()
}

fn staged(setup: &SceneSpace) -> (SpaceState, Vec<String>) {
    let mut state = SpaceState::new(7);
    let notes = stage_space(&mut state, setup);
    (state, notes)
}

#[test]
fn the_clock_and_the_system_are_set() {
    let (state, notes) = staged(&SceneSpace {
        system: 3,
        t: 12.5,
        ..setup()
    });
    assert!(notes.is_empty());
    assert_eq!(state.system_id(), SystemId(3));
    assert_eq!(state.time, 12.5);
}

#[test]
fn an_explicit_pose_places_the_ship_and_facing_turns_it() {
    let (state, _) = staged(&SceneSpace {
        ship: Some([10.0, 2.0, -30.0]),
        facing: Some([1.0, 0.25]),
        ..setup()
    });
    assert_eq!(state.ship.pose.position, Vec3::new(10.0, 2.0, -30.0));
    assert_eq!((state.ship.pose.yaw, state.ship.pose.pitch), (1.0, 0.25));
}

#[test]
fn without_a_place_the_ship_stays_at_the_spawn() {
    let (state, _) = staged(&setup());
    assert_eq!(state.ship.pose.position, state.system.spawn.position);
}

#[test]
fn approach_puts_the_ship_in_range_of_the_planet_with_the_prompt_up() {
    for planet in 0..3 {
        let (mut state, notes) = staged(&SceneSpace {
            approach: true,
            planet,
            t: 4.0,
            ..setup()
        });
        assert!(notes.is_empty());
        state.step(ShipInput::default(), false, 0.001);
        let id = state.approached().expect("in range");
        assert_eq!(usize::from(id.index), planet);
    }
}

#[test]
fn approach_passes_the_planet_instead_of_hitting_it() {
    let (mut state, _) = staged(&SceneSpace {
        approach: true,
        ..setup()
    });
    let planet = state.system.planets[0].clone();
    let mut closest = f32::MAX;
    for _ in 0..90 {
        state.step(ShipInput::default(), false, 1.0 / 60.0);
        let at = planet_position(&planet, state.time);
        closest = closest.min(at.distance(state.ship.pose.position));
    }
    assert!(closest > planet.radius, "the ship came within {closest}");
}

#[test]
fn a_planet_that_is_not_there_is_reported_and_the_ship_stays() {
    let (state, notes) = staged(&SceneSpace {
        approach: true,
        planet: 40,
        ..setup()
    });
    assert_eq!(notes.len(), 1);
    assert!(notes[0].contains("space.planet 40"));
    assert_eq!(state.ship.pose.position, state.system.spawn.position);
}

#[test]
fn gate_puts_the_ship_in_range_of_the_gate() {
    let (state, notes) = staged(&SceneSpace {
        gate: true,
        ..setup()
    });
    assert!(notes.is_empty());
    assert!(gate_in_range(&state.system, state.ship.pose.position));
}

#[test]
fn belt_puts_the_ship_inside_the_belt_and_reports_a_missing_one() {
    let (state, notes) = staged(&SceneSpace {
        belt: Some(0),
        ..setup()
    });
    assert!(notes.is_empty());
    assert!(state.system.belts[0].contains(state.ship.pose.position, 0.0));
    let (_, notes) = staged(&SceneSpace {
        belt: Some(9),
        ..setup()
    });
    assert!(notes[0].contains("space.belt 9"));
}

#[test]
fn staging_is_deterministic() {
    let scene = SceneSpace {
        approach: true,
        planet: 1,
        t: 9.0,
        ..setup()
    };
    let (a, _) = staged(&scene);
    let (b, _) = staged(&scene);
    assert_eq!(a.ship.pose, b.ship.pose);
}
