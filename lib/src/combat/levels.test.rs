use super::*;
use crate::combat::catalog_of_the_game;
use iso::combat::STRUCTURE_KINDS;

fn cards(kind: StructureKind, level: u8) -> Vec<LevelCard> {
    level_cards(
        (kind, level),
        &catalog_of_the_game(),
        (&Inventory::new(8), false),
        |id| Some(id.to_owned()),
    )
}

#[test]
fn every_level_shows_with_its_sprite_and_what_it_costs() {
    let shown = cards(StructureKind::DartTower, 1);
    assert_eq!(shown.len(), 3);
    assert_eq!(shown[1].sprite, "dart_tower_2");
    assert!(shown.iter().all(|card| !card.prices.is_empty()));
    let states: Vec<_> = shown.iter().map(|card| card.state).collect();
    assert_eq!(
        states,
        [LevelState::Had, LevelState::Next, LevelState::Later]
    );
}

#[test]
fn at_the_top_there_is_no_next_level_and_a_wreck_has_none_yet() {
    let top = cards(StructureKind::DartTower, 3);
    assert!(top.iter().all(|card| card.state == LevelState::Had));
    assert_eq!(cards(StructureKind::Ship, 0)[0].state, LevelState::Next);
}

#[test]
fn every_level_of_every_structure_says_something_and_changes() {
    for kind in STRUCTURE_KINDS.into_iter().chain([StructureKind::Ship]) {
        let shown = cards(kind, 1);
        for card in &shown {
            assert!((1..=TRAITS).contains(&card.traits.len()), "{kind:?}");
            let missing = |text: &String| text.contains("levels.") || text.contains("ship.");
            assert!(!card.traits.iter().any(missing), "{:?}", card.traits);
        }
        for pair in shown.windows(2) {
            assert_ne!(pair[0].traits, pair[1].traits, "{kind:?}");
        }
    }
}

#[test]
fn the_dialog_stays_on_every_screen_with_its_columns_apart() {
    for screen in [(390.0, 844.0), (844.0, 390.0), (1280.0, 800.0)] {
        let layout = LevelsLayout::new(screen, 3);
        assert!(layout.panel.x >= 0.0 && layout.panel.y >= 0.0, "{screen:?}");
        assert!(layout.panel.right() <= screen.0 && layout.panel.bottom() <= screen.1);
        assert!(layout.columns[0].right() < layout.columns[1].x);
        assert!(layout.columns[2].bottom() < layout.raise.y);
        assert!(layout.raise.bottom() <= layout.panel.bottom());
    }
}

#[test]
fn a_press_raises_or_closes() {
    let layout = LevelsLayout::new((390.0, 844.0), 3);
    let press = |rect: Rect| layout.press_at(rect.center().x, rect.center().y);
    assert_eq!(press(layout.raise), Some(OwnedPress::Raise));
    assert_eq!(press(layout.close), Some(OwnedPress::Close));
    assert_eq!(press(layout.columns[1]), None);
    assert_eq!(layout.press_at(2.0, 2.0), Some(OwnedPress::Close));
}

#[test]
fn numbers_are_written_short() {
    assert_eq!(short(5.0), "5");
    assert_eq!(short(5.6), "5.6");
    assert_eq!(short(0.4 * 100.0), "40");
}
