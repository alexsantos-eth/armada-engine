use super::*;

fn layout() -> SpaceLayout {
    SpaceLayout::new(960.0, 600.0, 5, 120.0, false)
}

#[test]
fn one_pip_per_hull_point_inside_the_tag() {
    let layout = layout();
    assert_eq!(layout.pips.len(), 5);
    for pip in &layout.pips {
        assert!(pip.x >= layout.hull.x && pip.x + pip.w <= layout.hull.x + layout.hull.w);
        assert!(pip.y >= layout.hull.y && pip.y + pip.h <= layout.hull.y + layout.hull.h);
    }
    for pair in layout.pips.windows(2) {
        assert!(pair[1].x >= pair[0].x + pair[0].w);
    }
}

#[test]
fn the_name_is_centred_and_clear_of_the_hull() {
    let layout = layout();
    let middle = layout.name.x + layout.name.w / 2.0;
    assert!((middle - 480.0).abs() < 0.01);
    assert!(layout.name.x > layout.hull.x + layout.hull.w);
}

#[test]
fn a_long_name_narrows_instead_of_covering_the_hull() {
    let layout = SpaceLayout::new(600.0, 300.0, 5, 900.0, false);
    assert!(layout.name.x >= layout.hull.x + layout.hull.w);
}

#[test]
fn the_action_sits_in_the_bottom_right_corner_on_screen() {
    let layout = layout();
    assert!(layout.action.x + layout.action.w <= 960.0);
    assert!(layout.action.y + layout.action.h <= 600.0);
    assert!(layout.action.x > 480.0 && layout.action.y > 300.0);
}

#[test]
fn touch_makes_the_button_bigger() {
    let touch = SpaceLayout::new(960.0, 600.0, 5, 120.0, true);
    assert!(touch.action.w > layout().action.w);
}

#[test]
fn the_button_is_hit_in_its_round_shape_only() {
    let layout = layout();
    let centre = layout.action.center();
    assert!(layout.action_hit(centre.x, centre.y));
    assert!(!layout.action_hit(layout.action.x + 1.0, layout.action.y + 1.0));
    assert!(!layout.action_hit(10.0, 10.0));
}
