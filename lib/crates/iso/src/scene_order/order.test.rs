use super::*;

#[test]
fn elevation_axis_and_layer_break_ties_in_that_order() {
    let depth = get_draw_depth(100.0, 1.0, 2.0, 20.0, 0, LengthAxis::X);
    assert!((depth - 100.0012).abs() < 1e-10);
    assert!(
        get_draw_depth(100.0, 0.0, 4.0, 20.0, 2, LengthAxis::Y)
            < get_draw_depth(100.0, 0.0, 4.0, 20.0, 2, LengthAxis::X)
    );
    assert_eq!(
        compare_draw_keys(&DrawKey { depth, layer: 0 }, &DrawKey { depth, layer: 3 }),
        Ordering::Less
    );
}

#[test]
fn depths_that_differ_only_by_rounding_tie_and_the_layer_decides() {
    let noisy = 2_734.198_450_000_001;
    let terrain = DrawKey {
        depth: noisy,
        layer: 0,
    };
    let piece = DrawKey {
        depth: 2_734.198_45,
        layer: 3,
    };

    assert_eq!(compare_draw_keys(&terrain, &piece), Ordering::Less);
    assert_eq!(compare_draw_keys(&piece, &terrain), Ordering::Greater);
}

#[test]
fn a_real_step_in_depth_still_orders_before_the_layer() {
    let near = DrawKey {
        depth: 10.0,
        layer: 3,
    };
    let far = DrawKey {
        depth: 10.0 + 5e-5,
        layer: 0,
    };

    assert_eq!(compare_draw_keys(&near, &far), Ordering::Less);
}
