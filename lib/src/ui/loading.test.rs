use super::{backpack_hop, cover_rect, loading_layout, step};

#[test]
fn the_pieces_are_centred_on_the_screen() {
    let layout = loading_layout(800.0, 600.0, 0.5);
    for rect in [layout.backpack, layout.bar] {
        assert!((rect.x + rect.w / 2.0 - 400.0).abs() < 0.01);
    }
    assert!(layout.backpack.y + layout.backpack.h < layout.bar.y);
    assert!(layout.bar.y + layout.bar.h < layout.label_top);
}

#[test]
fn the_fill_grows_with_the_share_and_stays_inside_the_bar() {
    let empty = loading_layout(800.0, 600.0, 0.0);
    let half = loading_layout(800.0, 600.0, 0.5);
    let full = loading_layout(800.0, 600.0, 1.0);
    assert_eq!(empty.fill.w, 0.0);
    assert!((half.fill.w * 2.0 - full.fill.w).abs() < 0.01);
    assert!(full.fill.x + full.fill.w <= full.bar.x + full.bar.w);
    assert_eq!(loading_layout(800.0, 600.0, 7.0), full);
}

#[test]
fn the_backpack_only_hops_upwards() {
    for step in 0..100 {
        let hop = backpack_hop(f64::from(step) * 0.05);
        assert!((-8.0..=0.0).contains(&hop));
    }
}

#[test]
fn the_backdrop_covers_the_screen_whatever_its_shape() {
    for (width, height) in [(1280.0, 720.0), (390.0, 844.0), (800.0, 800.0)] {
        let cover = cover_rect(width, height, 16.0 / 9.0);
        assert!(cover.x <= 0.01 && cover.y <= 0.01);
        assert!(cover.x + cover.w >= width - 0.01 && cover.y + cover.h >= height - 0.01);
        assert!((cover.w / cover.h - 16.0 / 9.0).abs() < 0.01);
        assert!((cover.x + cover.w / 2.0 - width / 2.0).abs() < 0.01);
    }
}

#[test]
fn every_step_has_something_to_say() {
    for message in [
        step::START,
        step::INTERFACE,
        step::ART,
        step::ANIMATIONS,
        step::LIGHT,
        step::TERRAIN,
        step::SOUNDS,
        step::READY,
        step::TAP,
    ] {
        assert!(!message.trim().is_empty());
    }
}
