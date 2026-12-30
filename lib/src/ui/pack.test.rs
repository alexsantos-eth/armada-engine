//! Tests for where the mobile inventory panel puts its pieces.

use super::*;

fn inside(outer: Rect, inner: Rect) -> bool {
    inner.x >= outer.x - 0.01
        && inner.y >= outer.y - 0.01
        && inner.right() <= outer.right() + 0.01
        && inner.bottom() <= outer.bottom() + 0.01
}

#[test]
fn the_panel_sits_in_the_middle_of_the_screen() {
    let layout = PackLayout::new(390.0, 844.0, 12, 4);
    let centre = layout.panel.center();
    assert!((centre.x - 195.0).abs() < 0.5);
    assert!((centre.y - 422.0).abs() < 0.5);
}

#[test]
fn everything_fits_inside_the_panel_on_phones_of_any_size() {
    for (w, h) in [
        (320.0, 568.0),
        (390.0, 844.0),
        (844.0, 390.0),
        (1024.0, 768.0),
    ] {
        let layout = PackLayout::new(w, h, 12, 5);
        for rect in layout
            .slots
            .iter()
            .chain(&layout.tool_rows)
            .chain(&layout.build_rows)
            .chain([&layout.items, &layout.tools, &layout.build, &layout.close])
        {
            assert!(inside(layout.panel, *rect), "{w}x{h}: {rect:?}");
        }
        assert!(layout.panel.x >= 0.0 && layout.panel.right() <= w);
    }
}

#[test]
fn the_tabs_and_the_close_button_do_not_overlap() {
    let layout = PackLayout::new(320.0, 568.0, 12, 4);
    assert!(layout.items.right() <= layout.tools.x);
    assert!(layout.tools.right() <= layout.build.x);
    assert!(layout.build.right() <= layout.close.x);
}

#[test]
fn slots_make_a_grid_and_tools_make_a_list() {
    let layout = PackLayout::new(390.0, 844.0, 12, 3);
    assert_eq!(layout.slots.len(), 12);
    assert_eq!(layout.tool_rows.len(), 3);
    assert!(layout.slots[1].x > layout.slots[0].x);
    assert_eq!(layout.slots[1].y, layout.slots[0].y);
    assert!(layout.tool_rows[1].y > layout.tool_rows[0].y);
}

#[test]
fn the_panel_keeps_its_height_when_the_tab_changes() {
    // With few slots and many tools the list sets the height, and the other way round.
    let tall_list = PackLayout::new(390.0, 844.0, 4, 8);
    assert!(tall_list.panel.bottom() >= tall_list.tool_rows.last().unwrap().bottom());
    let tall_grid = PackLayout::new(390.0, 844.0, 24, 1);
    assert!(tall_grid.panel.bottom() >= tall_grid.slots.last().unwrap().bottom());
}

#[test]
fn points_land_on_what_is_under_them() {
    let layout = PackLayout::new(390.0, 844.0, 12, 4);
    let at = |rect: Rect| rect.center();
    assert_eq!(
        layout.hit(at(layout.items).x, at(layout.items).y),
        PackHit::Tab(PackTab::Items)
    );
    assert_eq!(
        layout.hit(at(layout.tools).x, at(layout.tools).y),
        PackHit::Tab(PackTab::Tools)
    );
    assert_eq!(
        layout.hit(at(layout.build).x, at(layout.build).y),
        PackHit::Tab(PackTab::Build)
    );
    let row = at(layout.build_rows[2]);
    assert_eq!(
        layout.build_press_at(row.x, row.y),
        Some(BuildPress::Row(2))
    );
    for (rect, press) in [
        (layout.build_back, BuildPress::Back),
        (layout.build_less, BuildPress::Less),
        (layout.build_more, BuildPress::More),
    ] {
        let on = at(rect);
        assert_eq!(layout.build_press_at(on.x, on.y), Some(press));
        assert!(layout.panel.contains(on));
        assert!(layout.build_rows.iter().all(|row| !row.overlaps(&rect)));
    }
    assert_eq!(layout.build_press_at(2.0, 2.0), None);
    assert_eq!(
        layout.hit(at(layout.close).x, at(layout.close).y),
        PackHit::Close
    );
    let slot = at(layout.slots[0]);
    assert_eq!(layout.hit(slot.x, slot.y), PackHit::Panel);
    assert_eq!(layout.hit(2.0, 2.0), PackHit::Outside);
}

#[test]
fn the_build_rows_shrink_to_fit_a_low_screen() {
    let low = PackLayout::new(740.0, 330.0, 6, 3);
    let last = low.build_rows[BUILD_ROWS - 1];
    assert!(last.y + last.h <= low.build_back.y);
    assert!(low.build_back.bottom() <= 330.0 - 8.0);
    assert!(last.h < PackLayout::new(740.0, 700.0, 6, 3).build_rows[0].h);
}

#[test]
fn a_list_that_does_not_fit_takes_two_columns_and_no_row_touches_another() {
    assert_eq!(list_shape(4, 700.0, (64.0, 46.0)).0, 1);
    let shape = list_shape(7, 260.0, (64.0, 46.0));
    assert_eq!(shape.0, 2);
    let area = Rect::new(10.0, 20.0, 600.0, list_height(7, shape));
    let rows = list_rows(7, area, shape);
    assert_eq!(rows.len(), 7);
    for (index, row) in rows.iter().enumerate() {
        assert!(inside(area, *row) && row.h >= 46.0);
        assert!(rows[index + 1..].iter().all(|other| !row.overlaps(other)));
    }
    assert!(list_rows(0, area, list_shape(0, 260.0, (64.0, 46.0))).is_empty());
}

#[test]
fn a_press_on_a_slot_finds_its_number() {
    let pack = PackLayout::new(800.0, 600.0, 6, 2);
    let at = pack.slots[3].center();
    assert_eq!(pack.slot_at(at.x, at.y), Some(3));
    assert_eq!(pack.slot_at(-5.0, -5.0), None);
    assert!(pack.info.y >= pack.slots[5].bottom());
}
