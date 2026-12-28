//! Tests for the upgrade menu.

use iso::combat::UPGRADES;

use super::*;

#[test]
fn the_cards_fit_inside_the_panel_on_any_screen() {
    for (w, h) in [
        (320.0, 568.0),
        (390.0, 844.0),
        (844.0, 390.0),
        (1280.0, 800.0),
    ] {
        let layout = MenuLayout::new(w, h, 3);
        assert_eq!(layout.cards.len(), 3);
        assert!(layout.panel.x >= 0.0 && layout.panel.right() <= w);
        assert!(layout.panel.y >= 0.0 && layout.panel.bottom() <= h);
        assert!(layout.cards[2].bottom() <= layout.panel.bottom());
        assert!(layout.cards[0].y >= layout.title.bottom());
    }
}

#[test]
fn a_press_lands_on_its_card() {
    let layout = MenuLayout::new(1280.0, 800.0, 3);
    let middle = layout.cards[1].center();
    assert_eq!(layout.hit(middle.x, middle.y), Some(1));
    assert_eq!(layout.hit(2.0, 2.0), None);
}

#[test]
fn a_menu_just_opened_takes_no_press() {
    let mut menu = LevelMenu::default();
    menu.advance(true, GUARD_MS - 1.0);
    assert!(!menu.ready());
    menu.advance(true, 2.0);
    assert!(menu.ready());
    menu.advance(false, 16.0);
    assert_eq!(menu, LevelMenu::default());
}

#[test]
fn the_keys_go_round_the_cards_and_pick() {
    let mut menu = LevelMenu::default();
    assert_eq!(menu.press(MenuKey::Up, 3), None);
    assert_eq!(menu.press(MenuKey::Confirm, 3), Some(2));
    assert_eq!(menu.press(MenuKey::Down, 3), None);
    assert_eq!(menu.press(MenuKey::Confirm, 3), Some(0));
    assert_eq!(menu.press(MenuKey::Card(1), 3), Some(1));
    assert_eq!(menu.press(MenuKey::Card(2), 2), None);
    assert_eq!(menu.press(MenuKey::Confirm, 0), None);
}

#[test]
fn every_upgrade_has_its_own_picture_and_words() {
    let mut seen = Vec::new();
    for upgrade in UPGRADES {
        let icon = icon_of(upgrade);
        assert!(!seen.contains(&icon), "{upgrade:?}");
        seen.push(icon);
        let card = card_of(upgrade, 0);
        assert!(!card.name.starts_with("upgrade."), "{}", card.name);
        assert!(!card.about.starts_with("upgrade."), "{}", card.about);
        assert_ne!(card.rank, card_of(upgrade, 1).rank);
    }
}
