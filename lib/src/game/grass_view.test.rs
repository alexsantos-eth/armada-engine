use super::*;
use iso::wind::trample_target;

const LAYOUT: SpriteLayout = SpriteLayout {
    x: 0.0,
    y: 0.0,
    width: 100.0,
    height: 100.0,
};

#[test]
fn a_clump_with_no_bend_and_no_wind_keeps_its_rectangle() {
    let warp = Warp::of(&Trample::default(), 0.0, 128.0, 100.0, 100.0);
    assert_eq!(
        warp.corners(LAYOUT),
        [(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (0.0, 100.0)]
    );
}

#[test]
fn the_top_leans_and_sinks_while_the_foot_stays() {
    let mut bend = Trample::default();
    bend.step(trample_target((0.0, 0.0), 0.0, (-0.1, 0.0), 0.0), 300.0);
    let corners = Warp::of(&bend, 0.0, 128.0, 100.0, 100.0).corners(LAYOUT);
    assert_eq!(corners[2], (100.0, 100.0));
    assert_eq!(corners[3], (0.0, 100.0));
    assert!(corners[0].0 > 0.0, "pushed along +x leans to the right");
    assert!(corners[0].1 > 0.0, "and the top comes down");
}

#[test]
fn both_layers_move_by_the_same_rule() {
    let warp = Warp {
        ground_y: 100.0,
        height: 100.0,
        lean: (10.0, 0.0),
        ..Warp::default()
    };
    let half = SpriteLayout {
        y: 50.0,
        height: 50.0,
        ..LAYOUT
    };
    assert_eq!(warp.corners(LAYOUT)[3], warp.corners(half)[3]);
    assert_eq!(warp.corners(half)[0].0, 5.0);
}

#[test]
fn the_layers_are_the_back_and_front_sprites_when_the_atlas_has_both() {
    let mut grass = GrassView::default();
    let both = |name: &str| {
        name == "/assets/field/block_tall_grass_back.png"
            || name == "/assets/field/block_tall_grass_front.png"
    };
    assert_eq!(
        grass.layers_of("/assets/field/block_tall_grass.png", both),
        Some((
            "/assets/field/block_tall_grass_back.png",
            "/assets/field/block_tall_grass_front.png"
        ))
    );
    assert_eq!(grass.layers_of("/assets/rock/block.png", both), None);
    assert_eq!(
        grass.layers_of("/assets/rock/block.png", |_| true),
        None,
        "the answer is remembered"
    );
    assert_eq!(
        grass.layers_of("/assets/field/block_tall_grass_2.png", |name| name
            .ends_with("_front.png")),
        None,
        "a clump with only one layer is not layered"
    );
}

#[test]
fn a_gathered_layer_moves_towards_the_player_and_grows_about_its_foot() {
    let warp = Warp::of(&Trample::default(), 0.0, 128.0, 100.0, 100.0).gathered(
        (50.0, 100.0),
        (70.0, 120.0),
        0.5,
        0.2,
    );
    let corners = warp.corners(LAYOUT);
    assert_eq!(corners[3], (50.0 - 50.0 * 1.2 + 10.0, 100.0 + 10.0));
    assert_eq!(corners[0].1, 100.0 - 100.0 * 1.2 + 10.0);
}

#[test]
fn a_clump_stays_tracked_until_it_settles() {
    let mut grass = GrassView::default();
    let pushed = trample_target((0.0, 0.0), 0.0, (-0.2, 0.0), 0.0);
    assert!(grass.bend("a", pushed, 100.0).press > 0.0);
    assert!(grass.bends.contains_key("a"));
    for _ in 0..200 {
        grass.bend("a", TrampleTarget::default(), 16.0);
    }
    assert!(grass.bends.is_empty());
    assert_eq!(
        grass.bend("b", TrampleTarget::default(), 16.0),
        Trample::default()
    );
    assert!(grass.bends.is_empty());
}
