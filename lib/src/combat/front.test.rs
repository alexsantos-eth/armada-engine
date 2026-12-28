//! Tests for what the screen keeps of the fight.

use super::*;
use crate::combat::build::tests::catalog;

fn front(live: bool) -> Front {
    Front::new(catalog(), Combat::new(7), live)
}

#[test]
fn the_experience_bar_goes_away_after_a_while() {
    let mut front = front(true);
    assert!(!front.xp_shown());
    front.show_xp();
    front.advance(XP_SHOWN_MS - 1.0);
    assert!(front.xp_shown());
    front.advance(2.0);
    assert!(!front.xp_shown());
}

#[test]
fn a_crowd_hit_at_once_sounds_once_a_frame() {
    let mut front = front(true);
    assert!(front.first_heard(SoundEvent::RaiderHit));
    assert!(!front.first_heard(SoundEvent::RaiderHit));
    assert!(front.first_heard(SoundEvent::RaiderFall));
    front.advance(16.0);
    assert!(front.first_heard(SoundEvent::RaiderHit));
}

#[test]
fn the_menu_opens_with_a_level_only_where_raids_come() {
    for live in [true, false] {
        let mut front = front(live);
        assert!(!front.choosing());
        let _ = front.fight.hero.learn(50);
        assert_eq!(front.choosing(), live);
    }
}
