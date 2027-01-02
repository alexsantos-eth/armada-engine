//! Tests for the animated entities: what each one draws on its own, what it throws off and when the
//! geyser blows.

use super::*;

fn spot(kind: EntityEffect) -> EffectSpot {
    EffectSpot {
        kind,
        at: FireSpot {
            x: 4.5,
            y: 7.5,
            ground: 2.0,
            light: 1.0,
            steady: false,
            cold: false,
        },
    }
}

fn run(emitters: &mut Emitters, from_ms: f64, seconds: f64, spots: &[EffectSpot]) -> f64 {
    let mut time = from_ms;
    for _ in 0..(seconds * 1000.0 / 16.0).ceil() as i32 {
        time += 16.0;
        emitters.update(16.0, time, spots);
    }
    time
}

fn count(emitters: &Emitters, kind: MoteKind) -> usize {
    emitters
        .motes
        .iter()
        .filter(|m| m.kind.kind == kind)
        .count()
}

#[test]
fn nothing_in_view_throws_nothing() {
    let mut emitters = Emitters::new(5);
    run(&mut emitters, 0.0, 3.0, &[]);
    assert_eq!(emitters.live(), 0);
}

#[test]
fn a_torch_throws_sparks_and_smoke_and_a_brazier_only_sparks() {
    let mut torch = Emitters::new(5);
    run(&mut torch, 0.0, 3.0, &[spot(EntityEffect::Torch)]);
    assert!(count(&torch, MoteKind::Spark) > 0);
    assert!(count(&torch, MoteKind::Ash) > 0);
    let mut brazier = Emitters::new(5);
    run(&mut brazier, 0.0, 3.0, &[spot(EntityEffect::Brazier)]);
    assert!(count(&brazier, MoteKind::Spark) > count(&torch, MoteKind::Spark));
    assert_eq!(count(&brazier, MoteKind::Ash), 0);
}

#[test]
fn sparks_start_above_the_fire_on_the_post() {
    let mut emitters = Emitters::new(9);
    run(&mut emitters, 0.0, 0.5, &[spot(EntityEffect::Torch)]);
    assert!(
        emitters
            .motes
            .iter()
            .all(|m| m.at.height > 2.0 + TORCH_CUP.2)
    );
}

#[test]
fn the_geyser_is_quiet_most_of_its_cycle_and_bursts_at_the_end() {
    let quiet = (0..100)
        .map(|n| geyser_burst(n as f64 * GEYSER_CYCLE / 100.0, 0.0))
        .filter(|blow| *blow == 0.0)
        .count();
    assert!(quiet >= 70, "{quiet}");
    let peak = (0..1000)
        .map(|n| geyser_burst(n as f64 * GEYSER_CYCLE / 1000.0, 0.0))
        .fold(0.0, f64::max);
    assert!(peak > 0.95);
    assert!((0..200).all(|n| (0.0..=1.0).contains(&geyser_burst(n as f64 * 37.0, 0.4))));
}

#[test]
fn the_geyser_throws_water_only_while_it_blows() {
    let geyser = spot(EntityEffect::Geyser);
    let phase = geyser.at.phase();
    let quiet_start = -phase * GEYSER_CYCLE;
    let mut emitters = Emitters::new(2);
    run(&mut emitters, quiet_start, 2.5, &[geyser]);
    assert_eq!(count(&emitters, MoteKind::Drop), 0);
    assert!(count(&emitters, MoteKind::Steam) > 0);
    let burst_peak = quiet_start + GEYSER_CYCLE - GEYSER_BURST * 0.7;
    let mut emitters = Emitters::new(2);
    run(&mut emitters, burst_peak - 300.0, 0.3, &[geyser]);
    assert!(count(&emitters, MoteKind::Drop) > 5);
}

#[test]
fn drops_fall_back_and_vanish_at_the_mouth() {
    let geyser = spot(EntityEffect::Geyser);
    let start = -geyser.at.phase() * GEYSER_CYCLE + GEYSER_CYCLE - GEYSER_BURST * 0.7;
    let mut emitters = Emitters::new(2);
    let time = run(&mut emitters, start, 0.2, &[geyser]);
    run(&mut emitters, time, 1.6, &[]);
    assert_eq!(count(&emitters, MoteKind::Drop), 0);
}

#[test]
fn leaves_fall_from_the_canopy_and_rest_on_the_ground() {
    let leaves = spot(EntityEffect::Leaves);
    let mut emitters = Emitters::new(4);
    run(&mut emitters, 0.0, 1.5, &[leaves]);
    assert!(count(&emitters, MoteKind::Leaf) > 0);
    assert!(emitters.motes.iter().all(|m| m.at.height > 2.0 + 1.0));
    let mut emitters = Emitters::new(4);
    let time = run(&mut emitters, 0.0, 1.5, &[leaves]);
    run(&mut emitters, time, 7.5, &[]);
    assert!(emitters.motes.iter().all(|m| m.at.height >= 2.0));
    run(&mut emitters, time, 4.0, &[]);
    assert_eq!(emitters.live(), 0);
}

