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

fn glow_at(key: DrawKey, hidden: bool) -> SpriteDraw {
    let quad = GlowQuad {
        corners: [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)],
        alphas: [0.5; 4],
    };
    let draw = SpriteDraw::glow(key, vec![quad], WHITE);
    if hidden {
        draw.hidden_by_scene(None)
    } else {
        draw
    }
}

fn standing_at(depth: f64, layer: i32, x: f64) -> SpriteDraw {
    let layout = SpriteLayout {
        x,
        y: -5.0,
        width: 6.0,
        height: 30.0,
    };
    SpriteDraw::whole(
        DrawKey { depth, layer },
        ATLAS_TEXTURE,
        test_frame(),
        layout,
    )
}

fn alphas(draw: &SpriteDraw) -> [f32; 4] {
    match &draw.kind {
        DrawKind::Glow { quads, .. } => quads[0].alphas,
        _ => panic!("a glow"),
    }
}

fn solid_in_layout(draw: &SpriteDraw, at: (f64, f64)) -> bool {
    match &draw.kind {
        DrawKind::Sprite { layout, .. } => {
            at.0 >= layout.x
                && at.0 < layout.x + layout.width
                && at.1 >= layout.y
                && at.1 < layout.y + layout.height
        }
        _ => false,
    }
}

#[test]
fn a_glow_loses_the_corners_that_something_in_front_covers() {
    let key = DrawKey {
        depth: 5.0,
        layer: 1,
    };
    let scene = [standing_at(9.0, crate::game::config::ENTITY_LAYER, 8.0)];
    let mut glows = [glow_at(key, true)];
    hide_where(&scene, &mut glows, solid_in_layout);
    // The covering sprite spans x 8..14: the right-hand corners go dark, the left ones stay.
    assert_eq!(alphas(&glows[0]), [0.5, 0.0, 0.0, 0.5]);
}

#[test]
fn what_sorts_before_the_glow_never_covers_it() {
    let key = DrawKey {
        depth: 5.0,
        layer: 1,
    };
    let scene = [standing_at(2.0, crate::game::config::ENTITY_LAYER, 8.0)];
    let mut glows = [glow_at(key, true)];
    hide_where(&scene, &mut glows, solid_in_layout);
    assert_eq!(alphas(&glows[0]), [0.5; 4]);
}

#[test]
fn only_marked_glows_and_only_the_entity_layer_count() {
    let key = DrawKey {
        depth: 5.0,
        layer: 1,
    };
    let entity = standing_at(9.0, crate::game::config::ENTITY_LAYER, 8.0);
    let terrain = standing_at(9.0, 0, 8.0);
    let mut plain = [glow_at(key, false)];
    hide_where(&[entity], &mut plain, solid_in_layout);
    assert_eq!(alphas(&plain[0]), [0.5; 4]);
    let mut marked = [glow_at(key, true)];
    hide_where(&[terrain], &mut marked, solid_in_layout);
    assert_eq!(alphas(&marked[0]), [0.5; 4]);
}

#[test]
fn a_point_is_inside_a_convex_polygon_whichever_way_it_winds() {
    let square = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
    let reversed = [(0.0, 0.0), (0.0, 4.0), (4.0, 4.0), (4.0, 0.0)];
    for corners in [square, reversed] {
        assert!(inside_convex(&corners, (2.0, 2.0)));
        assert!(!inside_convex(&corners, (5.0, 2.0)));
    }
}

#[test]
fn the_artwork_a_glow_shines_from_never_hides_it() {
    let key = DrawKey {
        depth: 5.0,
        layer: 3,
    };
    let scene = [standing_at(9.0, crate::game::config::ENTITY_LAYER, 8.0)];
    let own = match &scene[0].kind {
        DrawKind::Sprite { frame, .. } => Some(*frame),
        _ => None,
    };
    let mut glows = [glow_at(key, false).hidden_by_scene(own)];
    hide_where(&scene, &mut glows, solid_in_layout);
    assert_eq!(alphas(&glows[0]), [0.5; 4]);
}

fn plain_key() -> DrawKey {
    DrawKey {
        depth: 10.0,
        layer: 2,
    }
}

const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (8.0, 0.0), (8.0, 8.0), (0.0, 8.0)];

#[test]
fn a_leaning_band_keeps_its_corners_and_its_key() {
    let draw = SpriteDraw::leaning(plain_key(), 0, test_frame(), SQUARE, None);
    assert_eq!(draw.key, plain_key());
    assert_eq!(draw.focus, Focus::Standing);
    let DrawKind::Leaning { corners, shade, .. } = draw.kind else {
        panic!("not a leaning draw");
    };
    assert_eq!(corners, SQUARE);
    assert!(shade.is_none());
}

