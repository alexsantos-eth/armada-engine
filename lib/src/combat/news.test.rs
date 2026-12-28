//! Tests for what the player is told they can build.

use super::*;

/// Things of the first shelf by name.
fn able(names: &[&str]) -> HashSet<(usize, String)> {
    names.iter().map(|name| (0, (*name).to_owned())).collect()
}

#[test]
fn what_they_land_with_is_no_news() {
    let mut news = BuildNews::default();
    assert!(news.advance(0.0), "it looks at once");
    news.look(able(&["fence"]));
    assert_eq!((news.fresh(), news.shaking()), (0, None));
    assert_eq!((news.able_in(0), news.able_in(1)), (1, 0));
}

#[test]
fn something_new_shakes_the_backpack_and_stays_until_seen() {
    let mut news = BuildNews::default();
    news.look(able(&["fence"]));
    news.look(able(&["fence", "wall"]));
    assert_eq!(news.fresh(), 1);
    assert_eq!(news.shaking(), Some(0.0));
    assert!(!news.advance(LOOKS_EVERY_MS / 2.0));
    let _ = news.advance(SHAKE_MS);
    assert_eq!((news.fresh(), news.shaking()), (1, None));
    news.seen();
    news.look(able(&["fence", "wall"]));
    assert_eq!(news.fresh(), 0);
}

#[test]
fn what_can_no_longer_be_built_is_forgotten_and_told_again() {
    let mut news = BuildNews::default();
    news.look(able(&[]));
    news.look(able(&["wall"]));
    news.look(able(&[]));
    assert_eq!(news.fresh(), 0);
    news.look(able(&["wall"]));
    assert_eq!(news.fresh(), 1);
    assert_eq!(
        news.shaking(),
        Some(0.0),
        "one shake for both, they came so close"
    );
    let _ = news.advance(SHAKE_REST_MS);
    news.look(able(&["wall", "gate"]));
    assert_eq!(news.shaking(), Some(0.0));
}
