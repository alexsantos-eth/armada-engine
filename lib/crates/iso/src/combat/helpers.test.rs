//! Tests for those who live in a camp and help the player.

use super::*;
use crate::combat::ailments::Ailment;
use crate::combat::arena::Blow;
use crate::combat::arena::tests::{MEADOW, hero_at};
use crate::combat::blows::tests::{hurt_by, raid, watch};
use crate::combat::catalog::tests::content;
use crate::combat::structures::BUILD_TICKS;

const CAMP: WorldCoord = WorldCoord { x: 3, y: 0 };

/// A fight with a camp raised to `level` a few columns away, and its helpers already out.
fn camped(level: u8) -> Combat {
    let catalog = content();
    let mut combat = Combat::new(3);
    assert!(combat.build(&catalog, StructureKind::Camp, CAMP, 0));
    for _ in 1..level {
        assert!(combat.raise(&catalog, CAMP));
    }
    watch(&mut combat, BUILD_TICKS + 30);
    combat
}

fn kinds(combat: &Combat) -> Vec<HelperKind> {
    combat.helpers().iter().map(|helper| helper.kind).collect()
}

/// Steps a fight `ticks` with the player at `(x, 0)`.
fn follow(combat: &mut Combat, x: f64, ticks: u32) {
    let catalog = content();
    for _ in 0..ticks {
        combat.step(&catalog, &MEADOW, hero_at(x, 0.0));
    }
}

#[test]
fn each_level_of_a_camp_brings_one_more_and_they_leave_with_it() {
    for level in 1..=3 {
        assert_eq!(
            kinds(&camped(level)),
            HELPER_KINDS[..usize::from(level)].to_vec()
        );
    }
    let mut combat = camped(3);
    combat.retain_structures(|_| false);
    let events = watch(&mut combat, 1);
    assert!(combat.helpers().is_empty());
    let left = |event: &&CombatEvent| matches!(event, CombatEvent::HelperMoved { .. });
    assert_eq!(events.iter().filter(left).count(), 3);
}

#[test]
fn no_more_than_a_few_follow_the_player() {
    let catalog = content();
    let mut combat = Combat::new(3);
    for x in 0..4 {
        let cell = WorldCoord { x: x * 2, y: 4 };
        assert!(combat.build(&catalog, StructureKind::Camp, cell, 0));
        for _ in 1..3 {
            combat.raise(&catalog, cell);
        }
    }
    watch(&mut combat, BUILD_TICKS + 5);
    assert_eq!(combat.helpers().len(), HELPERS_MAX);
}

/// The columns from the first helper to a player at `(x, 0)`.
fn gap(combat: &Combat, x: f64) -> f64 {
    distance(combat.helpers()[0].at(), GridPoint { x, y: 0.0 })
}

#[test]
fn those_of_a_camp_come_out_each_to_its_own_spot() {
    let catalog = content();
    let mut combat = Combat::new(3);
    assert!(combat.build(&catalog, StructureKind::Camp, CAMP, 0));
    combat.raise(&catalog, CAMP);
    combat.raise(&catalog, CAMP);
    while combat.helpers().is_empty() {
        watch(&mut combat, 1);
    }
    let spots: Vec<WorldCoord> = combat
        .helpers()
        .iter()
        .map(|one| column_of(one.at()))
        .collect();
    assert_eq!(spots.len(), 3);
    assert!(spots[0] != spots[1] && spots[1] != spots[2] && spots[0] != spots[2]);
}

/// A ground of `level(x)` on every row.
struct Slope(fn(i32) -> Option<i32>);

impl ArenaGround for Slope {
    fn level_at(&self, x: i32, _: i32) -> Option<i32> {
        (self.0)(x)
    }

    fn solids_around(&self, _: WorldCoord, _: i32) -> Vec<WorldCoord> {
        Vec::new()
    }
}

/// A fight with one helper of the first trade that stands at `x` over `ground`.
fn alone_at(ground: &Slope, x: f64) -> Combat {
    let mut combat = camped(1);
    let at = GridPoint { x, y: 0.0 };
    let one = &combat.helpers[0];
    combat.helpers[0] = Helper::new(one.id, one.kind, one.camp, (ground, at));
    combat
}

#[test]
fn a_player_nearby_is_let_be_and_one_that_comes_closer_too() {
    let mut combat = camped(1);
    let still = combat.helpers()[0].at();
    let (from, to) = (still.x - FAR + 0.1, still.x - 0.8);
    for step in 0..60 {
        follow(&mut combat, from + (to - from) * f64::from(step) / 60.0, 1);
    }
    assert!(distance(still, combat.helpers()[0].at()) < 0.01, "it stays");
}

