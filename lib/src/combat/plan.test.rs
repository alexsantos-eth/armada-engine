//! Tests for what the player chooses to build.

use super::*;
use crate::combat::build::tests::building;

#[test]
fn a_plan_goes_round_the_looks_of_its_entry() {
    let catalog = building();
    let mut plan = Plan::entry("mead_hall");
    let looks = plan.looks(&catalog);
    assert!(looks > 1);
    for _ in 0..looks {
        plan.turn(&catalog);
    }
    assert_eq!(plan, Plan::entry("mead_hall"));
    let mut tower = Plan::Defence(StructureKind::DartTower);
    tower.turn(&catalog);
    assert_eq!(tower, Plan::Defence(StructureKind::DartTower));
    assert_eq!(tower.looks(&catalog), 1);
}

#[test]
fn only_what_closes_a_perimeter_and_the_ground_go_down_in_a_line() {
    let catalog = building();
    for (plan, runs) in [
        (Plan::Defence(StructureKind::Fence), true),
        (Plan::Defence(StructureKind::Wall), true),
        (Plan::Defence(StructureKind::Gate), false),
        (Plan::Defence(StructureKind::Mine), false),
        (Plan::entry("road"), true),
        (Plan::entry("palm"), false),
        (Plan::Free("palm".to_owned()), true),
    ] {
        assert_eq!(plan.runs_on(&catalog), runs, "{plan:?}");
    }
}
