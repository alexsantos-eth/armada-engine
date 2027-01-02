//! Tests for a single raider: its steps, its wounds and its feet.

use super::*;
use crate::combat::catalog::tests::content;
use crate::combat::field::tests::Drawn;

fn flat() -> ArenaMap {
    ArenaMap::read(
        &Drawn(vec!["00000#0", "0000000", "0011000"]),
        WorldCoord { x: 3, y: 1 },
        3,
    )
}

fn point(x: f64, y: f64) -> GridPoint {
    GridPoint { x, y }
}

fn grunt(x: i32, y: i32) -> Raider {
    Raider::risen(
        1,
        content().raider(RaiderKind::Grunt),
        WorldCoord { x, y },
        0,
        1,
    )
}

#[test]
fn it_rises_whole_with_the_toughness_of_its_raid() {
    let raider = grunt(1, 1);
    assert_eq!(raider.health, 10.0);
    assert_eq!(raider.share(), 1.0);
    assert!(raider.stands());
    assert_eq!(raider.act, RaiderAct::Rising(0));
    let (catalog, cell) = (content(), WorldCoord { x: 1, y: 1 });
    let def = catalog.raider(RaiderKind::Grunt);
    let later = Raider::risen(2, def, cell, 0, 9);
    assert!(later.health > raider.health && later.pace(def) > raider.pace(def));
}

#[test]
fn it_walks_to_its_goal_at_its_pace_and_looks_there() {
    let (catalog, map) = (content(), flat());
    let def = catalog.raider(RaiderKind::Grunt);
    let mut raider = grunt(0, 1);
    for _ in 0..20 {
        raider.age(&map);
        raider.walk(&map, def, point(6.0, 1.0));
    }
    assert!(
        (raider.at.x - def.speed).abs() < 1e-6,
        "a second at its speed"
    );
    assert!(raider.heading.x > 0.99 && raider.heading.y.abs() < 0.01);
    raider.walk(&map, def, raider.at);
    let (halfway, _) = raider.shown(0.5);
    assert!(halfway.x < raider.at.x && halfway.x > raider.was.x);
}

#[test]
fn it_slides_along_what_closes_the_way() {
    let map = flat();
    let mut raider = grunt(4, 0);
    raider.push_by(&map, 0.6, 0.2);
    assert_eq!(
        raider.at,
        point(4.0, 0.2),
        "the tree takes the step to the side"
    );
}

#[test]
fn its_feet_climb_a_step_little_by_little() {
    let map = flat();
    let mut raider = grunt(2, 1);
    raider.push_by(&map, 0.0, 0.9);
    raider.age(&map);
    assert!(raider.level > 0.0 && raider.level < 1.0);
    for _ in 0..10 {
        raider.age(&map);
    }
    assert!((raider.level - 1.0).abs() < 1e-9);
}

#[test]
fn a_hit_shoves_it_away_and_enough_of_them_fell_it() {
    let map = flat();
    let mut raider = grunt(2, 1);
    assert!(!raider.hit(6.0, point(1.0, 1.0), 0.2));
    assert_eq!(raider.hurt, HURT_TICKS);
    raider.age(&map);
    assert!(raider.at.x > 2.0);
    assert!(raider.hit(6.0, point(1.0, 1.0), 0.2));
    assert!(!raider.stands());
    assert_eq!(raider.share(), 0.0);
    assert!(
        !raider.hit(6.0, point(1.0, 1.0), 0.2),
        "the fallen take no more"
    );
}

#[test]
fn the_strongest_slow_holds_until_it_runs_out() {
    let (catalog, map) = (content(), flat());
    let def = catalog.raider(RaiderKind::Grunt);
    let mut raider = grunt(2, 1);
    let whole = raider.pace(def);
    raider.slow_down(0.5, 2);
    raider.slow_down(0.2, 9);
    assert!((raider.pace(def) - whole * 0.5).abs() < 1e-9);
    raider.age(&map);
    raider.age(&map);
    assert_eq!(raider.pace(def), whole);
}

#[test]
fn directions_are_one_long_and_a_point_has_none() {
    let way = direction(point(0.0, 0.0), point(3.0, 4.0)).unwrap();
    assert!((way.x - 0.6).abs() < 1e-9 && (way.y - 0.8).abs() < 1e-9);
    assert_eq!(direction(way, way), None);
    assert_eq!(column_of(point(1.6, -0.4)), WorldCoord { x: 2, y: 0 });
}

#[test]
fn the_beaten_fly_back_facing_who_beat_them() {
    let map = flat();
    let mut raider = grunt(2, 1);
    assert!(raider.hit(99.0, point(1.0, 1.0), 0.1));
    for _ in 0..FALL_TICKS {
        raider.age(&map);
    }
    assert!(raider.at.x > 2.6, "{:?}", raider.at);
    assert!(raider.heading.x < -0.9);
}

#[test]
fn fire_bites_until_it_goes_out_or_beats_it() {
    let mut raider = grunt(2, 1);
    raider.afflict(Ailment::Burn, 1.0, 2 * crate::combat::BURN_EVERY);
    raider.afflict(Ailment::Burn, 0.5, 90);
    let bites = (0..40).filter(|_| raider.suffer()).count();
    assert_eq!(
        (bites, raider.health, raider.ails.has(Ailment::Burn)),
        (0, 8.0, false)
    );
    raider.afflict(Ailment::Burn, 20.0, crate::combat::BURN_EVERY + 1);
    assert!((0..9).any(|_| raider.suffer()));
    assert!(!raider.stands());
    assert!(!raider.afflict(Ailment::Venom, 1.0, 30));
}

#[test]
fn bites_are_told_in_whole_points_even_after_the_last_one() {
    let mut raider = grunt(2, 1);
    raider.afflict(Ailment::Burn, 0.5, 4 * crate::combat::BURN_EVERY);
    let mut told = Vec::new();
    for _ in 0..60 {
        raider.suffer();
        told.extend(raider.tell_bites());
    }
    assert_eq!(told, [(Ailment::Burn, 1.0), (Ailment::Burn, 1.0)]);
}

#[test]
fn a_venom_slows_and_a_daze_leaves_it_staggering() {
    let map = flat();
    let catalog = content();
    let def = catalog.raider(RaiderKind::Grunt);
    let mut raider = grunt(2, 1);
    let whole = raider.pace(def);
    raider.afflict(Ailment::Venom, 0.0, 200);
    let slowed = raider.pace(def);
    assert!(slowed < whole);
    raider.act = RaiderAct::Striking(3);
    assert!(raider.afflict(Ailment::Daze, 0.0, 60));
    assert_eq!(raider.act, RaiderAct::Chasing, "it drops its swing");
    assert!(raider.reels() && raider.pace(def) < slowed);
    let goal = GridPoint {
        x: raider.at.x + 8.0,
        y: raider.at.y,
    };
    let start = raider.at;
    let mut aside: f64 = 0.0;
    for _ in 0..40 {
        raider.suffer();
        raider.walk(&map, def, goal);
        aside = aside.max((raider.at.y - start.y).abs());
    }
    assert!(aside > 0.02, "{aside}");
}

#[test]
fn a_king_shakes_a_daze_off_sooner() {
    let dazed_for = |kind: RaiderKind| {
        let mut raider = grunt(2, 1);
        raider.kind = kind;
        raider.afflict(Ailment::Daze, 0.0, 60);
        (0..90)
            .filter(|_| {
                raider.suffer();
                raider.reels()
            })
            .count()
    };
    assert!(dazed_for(RaiderKind::King) * 2 < dazed_for(RaiderKind::Grunt));
}
