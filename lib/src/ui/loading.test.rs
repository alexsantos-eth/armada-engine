use super::{backpack_hop, loading_layout};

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
