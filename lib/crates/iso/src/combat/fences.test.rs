use super::*;
use crate::combat::arena::tests::{MEADOW, hero_at};
use crate::combat::catalog::tests::{content, world_entities};
use crate::combat::{ArenaGround, Hero, RaiderAct, STRUCTURE_KINDS};

fn cell(x: i32, y: i32) -> WorldCoord {
    WorldCoord { x, y }
}

/// Meadow, or a corridor one column wide along y = 0.
struct Corridor;

impl ArenaGround for Corridor {
    fn level_at(&self, _: i32, y: i32) -> Option<i32> {
        (y == 0).then_some(0)
    }

    fn solids_around(&self, _: WorldCoord, _: i32) -> Vec<WorldCoord> {
        Vec::new()
    }
}

/// Closes the ring of cells `radius` columns around the origin with `kind`, but for `gaps`.
fn ring(combat: &mut Combat, kind: StructureKind, radius: i32, gaps: &[WorldCoord]) {
    let catalog = content();
    for x in -radius..=radius {
        for y in -radius..=radius {
            let edge = x.abs().max(y.abs()) == radius;
            if edge && !gaps.contains(&cell(x, y)) {
                assert!(combat.build(&catalog, kind, cell(x, y), 0));
            }
        }
    }
}

/// The nearest a raider on its feet comes to the origin in `ticks` and the bars left.
fn siege(combat: &mut Combat, ground: &impl ArenaGround, ticks: u32) -> (f64, usize) {
    let catalog = content();
    let mut nearest = f64::MAX;
    for _ in 0..ticks {
        combat.hero.health = combat.hero.full_health();
        combat.step(&catalog, ground, hero_at(0.0, 0.0));
        for raider in combat.raiders().iter().filter(|raider| raider.stands()) {
            if !matches!(raider.act, RaiderAct::Rising(_)) {
                nearest = nearest.min(raider.at.x.abs().max(raider.at.y.abs()));
            }
        }
    }
    (nearest, combat.structures().len())
}

#[test]
fn a_fence_joins_the_ones_beside_it() {
    let catalog = content();
    let mut combat = Combat::new(1);
    combat.build(&catalog, StructureKind::Fence, cell(0, 0), 0);
    assert_eq!(combat.stand_on(cell(0, 0)), Stand::default());
    combat.build(&catalog, StructureKind::Fence, cell(1, 0), 0);
    combat.build(&catalog, StructureKind::Wall, cell(0, -1), 0);
    combat.build(&catalog, StructureKind::DartTower, cell(-1, 0), 0);
    let stand = combat.stand_on(cell(0, 0));
    assert_eq!((stand.joins, stand.stone), (0b1001, true));
    let base = &catalog.level(StructureKind::Fence, 1).unwrap().blueprint;
    assert_eq!(
        stood_blueprint(StructureKind::Fence, base, stand),
        "fence_1_9"
    );
}

#[test]
fn a_gate_follows_the_fence_it_is_in() {
    let gate = |joins, stone, open| {
        stood_blueprint(
            StructureKind::Gate,
            "gate_1_x",
            Stand { joins, stone, open },
        )
    };
    assert_eq!(gate(0, false, false), "gate_1_x");
    assert_eq!(gate(0b0101, true, false), "gate_2_x");
    assert_eq!(gate(0b1010, false, true), "gate_1_y_open");
}

#[test]
fn every_way_of_standing_is_an_entity_and_tells_its_structure() {
    let (catalog, entities) = (content(), world_entities());
    for kind in STRUCTURE_KINDS {
        for def in &catalog.structure(kind).levels {
            for blueprint in stood_blueprints(kind, &def.blueprint) {
                assert!(entities.entities.iter().any(|one| one.id == blueprint));
                assert!(stands_as(kind, &def.blueprint, &blueprint));
                assert_eq!(catalog.of_blueprint(&blueprint).unwrap().0, kind);
            }
        }
    }
    assert_eq!(catalog.of_blueprint("fence_1_16"), None);
    assert_eq!(catalog.of_blueprint("fence_3"), None);
}

#[test]
fn raiders_go_round_a_fence_with_a_gap_and_leave_it_alone() {
    let mut combat = Combat::restored(5, Hero::default(), 1, Vec::new());
    ring(
        &mut combat,
        StructureKind::Fence,
        3,
        &[cell(3, 0), cell(-3, 0)],
    );
    let built = combat.structures().len();
    combat.raids.hurry();
    let (nearest, left) = siege(&mut combat, &MEADOW, 700);
    assert!(nearest < 2.0, "someone came in: {nearest}");
    assert_eq!(left, built);
}

#[test]
fn raiders_break_a_fence_that_closes_every_way() {
    let mut combat = Combat::restored(5, Hero::default(), 1, Vec::new());
    ring(&mut combat, StructureKind::Fence, 3, &[]);
    let built = combat.structures().len();
    combat.raids.hurry();
    let (nearest, left) = siege(&mut combat, &MEADOW, 200);
    assert!(nearest > 3.0, "nobody crosses it whole: {nearest}");
    assert_eq!(left, built);
    let (_, left) = siege(&mut combat, &MEADOW, 1500);
    assert!(left < built, "it comes down in the end");
}

#[test]
fn a_shut_gate_bars_the_way_like_a_fence() {
    let catalog = content();
    let mut combat = Combat::restored(5, Hero::default(), 1, Vec::new());
    for x in [-3, 3] {
        combat.build(&catalog, StructureKind::Gate, cell(x, 0), 0);
    }
    combat.raids.hurry();
    let (nearest, _) = siege(&mut combat, &Corridor, 160);
    assert!(nearest > 3.0, "{nearest}");
}
