//! Tests for how the fight is heard and which way the player looks.

use iso::player::physics::get_player_facing;

use super::*;

#[test]
fn what_happens_far_away_is_not_heard() {
    let hero = GridPoint { x: 0.0, y: 0.0 };
    assert_eq!(loudness(hero, hero), 1.0);
    let near = loudness(GridPoint { x: 3.0, y: 0.0 }, hero);
    let far = loudness(GridPoint { x: 9.0, y: 0.0 }, hero);
    assert!(near > far && far > 0.0);
    assert_eq!(loudness(GridPoint { x: 40.0, y: 0.0 }, hero), 0.0);
}

#[test]
fn a_heading_is_the_way_its_facing_is_drawn() {
    for facing in 0..iso::player::PLAYER_FACINGS.len() {
        assert_eq!(get_player_facing(heading_of(facing)), Some(facing));
    }
}

#[test]
fn a_shaken_structure_swings_and_comes_to_rest() {
    let widest = (1..=SHAKEN_TICKS)
        .flat_map(|ticks| (0..4).map(move |step| swing_of(ticks, f64::from(step) / 4.0).abs()))
        .fold(0.0, f64::max);
    assert!(widest > 0.005 && widest <= SWING);
    assert_eq!(swing_of(0, 0.0), 0.0);
}

#[test]
fn each_shot_has_its_own_sound() {
    assert_eq!(shot_sound(ShotKind::Stone), SoundEvent::Throw);
    assert_eq!(shot_sound(ShotKind::Dart), SoundEvent::DartShot);
    assert_eq!(shot_sound(ShotKind::Boulder), SoundEvent::BoulderShot);
}
