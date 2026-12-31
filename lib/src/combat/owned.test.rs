use super::*;

const PHONE: (f32, f32) = (390.0, 844.0);

fn owned(id: &str, level: u8) -> Owned {
    Owned {
        id: id.to_owned(),
        cell: WorldCoord { x: 3, y: 4 },
        ground: 1,
        blueprint: "dart_tower_1".to_owned(),
        size: (2, 1),
        stands: Some((StructureKind::DartTower, level)),
    }
}

#[test]
fn the_buttons_go_over_it_side_by_side() {
    let both = OwnedLayout::over((200.0, 400.0), (true, true), PHONE);
    let (raise, raze) = (both.raise.unwrap(), both.raze.unwrap());
    assert!(raise.right() < raze.x && raise.bottom() < 400.0);
    assert!((raise.x + raze.right() - 400.0).abs() < 0.01);
    let one = OwnedLayout::over((200.0, 400.0), (false, true), PHONE);
    assert!(one.raise.is_none() && (one.raze.unwrap().center().x - 200.0).abs() < 0.01);
    assert_eq!(both.blocks().count(), 2);
}

#[test]
fn the_ship_gets_no_button_to_destroy_it() {
    let ship = OwnedLayout::over((200.0, 400.0), (true, false), PHONE);
    assert!(ship.raze.is_none() && ship.raise.is_some());
    assert_eq!(ship.blocks().count(), 1);
    let at = ship.raise.unwrap().center();
    assert_eq!(ship.press_at(at.x, at.y), Some(OwnedPress::Open));
}

#[test]
fn the_buttons_never_leave_the_screen_nor_cover_its_corners() {
    for head in [(-50.0, -90.0), (900.0, 2000.0)] {
        let layout = OwnedLayout::over(head, (true, true), PHONE);
        for rect in layout.blocks() {
            assert!(rect.x >= EDGE && rect.right() <= PHONE.0 - EDGE + 0.01);
            assert!(rect.y >= EDGE_TOP && rect.bottom() <= PHONE.1 - EDGE + 0.01);
        }
    }
}

#[test]
fn a_press_opens_its_levels_or_destroys_it() {
    let layout = OwnedLayout::over((200.0, 400.0), (true, true), PHONE);
    let press = |rect: Rect| layout.press_at(rect.center().x, rect.center().y);
    assert_eq!(press(layout.raise.unwrap()), Some(OwnedPress::Open));
    assert_eq!(press(layout.raze.unwrap()), Some(OwnedPress::Raze));
    assert_eq!(layout.press_at(5.0, 5.0), None);
}

#[test]
fn the_buttons_wait_until_the_player_settles_beside_one() {
    let mut hands = OwnedHands::default();
    hands.come_to(Some(owned("a", 1)));
    assert_eq!(hands.shown_ms(), None);
    hands.advance(SETTLES_MS + 5.0);
    hands.come_to(Some(owned("a", 1)));
    assert!(hands.shown_ms().is_some());
    hands.come_to(Some(owned("b", 1)));
    assert_eq!(hands.shown_ms(), None);
    hands.advance(SETTLES_MS + 5.0);
    hands.menu = Some(LevelMenu::default());
    hands.come_to(None);
    assert!(hands.menu.is_none() && hands.shown_ms().is_none());
}

#[test]
fn raising_it_closes_its_dialog() {
    let mut hands = OwnedHands::default();
    hands.come_to(Some(owned("a", 1)));
    hands.menu = Some(LevelMenu::default());
    hands.come_to(Some(owned("a", 1)));
    assert!(hands.menu.is_some());
    hands.come_to(Some(owned("a", 2)));
    assert!(hands.menu.is_none());
}

#[test]
fn the_middle_of_a_wide_one_is_between_its_cells() {
    let middle = owned("a", 1).middle();
    assert_eq!((middle.x, middle.y), (3.5, 4.0));
    assert!(!owned("a", 1).is_ship());
}
