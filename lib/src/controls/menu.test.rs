use iso_engine::input::Button;
use macroquad::prelude::{KeyCode, Rect};

use super::{ControlsLayout, ControlsMenu, Edit, Gesture, Spot};
use crate::controls::Action;
use crate::controls::action::LISTED;

/// The screens the settings have to fit in.
const SCREENS: [(f32, f32); 4] = [
    (1200.0, 760.0),
    (960.0, 600.0),
    (620.0, 700.0),
    (360.0, 420.0),
];

/// The middle of `rect`.
fn middle(rect: Rect) -> (f32, f32) {
    let at = rect.center();
    (at.x, at.y)
}

/// A whole press on `point`, and what comes of it.
fn click(menu: &mut ControlsMenu, layout: &ControlsLayout, point: (f32, f32)) -> Option<Edit> {
    let down = Gesture {
        pressed: Some(point),
        ..Gesture::default()
    };
    assert_eq!(menu.settle(layout, down), None);
    let up = Gesture {
        released: Some(point),
        ..Gesture::default()
    };
    menu.settle(layout, up)
}

/// A press of `key`, and what comes of it.
fn press(menu: &mut ControlsMenu, layout: &ControlsLayout, key: KeyCode) -> Option<Edit> {
    let gesture = Gesture {
        key: Some(key),
        ..Gesture::default()
    };
    menu.settle(layout, gesture)
}

#[test]
fn every_action_is_on_some_page_inside_the_panel() {
    for (width, height) in SCREENS {
        let pages = ControlsLayout::new(width, height, 0).pages;
        let mut seen = Vec::new();
        for page in 0..pages {
            let layout = ControlsLayout::new(width, height, page);
            let panel = layout.panel;
            assert!(panel.x >= 0.0 && panel.y >= 0.0);
            assert!(panel.x + panel.w <= width && panel.y + panel.h <= height);
            for row in &layout.rows {
                assert!(row.rect.y + row.rect.h <= layout.reset.y);
                assert!(row.rect.x + row.rect.w <= panel.x + panel.w);
                assert!(!row.slots[0].overlaps(&row.slots[1]));
                seen.push(row.action);
            }
            assert_eq!(layout.arrows.is_some(), pages > 1);
        }
        assert_eq!(seen, LISTED);
    }
    assert_eq!(ControlsLayout::new(960.0, 600.0, 0).pages, 1);
}

#[test]
fn a_page_past_the_last_one_is_the_last_one() {
    let last = ControlsLayout::new(360.0, 420.0, 99);
    assert_eq!(
        last,
        ControlsLayout::new(360.0, 420.0, last.pages.saturating_sub(1))
    );
}

#[test]
fn a_button_waits_for_the_key_it_takes() {
    let layout = ControlsLayout::new(1200.0, 760.0, 0);
    let row = layout.rows[5];
    let mut menu = ControlsMenu::default();
    assert_eq!(click(&mut menu, &layout, middle(row.slots[1])), None);
    assert_eq!(menu.waiting, Some((row.action, 1)));
    assert_eq!(press(&mut menu, &layout, KeyCode::Unknown), None);
    assert_eq!(menu.waiting, Some((row.action, 1)));
    let button = Button::Key(KeyCode::Q);
    assert_eq!(
        press(&mut menu, &layout, KeyCode::Q),
        Some(Edit::Bind(row.action, 1, button))
    );
    assert_eq!(menu.waiting, None);
    assert_eq!(press(&mut menu, &layout, KeyCode::Q), None);
}

#[test]
fn escape_gives_up_the_key_and_then_closes() {
    let layout = ControlsLayout::new(1200.0, 760.0, 0);
    let mut menu = ControlsMenu::held();
    assert_eq!(press(&mut menu, &layout, KeyCode::Escape), None);
    assert_eq!(menu.waiting, None);
    assert_eq!(
        press(&mut menu, &layout, KeyCode::Escape),
        Some(Edit::Close)
    );
}

#[test]
fn backspace_leaves_the_button_empty() {
    let layout = ControlsLayout::new(1200.0, 760.0, 0);
    let mut menu = ControlsMenu::held();
    assert_eq!(
        press(&mut menu, &layout, KeyCode::Backspace),
        Some(Edit::Clear(Action::Jump, 1))
    );
}

#[test]
fn a_press_counts_only_where_it_began() {
    let layout = ControlsLayout::new(1200.0, 760.0, 0);
    let mut menu = ControlsMenu::held();
    assert_eq!(
        click(&mut menu, &layout, middle(layout.reset)),
        Some(Edit::Reset)
    );
    assert_eq!(menu.waiting, None);
    assert_eq!(
        click(&mut menu, &layout, middle(layout.close)),
        Some(Edit::Close)
    );
    let down = Gesture {
        pressed: Some(middle(layout.reset)),
        ..Gesture::default()
    };
    menu.settle(&layout, down);
    let up = Gesture {
        released: Some(middle(layout.close)),
        ..Gesture::default()
    };
    assert_eq!(menu.settle(&layout, up), None);
    assert_eq!(menu.settle(&layout, Gesture::default()), None);
}

#[test]
fn the_arrows_turn_the_page_around() {
    let layout = ControlsLayout::new(360.0, 420.0, 0);
    let [less, more] = layout.arrows.expect("there is more than one page");
    assert_eq!(layout.spot_at(middle(less)), Some(Spot::Less));
    let mut menu = ControlsMenu::default();
    click(&mut menu, &layout, middle(more));
    assert_eq!(menu.page, 1);
    click(&mut menu, &layout, middle(less));
    click(&mut menu, &layout, middle(less));
    assert_eq!(menu.page, layout.pages - 1);
}