#[test]
fn the_bag_never_grows_past_its_cap() {
    let spots: Vec<EffectSpot> = (0..40).map(|_| spot(EntityEffect::Brazier)).collect();
    let mut emitters = Emitters::new(1);
    run(&mut emitters, 0.0, 4.0, &spots);
    assert!(emitters.live() <= MAX_MOTES);
}

#[test]
fn still_effects_throw_nothing_but_draw_their_parts() {
    for kind in [EntityEffect::Flies, EntityEffect::Candles] {
        let mut emitters = Emitters::new(3);
        run(&mut emitters, 0.0, 2.0, &[spot(kind)]);
        assert_eq!(emitters.live(), 0, "{kind:?}");
    }
    assert!(parts(&spot(EntityEffect::Candles), 0.0).is_empty());
    assert_eq!(
        wicks(&spot(EntityEffect::Candles).at).count(),
        CANDLE_WICKS.len()
    );
    assert_eq!(parts(&spot(EntityEffect::Flies), 0.0).len(), FLIES);
}

#[test]
fn the_lantern_swings_but_keeps_hanging_under_its_hook() {
    let lantern = spot(EntityEffect::Lantern);
    let ys: Vec<f64> = (0..40)
        .map(|n| parts(&lantern, n as f64 * LANTERN_PERIOD / 40.0)[1].at.y)
        .collect();
    let (lo, hi) = ys
        .iter()
        .fold((f64::MAX, f64::MIN), |(lo, hi), y| (lo.min(*y), hi.max(*y)));
    assert!(hi - lo > 0.05, "{lo} {hi}");
    for n in 0..40 {
        for part in parts(&lantern, n as f64 * 113.0) {
            assert!(part.at.height < 2.0 + LANTERN_HOOK.2);
            assert!((part.at.x - (4.5 + LANTERN_HOOK.0)).abs() < 1e-9);
        }
    }
}

#[test]
fn the_flies_stay_over_their_spot() {
    let swarm = spot(EntityEffect::Flies);
    for n in 0..60 {
        for fly in parts(&swarm, n as f64 * 271.0) {
            assert!((fly.at.x - 4.5).abs() < 0.4);
            assert!((fly.at.y - 7.5).abs() < 0.4);
            assert!(fly.at.height > 2.0 && fly.at.height < 3.0);
        }
    }
}

#[test]
fn the_brazier_burns_wider_than_the_torch() {
    let burning = |kind| fires(&spot(kind));
    assert_eq!(burning(EntityEffect::Torch).len(), 1);
    assert_eq!(burning(EntityEffect::Brazier).len(), 2);
    assert!(burning(EntityEffect::Brazier)[0].1.0 > burning(EntityEffect::Torch)[0].1.0);
    assert!(burning(EntityEffect::Lantern).is_empty());
}

#[test]
fn what_glows_is_not_lit_and_what_does_not_is() {
    assert!(MoteKind::Spark.light().is_none() && MoteKind::Ash.light().is_none());
    for kind in [
        MoteKind::Smoke,
        MoteKind::Drop,
        MoteKind::Steam,
        MoteKind::Leaf,
    ] {
        assert!(kind.light().is_some(), "{kind:?}");
    }
    let lit = |kind, time| parts(&spot(kind), time).iter().filter(|p| p.lit).count();
    assert_eq!(lit(EntityEffect::Torch, 100.0), 0);
    assert_eq!(lit(EntityEffect::Brazier, 100.0), 0);
    assert_eq!(lit(EntityEffect::Candles, 100.0), 0);
    assert_eq!(lit(EntityEffect::Flies, 100.0), FLIES);
    // the lantern's iron is lit and its glass glows
    let lantern = parts(&spot(EntityEffect::Lantern), 100.0);
    assert_eq!(lantern.iter().filter(|p| !p.lit).count(), 1);
    assert!(lantern.iter().filter(|p| p.lit).count() > 1);
}

#[test]
fn a_motes_draw_is_lit_unless_it_glows() {
    let projection = ProjectionConfig {
        tile_width: 128.0,
        tile_height: 64.0,
        elevation_step: None,
        origin_x: 0.0,
        origin_y: 0.0,
    };
    let mut emitters = Emitters::new(5);
    let spots = [spot(EntityEffect::Torch), spot(EntityEffect::Engines)];
    run(&mut emitters, 0.0, 4.0, &spots);
    let (mut draws, mut emissive) = (Vec::new(), Vec::new());
    emitters.collect(&spots, 4000.0, projection, (&mut draws, &mut emissive), 1.0);
    let lit = |draw: &SpriteDraw| {
        matches!(
            draw.kind,
            crate::assets::sprites::DrawKind::Voxel { lit: Some(_), .. }
        )
    };
    assert!(draws.iter().any(lit));
    assert!(
        emitters
            .motes
            .iter()
            .any(|m| m.kind.kind == MoteKind::Spark)
    );
    // What glows (the flame, the sparks) is light, never a voxel of the scene.
    assert!(!emissive.is_empty());
    assert!(
        emissive
            .iter()
            .all(|d| matches!(d.kind, crate::assets::sprites::DrawKind::Glow { .. }))
    );
}

