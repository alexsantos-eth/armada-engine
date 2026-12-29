//! Tests for where the native HUD puts its pieces, mirroring the kit's CSS.

use super::*;

#[test]
fn on_a_desktop_the_bar_is_one_centred_row_along_the_bottom() {
    let layout = HudLayout::new(1280.0, 800.0, 12, false);
    assert_eq!(layout.slot, 54.0);
    assert_eq!(layout.slots.len(), 12);
    assert!(
        layout
            .slots
            .iter()
            .all(|slot| (slot.y - layout.slots[0].y).abs() < 1e-3)
    );
    let centre = layout.panel.x + layout.panel.w / 2.0;
    assert!((centre - 640.0).abs() < 1e-3);
    assert!((layout.panel.y + layout.panel.h - (800.0 - BOTTOM_MARGIN)).abs() < 1e-3);
    let action = layout.action.expect("a desktop has the action button");
    assert_eq!(action.w, 104.0);
    assert!((action.x + action.w - (1280.0 - ACTION_MARGIN)).abs() < 1e-3);
}

#[test]
fn slots_shrink_on_a_narrow_desktop_window() {
    let layout = HudLayout::new(600.0, 600.0, 12, false);
    assert!(layout.slot < 54.0 && layout.slot >= 30.0);
    let right = layout.panel.x + layout.panel.w;
    assert!(
        layout.panel.x >= 0.0 && right <= 600.0,
        "{:?}",
        layout.panel
    );
}

#[test]
fn on_a_portrait_phone_the_bar_climbs_to_the_top_in_rows_of_six() {
    let layout = HudLayout::new(390.0, 844.0, 12, true);
    assert_eq!(layout.slots.len(), 12);
    assert!((layout.slots[6].y - layout.slots[0].y) > layout.slot);
    assert!((layout.slots[5].y - layout.slots[0].y).abs() < 1e-3);
    assert!((layout.panel.y - TOP_MARGIN).abs() < 1e-3);
}

#[test]
fn with_touch_controls_there_is_no_action_button() {
    let layout = HudLayout::new(390.0, 844.0, 12, true);
    assert!(layout.action.is_none());
    assert!(!layout.action_hit(300.0, 700.0));
}

#[test]
fn on_a_landscape_phone_the_bar_is_one_slim_row_at_the_top() {
    let layout = HudLayout::new(844.0, 390.0, 12, true);
    assert!(
        layout
            .slots
            .iter()
            .all(|slot| (slot.y - layout.slots[0].y).abs() < 1e-3)
    );
    assert!(layout.slot <= TOUCH_ROW_SLOT.1);
    assert!((layout.panel.y - TOP_MARGIN).abs() < 1e-3);
    assert!(layout.panel.x >= 0.0 && layout.panel.x + layout.panel.w <= 844.0);
}

#[test]
fn a_point_inside_the_action_button_hits_it() {
    let layout = HudLayout::new(1280.0, 800.0, 12, false);
    let a = layout.action.expect("a desktop has the action button");
    assert!(layout.action_hit(a.x + a.w / 2.0, a.y + a.h / 2.0));
    assert!(!layout.action_hit(a.x - 5.0, a.y));
}

#[test]
fn the_compass_sits_under_the_backpack_and_the_minimap_under_the_compass() {
    for touch in [false, true] {
        let layout = HudLayout::new(1280.0, 800.0, 12, touch);
        let backpack = layout.backpack.unwrap();
        assert!((layout.compass.x + layout.compass.w - (backpack.x + backpack.w)).abs() < 1e-3);
        assert!(layout.compass.y >= backpack.y + backpack.h);
        assert!(layout.minimap.y >= layout.compass.y + layout.compass.h);
        assert!((layout.minimap.x + layout.minimap.w - (backpack.x + backpack.w)).abs() < 1e-3);
        assert!(layout.minimap.w > 0.0 && layout.minimap.w == layout.minimap.h);
    }
}

#[test]
fn the_minimap_is_smaller_with_touch_controls() {
    let desktop = HudLayout::new(1280.0, 800.0, 12, false);
    let phone = HudLayout::new(800.0, 400.0, 12, true);
    assert!(phone.minimap.w < desktop.minimap.w);
    assert!(phone.minimap.y + phone.minimap.h < 400.0);
}

#[test]
fn only_the_compass_button_is_a_compass_hit() {
    let layout = HudLayout::new(800.0, 400.0, 6, false);
    let middle = layout.compass.center();
    assert!(layout.compass_hit(middle.x, middle.y));
    assert!(!layout.compass_hit(10.0, 10.0));
    let backpack = layout.backpack.unwrap().center();
    assert!(!layout.compass_hit(backpack.x, backpack.y));
}

#[test]
fn the_clock_button_is_as_big_as_the_compass_in_the_top_left_corner() {
    for touch in [false, true] {
        let layout = HudLayout::new(1280.0, 800.0, 12, touch);
        assert_eq!(
            (layout.clock.w, layout.clock.h),
            (layout.compass.w, layout.compass.h)
        );
        assert!(layout.clock.x < 40.0 && layout.clock.y < 40.0);
        assert!(layout.dial.y >= layout.clock.y + layout.clock.h);
        assert!((layout.dial.x - layout.clock.x).abs() < 1e-3);
        assert!(layout.dial.w == layout.dial.h && layout.dial.w > 0.0);
    }
}

#[test]
fn the_wallet_sits_right_of_the_clock_button_level_with_its_middle() {
    let layout = HudLayout::new(1280.0, 800.0, 12, false);
    let (x, y) = wallet_origin(50.0, true);
    assert!(x >= layout.clock.x + layout.clock.w);
    assert!((y + 25.0 - (layout.clock.y + layout.clock.h / 2.0)).abs() < 1e-3);
}

#[test]
fn the_dial_fits_a_phone_in_landscape() {
    let phone = HudLayout::new(844.0, 390.0, 12, true);
    assert!(phone.dial.y + phone.dial.h + 24.0 < 390.0);
}

#[test]
fn only_the_clock_button_is_a_clock_hit() {
    let layout = HudLayout::new(800.0, 400.0, 6, false);
    let middle = layout.clock.center();
    assert!(layout.clock_hit(middle.x, middle.y));
    assert!(!layout.clock_hit(10.0, 10.0));
    let compass = layout.compass.center();
    assert!(!layout.clock_hit(compass.x, compass.y));
}
