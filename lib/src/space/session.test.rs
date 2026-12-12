use iso::space::Vec3;

use super::*;

fn planet() -> PlanetId {
    PlanetId {
        system: SystemId(2),
        index: 1,
    }
}

#[test]
fn landing_opens_the_world_of_the_game_seed() {
    let exit = exit_for(&[SpaceEvent::Hit, SpaceEvent::Land(planet())], 42);
    assert_eq!(exit, Some(SpaceExit::Land { world_seed: 42 }));
}

#[test]
fn nothing_but_a_landing_ends_the_flight() {
    let events = [
        SpaceEvent::Approach(planet()),
        SpaceEvent::Leave,
        SpaceEvent::Jump(SystemId(1)),
        SpaceEvent::Hit,
        SpaceEvent::Respawn,
    ];
    assert_eq!(exit_for(&events, 42), None);
    assert_eq!(exit_for(&[], 42), None);
}

#[test]
fn systems_are_named_from_one() {
    assert_eq!(system_name(SystemId(0)), "System 1");
    assert_eq!(system_name(SystemId(6)), "System 7");
}

#[test]
fn flying_up_to_a_planet_and_acting_lands_on_it() {
    let mut state = SpaceState::new(7);
    let planet = state.system.planets[0].clone();
    let at = iso::space::planet_position(&planet, state.time);
    let side = Vec3::new(planet.radius + 8.0, 0.0, 0.0);
    state.place_ship(at + side, 0.0, 0.0);
    let mut exit = None;
    for _ in 0..4 {
        let events = state.step(iso::space::ShipInput::default(), true, 0.001);
        exit = exit.or(exit_for(&events, 7));
    }
    assert_eq!(exit, Some(SpaceExit::Land { world_seed: 7 }));
}

#[test]
fn the_buttons_name_their_texts() {
    assert_eq!(Prompt::Land.label_key(), "space.land");
    assert_eq!(Prompt::Jump.label_key(), "space.jump");
}