#[test]
fn only_what_burns_has_a_flame_to_light_from() {
    for kind in [
        EntityEffect::Torch,
        EntityEffect::Brazier,
        EntityEffect::Lantern,
        EntityEffect::Candles,
    ] {
        assert!(flame_height(kind).is_some_and(|h| h > 0.0), "{kind:?}");
    }
    for kind in [
        EntityEffect::Flies,
        EntityEffect::Geyser,
        EntityEffect::Leaves,
    ] {
        assert_eq!(flame_height(kind), None, "{kind:?}");
    }
}

#[test]
fn smoke_and_water_are_shaded_gentler_than_solid_voxels() {
    assert!(MoteKind::Smoke.light() <= MoteKind::Drop.light());
    assert!(MoteKind::Drop.light().unwrap() < VOXEL_LIGHT);
    assert_eq!(MoteKind::Steam.light(), MoteKind::Drop.light());
}

#[test]
fn a_crashed_ship_smokes_from_both_engines_and_nothing_else() {
    let mut emitters = Emitters::new(5);
    run(&mut emitters, 0.0, 4.0, &[spot(EntityEffect::Engines)]);
    assert!(count(&emitters, MoteKind::Smoke) > 0);
    assert_eq!(count(&emitters, MoteKind::Spark), 0);
    let sides: Vec<bool> = emitters.motes.iter().map(|m| m.at.x > 4.5).collect();
    assert!(sides.contains(&true) && sides.contains(&false));
}

#[test]
fn a_hanging_lantern_shines_and_throws_sparks_of_light_by_day_and_night() {
    let projection = ProjectionConfig {
        tile_width: 128.0,
        tile_height: 64.0,
        elevation_step: None,
        origin_x: 0.0,
        origin_y: 0.0,
    };
    let spots = [spot(EntityEffect::Lantern)];
    let mut emitters = Emitters::new(5);
    run(&mut emitters, 0.0, 6.0, &spots);
    assert!(
        emitters
            .motes
            .iter()
            .any(|m| m.kind.kind == MoteKind::Spark)
    );
    let (mut day, mut day_glow) = (Vec::new(), Vec::new());
    emitters.collect(&spots, 6000.0, projection, (&mut day, &mut day_glow), 0.0);
    let (mut night, mut night_glow) = (Vec::new(), Vec::new());
    emitters.collect(
        &spots,
        6000.0,
        projection,
        (&mut night, &mut night_glow),
        1.0,
    );
    assert!(day_glow.is_empty(), "by day the light goes with the scene");
    assert!(!night_glow.is_empty(), "at night it goes to the glow pass");
    assert!(day.len() > night.len());
}

fn view() -> ProjectionConfig {
    ProjectionConfig {
        tile_width: 128.0,
        tile_height: 64.0,
        elevation_step: None,
        origin_x: 0.0,
        origin_y: 0.0,
    }
}

fn glows(kind: EntityEffect, seconds: f64, night: f32) -> (usize, usize) {
    let spots = [spot(kind)];
    let mut emitters = Emitters::new(9);
    let time = run(&mut emitters, 0.0, seconds, &spots);
    let (mut draws, mut emissive) = (Vec::new(), Vec::new());
    emitters.collect(&spots, time, view(), (&mut draws, &mut emissive), night);
    (draws.len(), emissive.len())
}

#[test]
fn every_candle_wick_burns_as_light_and_none_as_a_voxel() {
    let (draws, emissive) = glows(EntityEffect::Candles, 0.5, 1.0);
    assert_eq!(draws, 0);
    assert!(emissive >= CANDLE_WICKS.len() * 2);
}

#[test]
fn leaves_draw_as_flat_shapes_while_they_fall_and_after_they_land() {
    let (falling, _) = glows(EntityEffect::Leaves, 2.0, 0.0);
    assert!(falling > 0);
    let spots = [spot(EntityEffect::Leaves)];
    let mut emitters = Emitters::new(9);
    let time = run(&mut emitters, 0.0, 1.5, &spots);
    let time = run(&mut emitters, time, 7.5, &[]);
    let (mut draws, mut emissive) = (Vec::new(), Vec::new());
    emitters.collect(&spots, time, view(), (&mut draws, &mut emissive), 0.0);
    assert!(!draws.is_empty(), "{} motes", emitters.motes.len());
}

#[test]
fn the_fire_of_a_flame_tower_burns_as_high_as_its_bowl_and_a_crystal_shines_alone() {
    assert!(flame_height(EntityEffect::Pyre) > flame_height(EntityEffect::Brazier));
    assert!(flame_height(EntityEffect::Crystal).is_some());
    let (_, fire) = glows(EntityEffect::Pyre, 0.0, 1.0);
    let (_, shine) = glows(EntityEffect::Crystal, 0.0, 1.0);
    assert!(fire > 0 && shine > 0);
}
