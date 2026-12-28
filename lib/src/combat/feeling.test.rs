//! Tests for how the player's ailments reach the lens.

use super::*;
use iso::combat::Ailment;

#[test]
fn a_healthy_player_sees_clear() {
    let mut feeling = Feeling::default();
    feeling.advance(&Hero::default(), 16.0);
    let [burn, venom, daze, clock] = feeling.lens();
    assert_eq!([burn, venom, daze], [0.0; 3]);
    assert!(clock > 0.0);
}

#[test]
fn an_ailment_comes_on_and_leaves_without_a_jump() {
    let mut hero = Hero::default();
    hero.ails.catch(Ailment::Daze, 0.0, 400);
    for _ in 0..20 {
        hero.age();
    }
    let mut feeling = Feeling::default();
    feeling.advance(&hero, 16.0);
    let first = feeling.lens()[2];
    assert!(first > 0.0 && first < 0.1, "{first}");
    for _ in 0..60 {
        feeling.advance(&hero, 16.0);
    }
    assert_eq!(feeling.lens()[2], 1.0);
    hero.ails.clear();
    feeling.advance(&hero, 16.0);
    assert!(feeling.lens()[2] > 0.9);
    for _ in 0..60 {
        feeling.advance(&hero, 16.0);
    }
    assert_eq!(feeling.lens()[2], 0.0);
}

#[test]
fn its_clock_starts_over() {
    let mut feeling = Feeling::default();
    for _ in 0..100 {
        feeling.advance(&Hero::default(), 1000.0);
    }
    assert!(feeling.lens()[3] < CLOCK_TURN);
}