#[test]
fn it_sets_off_late_goes_slower_than_the_player_and_stops_beside_it() {
    let mut combat = camped(1);
    let from = combat.helpers()[0].at();
    let x = from.x + FAR + 2.0;
    follow(&mut combat, x, REACTS);
    assert_eq!(combat.helpers()[0].at(), from, "it has not noticed yet");
    follow(&mut combat, x, 20);
    let mut fastest: f64 = 0.0;
    for _ in 0..200 {
        let before = combat.helpers()[0].at();
        follow(&mut combat, x, 1);
        fastest = fastest.max(distance(before, combat.helpers()[0].at()));
    }
    let walk = crate::player::physics::PLAYER_STEP;
    assert!(fastest > 0.5 * walk && fastest < 0.8 * walk, "{fastest}");
    let left = gap(&combat, x);
    assert!((1.2..=STOPS + 0.1).contains(&left), "{left}");
    let body = &combat.helpers()[0].body;
    assert_eq!(body.motion, crate::player::PlayerMotionType::Idle);
}

#[test]
fn one_left_very_far_behind_turns_up_near_the_player() {
    let mut combat = camped(3);
    follow(&mut combat, 60.0, 2);
    for helper in combat.helpers() {
        let far = distance(helper.at(), GridPoint { x: 60.0, y: 0.0 });
        assert!(far > 1.0 && far < FAR + 1.0, "{far}");
    }
}

#[test]
fn it_climbs_a_block_in_its_way_like_the_player() {
    let ground = Slope(|x| Some(i32::from(x >= 2)));
    let mut combat = alone_at(&ground, 0.0);
    let catalog = content();
    let mut climbed = false;
    for _ in 0..260 {
        combat.step(&catalog, &ground, hero_at(6.0, 0.0));
        climbed |= combat.helpers()[0].body.climb.is_some();
    }
    let one = &combat.helpers()[0];
    assert!(climbed && one.level() == 1.0 && one.at().x > 3.0);
}

#[test]
fn it_bumps_into_the_player_and_into_the_others() {
    let combat = {
        let mut combat = camped(3);
        follow(&mut combat, 10.0, 300);
        combat
    };
    let spots: Vec<GridPoint> = combat.helpers().iter().map(Helper::at).collect();
    for (index, one) in spots.iter().enumerate() {
        assert!(distance(*one, GridPoint { x: 10.0, y: 0.0 }) > 0.4);
        for other in &spots[index + 1..] {
            assert!(distance(*one, *other) > 0.3, "{spots:?}");
        }
    }
}

#[test]
fn the_slinger_throws_at_the_raiders() {
    let catalog = content();
    let mut combat = raid(&[], 3);
    assert!(combat.build(&catalog, StructureKind::Camp, CAMP, 0));
    let mut thrown = false;
    let mut events = Vec::new();
    for _ in 0..500 {
        events.append(&mut watch(&mut combat, 1));
        thrown |= combat.helpers().iter().any(|helper| {
            events.iter().any(|event| {
                matches!(event, CombatEvent::Threw { at, .. } if distance(*at, helper.at()) < 0.05)
            })
        });
    }
    assert!(thrown && hurt_by(&events, Blow::Stone));
}

#[test]
fn the_healer_cures_wounds_and_ailments() {
    let mut combat = camped(2);
    combat.hero.wound(30.0);
    combat.hero.ails.catch(Ailment::Venom, 0.5, 400);
    let hurt = combat.hero.health;
    let events = watch(&mut combat, 60);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, CombatEvent::Cured { .. }))
    );
    assert!(combat.hero.health > hurt && combat.hero.ails.shown().is_none());
}

#[test]
fn the_mason_walks_to_a_cracked_structure_and_closes_it() {
    let mut combat = camped(3);
    let catalog = content();
    let cell = WorldCoord { x: -5, y: 0 };
    assert!(combat.build(&catalog, StructureKind::Barricade, cell, 0));
    watch(&mut combat, BUILD_TICKS + 1);
    let wall = combat.structures.len() - 1;
    combat.structures[wall].health *= 0.5;
    let mended = |event: &CombatEvent| *event == CombatEvent::Mended { cell };
    let mut ticks = 0;
    while !watch(&mut combat, 1).iter().any(mended) {
        ticks += 1;
        assert!(ticks < 200, "it never got there");
    }
    let mason = combat
        .helpers()
        .iter()
        .find(|one| one.kind == HelperKind::Mason);
    assert!(mason.is_some_and(|one| distance(one.at(), combat.structures[wall].at()) < 2.0));
}