#[test]
fn a_face_shadow_keeps_its_opacity() {
    let shade = Rc::new(ShadeLattice::from_coverage(1, 1, vec![0.0; 4]));
    let draw = SpriteDraw::face_shadow(plain_key(), SQUARE, shade, 0.4);
    let DrawKind::FaceShadow {
        opacity, corners, ..
    } = draw.kind
    else {
        panic!("not a face shadow");
    };
    assert_eq!((opacity, corners), (0.4, SQUARE));
}

#[test]
fn a_silhouette_carries_its_points_uvs_and_alphas() {
    let corners = (
        vec![(0.0, 0.0), (1.0, 0.0)],
        vec![(0.0, 0.0), (1.0, 1.0)],
        vec![0.5, 1.0],
    );
    let draw = SpriteDraw::silhouette(plain_key(), 0, test_frame(), corners);
    let DrawKind::Silhouette {
        points, uv, alphas, ..
    } = draw.kind
    else {
        panic!("not a silhouette");
    };
    assert_eq!((points.len(), uv.len(), alphas), (2, 2, vec![0.5, 1.0]));
}

#[test]
fn a_ground_ellipse_keeps_its_shape_and_clip() {
    let draw = SpriteDraw::ground_ellipse(
        plain_key(),
        ScreenPoint { x: 3.0, y: 4.0 },
        20.0,
        10.0,
        0.3,
        [[1.0, 0.0], [0.0, 1.0]],
        vec![SQUARE],
    );
    let DrawKind::GroundEllipse {
        width,
        height,
        alpha,
        clip,
        ..
    } = draw.kind
    else {
        panic!("not an ellipse");
    };
    assert_eq!((width, height, alpha, clip.len()), (20.0, 10.0, 0.3, 1));
}

#[test]
fn a_reflection_fades_and_any_other_draw_is_left_alone() {
    let mut reflection = SpriteDraw::reflection(
        plain_key(),
        0,
        test_frame(),
        vec![(0.0, 0.0)],
        vec![(0.0, 0.0)],
        Color::new(1.0, 1.0, 1.0, 0.8),
    );
    reflection.fade_reflection(0.5);
    let DrawKind::Reflection { colour, .. } = reflection.kind else {
        panic!("not a reflection");
    };
    assert!((colour.a - 0.4).abs() < 1e-6);
    let mut whole = SpriteDraw::whole(plain_key(), 0, test_frame(), test_layout());
    whole.fade_reflection(0.5);
    assert!(matches!(whole.kind, DrawKind::Sprite { .. }));
}

#[test]
fn a_shaded_band_is_cut_to_its_band() {
    let layout = test_layout();
    let band = iso::assets::footprint_band(
        layout,
        ScreenPoint { x: 4.0, y: 8.0 },
        (4.0, 2.0),
        0,
        2,
        0.0,
    )
    .expect("a two-cell band");
    let shade = Rc::new(ShadeLattice::from_coverage(1, 1, vec![0.0; 4]));
    let draw = SpriteDraw::shaded_band(plain_key(), 0, test_frame(), layout, shade, band);
    assert!(matches!(draw.kind, DrawKind::Shaded { band: Some(_), .. }));
}

#[test]
fn a_welded_glow_keeps_its_triangles_with_a_fraction_of_the_corners() {
    let quads = crate::effects::flame::dot((50.0, 40.0), (20.0, 20.0));
    let (mut corners, mut indices) = (Vec::new(), Vec::new());
    weld_glow(&quads, &mut corners, &mut indices);

    assert!(corners.len() * 3 < quads.len() * 4);
    let steps = quads.len() / 2;
    assert_eq!(indices.len(), steps * 9);
    let whole = |quad: &GlowQuad| {
        let at = |n: usize| (quad.corners[n], quad.alphas[n]);
        [[at(0), at(1), at(2)], [at(0), at(2), at(3)]]
    };
    let wanted: Vec<_> = quads
        .iter()
        .flat_map(whole)
        .filter(|[a, b, c]| a != b && b != c && a != c)
        .collect();
    let drawn: Vec<_> = indices
        .chunks(3)
        .map(|t| [t[0], t[1], t[2]].map(|n| corners[usize::from(n)]))
        .collect();
    assert_eq!(drawn, wanted);
}

#[test]
fn a_glow_past_the_edge_of_the_screen_is_not_drawn() {
    let size = (100.0, 80.0);
    let at = |x: f64, y: f64| crate::effects::flame::dot((x, y), (4.0, 4.0));

    assert!(glow_reaches(&at(50.0, 40.0), size));
    assert!(glow_reaches(&at(-3.0, 40.0), size));
    assert!(!glow_reaches(&at(-10.0, 40.0), size));
    assert!(!glow_reaches(&at(50.0, 90.0), size));
}
