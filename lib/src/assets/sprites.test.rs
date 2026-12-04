use super::*;

#[test]
fn terrain_key_is_one_half_tile_behind_a_standing_sprite() {
    let standing = scene_key(4.5, 7.5, 2.0, 3, 140.0);
    let ground = ground_key(4.5, 7.5, 2.0, 3, 140.0);

    assert_eq!(ground.layer, standing.layer);
    assert_eq!(ground.depth, standing.depth - 70.0);
}

#[test]
fn scene_key_orders_a_higher_layer_after_the_same_world_position() {
    let lower = scene_key(2.5, 2.5, 1.0, 2, 140.0);
    let higher = scene_key(2.5, 2.5, 1.0, 3, 140.0);

    assert_eq!(compare_draw_keys(&lower, &higher), std::cmp::Ordering::Less);
}

#[test]
fn a_lattice_built_from_coverage_keeps_the_light_of_each_corner() {
    let lattice = ShadeLattice::from_coverage(1, 1, vec![0.0, 0.25, 0.5, 0.75]);

    assert_eq!((lattice.columns, lattice.rows), (1, 1));
    assert_eq!(lattice.light, vec![1.0, 0.75, 0.5, 0.25]);
}

#[test]
fn a_lattice_reads_the_light_between_its_corners() {
    let lattice = ShadeLattice::from_coverage(1, 1, vec![0.0, 0.25, 0.5, 0.75]);

    assert_eq!(lattice.light_in(0.0, 0.0), 1.0);
    assert_eq!(lattice.light_in(1.0, 0.0), 0.75);
    assert_eq!(lattice.light_in(0.0, 1.0), 0.5);
    assert_eq!(lattice.light_in(1.0, 1.0), 0.25);
    assert_eq!(lattice.light_in(0.5, 0.5), 0.625);
}

fn test_frame() -> SpriteFrame {
    SpriteFrame {
        x: 0,
        y: 0,
        width: 8,
        height: 8,
    }
}

fn test_layout() -> SpriteLayout {
    SpriteLayout {
        x: 0.0,
        y: 0.0,
        width: 8.0,
        height: 8.0,
    }
}

#[test]
fn a_sprite_is_queued_opaque_and_thins_out_when_made_see_through() {
    let key = scene_key(1.5, 1.5, 0.0, 2, 140.0);
    let whole = SpriteDraw::whole(key, 0, test_frame(), test_layout());
    assert!(matches!(whole.kind, DrawKind::Sprite { opacity, .. } if opacity == 1.0));

    let thinned = whole.see_through(0.4);
    assert!(matches!(thinned.kind, DrawKind::Sprite { opacity, .. } if opacity == 0.4));

    let shade = Rc::new(ShadeLattice::from_coverage(1, 1, vec![0.0; 4]));
    let shaded = SpriteDraw::shaded(key, 0, test_frame(), test_layout(), shade).see_through(0.7);
    assert!(matches!(shaded.kind, DrawKind::Shaded { opacity, .. } if opacity == 0.7));
}

#[test]
fn only_sprites_thin_out() {
    let key = scene_key(1.5, 1.5, 0.0, 2, 140.0);
    let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let shadow = SpriteDraw::ground_shadow(key, corners, [(0.0, 0.0); 4], 0.5).see_through(0.4);

    assert!(matches!(shadow.kind, DrawKind::GroundShadow { opacity, .. } if opacity == 0.5));
}

#[test]
fn each_frame_gets_the_mask_of_its_own_pixels() {
    let (width, height) = (4u32, 2u32);
    let mut rgba = vec![0u8; (width * height * 4) as usize];
    for pixel in [0usize, 1, 4, 5] {
        rgba[pixel * 4 + 3] = 255;
    }
    let frame = |x| SpriteFrame {
        x,
        y: 0,
        width: 2,
        height: 2,
    };

    let masks = cover_masks(
        [("solid", frame(0)), ("empty", frame(2))].into_iter(),
        width,
        height,
        &rgba,
    );

    assert!(masks["solid"].solid_at(0.5, 0.5));
    assert!(!masks["empty"].solid_at(0.5, 0.5));
}

#[test]
fn a_frame_outside_the_image_or_an_image_cut_short_gets_no_mask() {
    let rgba = vec![255u8; 4 * 2 * 4];
    let outside = SpriteFrame {
        x: 3,
        y: 0,
        width: 2,
        height: 2,
    };

    assert!(cover_masks([("outside", outside)].into_iter(), 4, 2, &rgba).is_empty());
    assert!(cover_masks([("whole", test_frame())].into_iter(), 64, 64, &rgba).is_empty());
}

#[test]
fn a_coat_tints_a_whole_sprite_lit_or_shaded_and_nothing_else() {
    let key = scene_key(0.0, 0.0, 0.0, 0, 16.0);
    let coat = Color::new(0.8, 0.7, 0.6, 1.0);
    let whole = SpriteDraw::whole(key, 0, test_frame(), test_layout()).tinted_by(coat);
    assert!(matches!(whole.kind, DrawKind::Sprite { tint, .. } if tint == coat));

    let shade = Rc::new(ShadeLattice::from_coverage(1, 1, vec![0.0; 4]));
    let plain = SpriteDraw::shaded(key, 0, test_frame(), test_layout(), shade.clone());
    assert!(matches!(plain.kind, DrawKind::Shaded { tint, .. } if tint == WHITE));
    let shaded = plain.tinted_by(coat);
    assert!(matches!(shaded.kind, DrawKind::Shaded { tint, .. } if tint == coat));

    let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let shadow = SpriteDraw::ground_shadow(key, corners, [(0.0, 0.0); 4], 0.5).tinted_by(coat);
    assert!(matches!(shadow.kind, DrawKind::GroundShadow { .. }));
}

#[test]
fn a_band_is_cut_along_the_lattice_so_each_piece_stays_in_one_cell() {
    let triangle: Vec<Corner> = vec![
        ((0.0, 0.0), (0.0, 0.0)),
        ((100.0, 0.0), (1.0, 0.0)),
        ((100.0, 100.0), (1.0, 1.0)),
    ];
    let pieces = lattice_pieces(&triangle, 4, 4);
    assert!(pieces.len() > 4);
    for piece in &pieces {
        let (lo, hi) = piece.iter().fold((f64::MAX, f64::MIN), |(lo, hi), c| {
            (lo.min(c.1.0), hi.max(c.1.0))
        });
        assert!(hi - lo <= 0.25 + 1e-9);
    }
    let area = |piece: &Vec<Corner>| {
        (0..piece.len())
            .map(|i| {
                let (a, b) = (piece[i].0, piece[(i + 1) % piece.len()].0);
                a.0 * b.1 - b.0 * a.1
            })
            .sum::<f64>()
            .abs()
            / 2.0
    };
    let total: f64 = pieces.iter().map(area).sum();
    assert!((total - 5000.0).abs() < 1e-6, "{total}");
}

#[test]
fn freezing_a_water_top_sets_its_ice_and_leaves_other_draws_alone() {
    let key = DrawKey {
        depth: 0.0,
        layer: 0,
    };
    let water = SpriteDraw::water(key, [(0.0, 0.0); 4], [(0.0, 0.0); 4], [1.0; 4]);
    assert!(matches!(
        &water.kind,
        DrawKind::Water { ice, .. } if *ice == [0.0; 4]
    ));
    let frozen = water.frozen([0.0, 0.25, 0.5, 1.0]);
    assert!(matches!(
        &frozen.kind,
        DrawKind::Water { ice, .. } if *ice == [0.0, 0.25, 0.5, 1.0]
    ));
}
