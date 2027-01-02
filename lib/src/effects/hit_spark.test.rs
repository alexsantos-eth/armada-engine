use super::*;

fn projection() -> ProjectionConfig {
    ProjectionConfig {
        tile_width: 64.0,
        tile_height: 32.0,
        elevation_step: Some(16.0),
        origin_x: 0.0,
        origin_y: 0.0,
    }
}

fn at() -> AirPoint {
    AirPoint {
        x: 2.0,
        y: 3.0,
        height: 0.45,
    }
}

#[test]
fn a_spark_lives_for_a_blink_and_is_gone() {
    let mut sparks = HitSparks::default();
    sparks.strike(at(), false);
    sparks.update(HIT_MS / 2.0);
    assert_eq!(sparks.hits.len(), 1);
    sparks.update(HIT_MS);
    assert_eq!(sparks.hits.len(), 0);
}

#[test]
fn by_day_the_spark_draws_with_the_scene_and_at_night_as_light() {
    let mut sparks = HitSparks::default();
    sparks.strike(at(), true);
    sparks.update(40.0);
    let (mut draws, mut emissive) = (Vec::new(), Vec::new());
    sparks.collect(projection(), (&mut draws, &mut emissive), 0.0);
    assert_eq!((draws.len(), emissive.len()), (2, 0));
    let (mut draws, mut emissive) = (Vec::new(), Vec::new());
    sparks.collect(projection(), (&mut draws, &mut emissive), 1.0);
    assert_eq!((draws.len(), emissive.len()), (0, 2));
}

#[test]
fn the_glint_opens_then_closes_and_the_streaks_fly_out() {
    let reach_at = |life: f64| {
        let (glint, _) = shape((0.0, 0.0), 10.0, 0.0, life);
        let tip = glint[0].corners[2];
        tip.0.hypot(tip.1)
    };
    assert!(reach_at(OPEN) > reach_at(0.05));
    assert!(reach_at(OPEN) > reach_at(0.95));
    let inner_at = |life: f64| {
        let (_, streaks) = shape((0.0, 0.0), 10.0, 0.0, life);
        let p = streaks[0].corners[3];
        p.0.hypot(p.1)
    };
    assert!(inner_at(0.8) > inner_at(0.1));
    assert_eq!(shape((0.0, 0.0), 10.0, 0.0, 0.5).1.len(), STREAKS);
}

#[test]
fn a_felling_strikes_a_bigger_spark() {
    let size = |felled: bool| {
        let mut sparks = HitSparks::default();
        sparks.strike(at(), felled);
        sparks.update(HIT_MS * OPEN);
        let (mut draws, mut emissive) = (Vec::new(), Vec::new());
        sparks.collect(projection(), (&mut draws, &mut emissive), 0.0);
        match &draws[0].kind {
            crate::assets::sprites::DrawKind::Glow { quads, .. } => {
                let (c, t) = (quads[0].corners[0], quads[0].corners[2]);
                (t.0 - c.0).hypot(t.1 - c.1)
            }
            _ => 0.0,
        }
    };
    assert!(size(true) > size(false));
}
