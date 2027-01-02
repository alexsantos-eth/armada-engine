//! Tests for the whole fight, played by a hand that knows nothing of its insides.

use super::*;
use crate::combat::catalog::tests::content;
use crate::combat::waves::KING_EVERY;

/// A meadow without end, with water past `shore` columns.
pub(crate) struct Meadow {
    shore: i32,
}

impl ArenaGround for Meadow {
    fn level_at(&self, x: i32, y: i32) -> Option<i32> {
        (x.abs().max(y.abs()) <= self.shore).then_some(0)
    }

    fn solids_around(&self, _: WorldCoord, _: i32) -> Vec<WorldCoord> {
        Vec::new()
    }
}

pub(crate) const MEADOW: Meadow = Meadow { shore: 1000 };

pub(crate) fn hero_at(x: f64, y: f64) -> HeroAt {
    HeroAt {
        at: GridPoint { x, y },
        level: 0.0,
        night: false,
        sky: Default::default(),
        busy: false,
        wet: false,
    }
}

/// How a game played by the bot went.
#[derive(Debug, Default)]
struct Played {
    cleared: u32,
    felled: u32,
    falls: u32,
    level: u32,
    lost: u32,
}

/// Plays until `waves` raids are cleared or `ticks` go by; `keep_away` has the bot step from the crowd.
fn play(combat: &mut Combat, waves: u32, ticks: u32, keep_away: bool) -> Played {
    let catalog = content();
    let mut at = GridPoint { x: 0.0, y: 0.0 };
    let mut played = Played::default();
    for _ in 0..ticks {
        if keep_away {
            let mut away = (-at.x * 0.02, -at.y * 0.02);
            for raider in combat.raiders().iter().filter(|raider| raider.stands()) {
                let far = distance(raider.at, at).max(0.1);
                if far < 3.0 {
                    away.0 += (at.x - raider.at.x) / (far * far);
                    away.1 += (at.y - raider.at.y) / (far * far);
                }
            }
            let size = away.0.hypot(away.1);
            if size > 0.05 {
                at.x += away.0 / size * 2.4 / 20.0;
                at.y += away.1 / size * 2.4 / 20.0;
            }
        }
        if !combat.raids.raging() && combat.sparks().list().is_empty() {
            combat.raids.hurry();
        }
        combat.step(&catalog, &MEADOW, hero_at(at.x, at.y));
        combat.choose(0);
        for event in combat.take_events() {
            match event {
                CombatEvent::RaidCleared { .. } => played.cleared += 1,
                CombatEvent::Fell { .. } => played.felled += 1,
                CombatEvent::HeroFell { .. } => played.falls += 1,
                CombatEvent::StructureFell { .. } => played.lost += 1,
                _ => {}
            }
        }
        if played.cleared >= waves {
            break;
        }
    }
    played.level = combat.hero.level;
    played
}

fn camp(combat: &mut Combat, towers: &[(StructureKind, i32, i32, u8)]) {
    let catalog = content();
    for &(kind, x, y, level) in towers {
        let cell = WorldCoord { x, y };
        assert!(combat.build(&catalog, kind, cell, 0));
        for _ in 1..level {
            assert!(combat.raise(&catalog, cell));
        }
    }
}

#[test]
fn a_player_on_the_move_clears_the_first_raids_and_grows() {
    for seed in 1..=4 {
        let played = play(&mut Combat::new(seed), 4, 20 * 600, true);
        assert_eq!(
            (played.cleared, played.falls),
            (4, 0),
            "seed {seed}: {played:?}"
        );
        assert!(played.level >= 5, "seed {seed}: {played:?}");
    }
}

#[test]
fn standing_still_with_no_camp_ends_badly() {
    let played = play(&mut Combat::new(1), 12, 20 * 900, false);
    assert!(played.falls > 0, "{played:?}");
}

#[test]
fn a_camp_holds_what_a_lone_player_does_not() {
    use StructureKind::{Beacon, BoulderTower, DartTower, ResinTotem};
    let still = play(&mut Combat::new(2), 6, 20 * 600, false);
    let mut combat = Combat::new(2);
    camp(
        &mut combat,
        &[
            (DartTower, 3, 0, 3),
            (DartTower, -3, 0, 3),
            (BoulderTower, 0, 3, 3),
            (ResinTotem, 0, -3, 3),
            (Beacon, 2, 2, 1),
        ],
    );
    let held = play(&mut combat, 6, 20 * 600, false);
    assert!(
        held.falls < still.falls.max(1),
        "{held:?} against {still:?}"
    );
    assert_eq!(held.cleared, 6, "{held:?}");
}

#[test]
fn raids_tear_down_a_camp_left_alone() {
    let mut combat = Combat::restored(3, Hero::default(), KING_EVERY * 2, Vec::new());
    camp(&mut combat, &[(StructureKind::Beacon, 4, 0, 1)]);
    let played = play(&mut combat, 1, 20 * 120, false);
    assert_eq!(played.lost, 1, "{played:?}");
    assert!(combat.structures().is_empty());
}

#[test]
fn the_same_seed_plays_the_same_fight() {
    let run = || {
        let mut combat = Combat::new(11);
        play(&mut combat, 2, 20 * 200, true);
        combat.raiders().to_vec()
    };
    assert_eq!(run(), run());
}

