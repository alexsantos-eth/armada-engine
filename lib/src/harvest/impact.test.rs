//! Tests for what a blow does to the view: which bursts are due.

use super::*;
use iso::grid::WorldCoord;
use iso::harvest::HarvestTarget;

fn tree() -> HarvestTarget {
    HarvestTarget {
        id: "tree@1,0".into(),
        anchor: WorldCoord { x: 1, y: 0 },
        blueprint: "tree".into(),
        elevation: 2,
        nearest: WorldCoord { x: 1, y: 0 },
        gap: 0.0,
        in_reach: true,
    }
}

#[test]
fn a_new_blow_queues_a_burst() {
    let mut impacts = Impacts::default();
    assert_eq!(impacts.notice(0, Some(&tree()), None, Some(0xa0703c)), None);
    assert!(impacts.take_bursts().is_empty());
    assert_eq!(
        impacts.notice(1, Some(&tree()), None, Some(0xa0703c)),
        Some(Blow::Strike)
    );
    let bursts = impacts.take_bursts();
    assert_eq!(bursts.len(), 1);
    assert_eq!(bursts[0].anchor, WorldCoord { x: 1, y: 0 });
    assert_eq!(bursts[0].elevation, 2);
    assert!(!bursts[0].felled);
    assert!(impacts.take_bursts().is_empty());
}

#[test]
fn a_felling_queues_its_own_bigger_burst() {
    let mut impacts = Impacts::default();
    assert_eq!(
        impacts.notice(0, None, Some(&tree()), Some(0xa0703c)),
        Some(Blow::Felled)
    );
    let bursts = impacts.take_bursts();
    assert_eq!(bursts.len(), 1);
    assert!(bursts[0].felled);
}

#[test]
fn a_blow_without_a_target_makes_no_sound() {
    let mut impacts = Impacts::default();
    assert_eq!(impacts.notice(1, None, None, None), None);
    assert_eq!(impacts.notice(1, Some(&tree()), None, None), None);
}