#[test]
fn nobody_rises_where_there_is_no_way() {
    let catalog = content();
    let mut combat = Combat::new(1);
    combat.raids.hurry();
    for _ in 0..200 {
        combat.step(&catalog, &Meadow { shore: 3 }, hero_at(0.0, 0.0));
    }
    assert_eq!(combat.standing(), 0);
    assert!(combat.raids.raging());
}

#[test]
fn a_raider_that_loses_the_trail_rises_again_nearby() {
    let catalog = content();
    let mut combat = Combat::new(1);
    combat.raids.hurry();
    for _ in 0..120 {
        combat.step(&catalog, &MEADOW, hero_at(0.0, 0.0));
    }
    assert!(combat.standing() > 0);
    for _ in 0..40 {
        combat.step(&catalog, &MEADOW, hero_at(60.0, 0.0));
    }
    assert!(combat.raiders().iter().all(|raider| raider.at.x > 40.0));
}

#[test]
fn falling_breaks_the_raid_off_and_wakes_at_the_beacon() {
    let catalog = content();
    let mut combat = Combat::restored(1, Hero::default(), 3, Vec::new());
    let cell = WorldCoord { x: 5, y: 5 };
    assert!(combat.build(&catalog, StructureKind::Beacon, cell, 0));
    assert!(
        !combat.build(&catalog, StructureKind::DartTower, cell, 0),
        "the cell is taken"
    );
    combat.raids.hurry();
    combat.step(&catalog, &MEADOW, hero_at(0.0, 0.0));
    combat.hero.wound(1000.0);
    combat.step(&catalog, &MEADOW, hero_at(0.0, 0.0));
    let events = combat.take_events();
    assert!(
        events.contains(&CombatEvent::HeroFell { wake: Some(cell) }),
        "{events:?}"
    );
    assert_eq!(combat.hero.share(), 1.0);
    assert_eq!(combat.raids.wave, 3, "the same raid comes back");
    assert!(!combat.raids.raging() && combat.raiders().is_empty());
}

#[test]
fn a_survived_raid_pays_more_by_the_beacon() {
    let spoils = |beacon: bool| {
        let catalog = content();
        let mut combat = Combat::new(1);
        if beacon {
            camp(&mut combat, &[(StructureKind::Beacon, 2, 0, 1)]);
        }
        combat.raids.phase = RaidPhase::Raid {
            waiting: Vec::new(),
            next: 0,
            lasted: 0,
        };
        combat.step(&catalog, &MEADOW, hero_at(0.0, 0.0));
        combat
            .take_events()
            .into_iter()
            .find_map(|event| match event {
                CombatEvent::RaidCleared { coins, .. } => Some(coins),
                _ => None,
            })
    };
    assert_eq!(spoils(false).map(|coins| coins * 2), spoils(true));
}

#[test]
fn a_structure_is_found_on_its_cell_until_it_is_gone() {
    let catalog = content();
    let mut combat = Combat::new(1);
    camp(
        &mut combat,
        &[
            (StructureKind::DartTower, 1, 0, 1),
            (StructureKind::DartTower, 3, 0, 1),
        ],
    );
    let stands = |combat: &Combat, x: i32| combat.structure_at(WorldCoord { x, y: 0 }).is_some();
    assert!(stands(&combat, 1) && stands(&combat, 3) && !stands(&combat, 9));
    assert!(!combat.raise(&catalog, WorldCoord { x: 8, y: 8 }));
    combat.retain_structures(|one| one.cell.x == 1);
    assert!(stands(&combat, 1) && !stands(&combat, 3));
}

#[test]
fn their_blows_leave_their_ailment_on_the_player_and_water_puts_a_burn_out() {
    let catalog = content();
    let mut combat = Combat::restored(1, Hero::default(), 5, Vec::new());
    combat.raids.hurry();
    let idle = HeroAt {
        busy: true,
        ..hero_at(0.0, 0.0)
    };
    let mut caught = std::collections::HashSet::new();
    for _ in 0..1600 {
        combat.hero.health = 100.0;
        combat.step(&catalog, &MEADOW, idle);
        for event in combat.take_events() {
            if let CombatEvent::HeroAiled { ailment } = event {
                caught.insert(ailment);
            }
        }
    }
    assert!(
        caught.contains(&Ailment::Burn) && caught.len() > 1,
        "{caught:?}"
    );
    combat.hero.ails.catch(Ailment::Burn, 1.0, 90);
    let wet = HeroAt {
        wet: true,
        ..hero_at(0.0, 0.0)
    };
    combat.step(&catalog, &MEADOW, wet);
    assert!(!combat.hero.ails.has(Ailment::Burn));
}

#[test]
fn a_called_raid_clears_the_field_and_a_stand_down_sends_everyone_away() {
    let catalog = crate::combat::catalog::tests::content();
    let mut fight = Combat::new(3);
    let muster = Muster {
        wave: 3,
        crowd: Some(4),
        kinds: [true, false, false, false],
    };
    fight.call_raid(&catalog, &muster, false);
    assert!(fight.raids.raging());
    assert_eq!(fight.raids.wave, 3);
    assert!(matches!(
        fight.take_events().as_slice(),
        [CombatEvent::RaidStarts {
            wave: 3,
            king: false
        }]
    ));
    fight.stand_down();
    assert!(!fight.raids.raging());
    assert!(fight.raiders().is_empty());
}
