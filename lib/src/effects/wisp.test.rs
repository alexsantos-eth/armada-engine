use super::*;

const ANCHOR: Anchor = Anchor {
    x: 10.0,
    y: 10.0,
    head: 0.8,
};

fn run(wisp: &mut Wisp, frames: usize) {
    for _ in 0..frames {
        wisp.update(16.0, ANCHOR);
    }
}

#[test]
fn it_appears_by_the_player_and_stays_close() {
    let mut wisp = Wisp::default();
    run(&mut wisp, 600);
    let (x, y, z) = wisp.position();
    assert!((x - ANCHOR.x).hypot(y - ANCHOR.y) < 1.6);
    assert!(z > ANCHOR.head - 0.2 && z < ANCHOR.head + 0.9);
}

#[test]
fn it_trails_a_walking_player_without_any_antics() {
    let mut wisp = Wisp::default();
    for i in 0..3000 {
        let anchor = Anchor {
            x: 10.0 + 0.02 * f64::from(i),
            ..ANCHOR
        };
        wisp.update(16.0, anchor);
        assert!(!wisp.darting() && !wisp.circling() && !wisp.hopping());
        if i > 60 {
            assert!(wisp.position().0 < anchor.x + 0.3);
        }
    }
}

#[test]
fn a_standing_player_sees_laps_darts_and_hops_now_and_then() {
    let mut wisp = Wisp::default();
    let (mut laps, mut darts, mut hops) = (0, 0, 0);
    let (mut was_lap, mut was_dart, mut was_hop) = (false, false, false);
    for _ in 0..12000 {
        wisp.update(16.0, ANCHOR);
        laps += i32::from(wisp.circling() && !was_lap);
        darts += i32::from(wisp.darting() && !was_dart);
        hops += i32::from(wisp.hopping() && !was_hop);
        was_lap = wisp.circling();
        was_dart = wisp.darting();
        was_hop = wisp.hopping();
    }
    assert!(laps >= 2 && darts >= 2 && hops >= 2);
    assert!(wisp.live() <= MAX_SPARKS);
}

#[test]
fn a_dart_goes_only_a_little_way() {
    let mut wisp = Wisp::default();
    for _ in 0..200 {
        wisp.update(16.0, ANCHOR);
    }
    let mut far = 0.0f64;
    for _ in 0..12000 {
        wisp.update(16.0, ANCHOR);
        if wisp.darting() {
            let (x, y, _) = wisp.position();
            far = far.max((x - ANCHOR.x).hypot(y - ANCHOR.y));
        }
    }
    assert!(far > 0.0 && far < 1.0);
}

#[test]
fn setting_off_cuts_an_antic_short() {
    let mut wisp = Wisp::default();
    let mut frame = 0;
    while !(wisp.circling() || wisp.darting() || wisp.hopping()) && frame < 12000 {
        wisp.update(16.0, ANCHOR);
        frame += 1;
    }
    assert!(frame < 12000);
    for i in 0..120 {
        let anchor = Anchor {
            x: ANCHOR.x + 0.03 * f64::from(i),
            ..ANCHOR
        };
        wisp.update(16.0, anchor);
    }
    assert!(!wisp.circling() && !wisp.darting() && !wisp.hopping());
}

#[test]
fn it_follows_a_player_who_runs_away() {
    let mut wisp = Wisp::default();
    run(&mut wisp, 10);
    let far = Anchor { x: 30.0, ..ANCHOR };
    for _ in 0..300 {
        wisp.update(16.0, far);
    }
    assert!((wisp.position().0 - 30.0).abs() < 1.6);
}

#[test]
fn a_stalled_frame_does_not_fling_it() {
    let mut wisp = Wisp::default();
    run(&mut wisp, 10);
    wisp.update(5000.0, ANCHOR);
    assert!((wisp.position().0 - ANCHOR.x).abs() < 2.0);
}

#[test]
fn it_lights_steadily_even_when_it_darts() {
    let mut wisp = Wisp::default();
    for _ in 0..3000 {
        wisp.update(16.0, ANCHOR);
        let lamp = wisp.lamp();
        assert_eq!(lamp.light, WISP_LIGHT);
        assert!(lamp.steady);
    }
}

impl super::Wisp {
    /// Sparks in the air.
    pub fn live(&self) -> usize {
        self.sparks.len()
    }

    /// Where it floats, in columns and blocks above elevation zero.
    pub fn position(&self) -> (f64, f64, f64) {
        (self.x, self.y, self.z)
    }

    /// Whether it is in the middle of a dart.
    pub fn darting(&self) -> bool {
        self.mode == Mode::Dart
    }

    /// Whether it is hopping.
    pub fn hopping(&self) -> bool {
        matches!(self.mode, Mode::Hop { .. })
    }

    /// Whether it is circling the player.
    pub fn circling(&self) -> bool {
        matches!(self.mode, Mode::Lap { .. })
    }
}

fn projection() -> ProjectionConfig {
    ProjectionConfig {
        tile_width: 320.0,
        tile_height: 160.0,
        elevation_step: Some(110.0),
        origin_x: 0.0,
        origin_y: 0.0,
    }
}

#[test]
fn an_unborn_wisp_draws_nothing() {
    let wisp = Wisp::default();
    let (mut draws, mut emissive) = (Vec::new(), Vec::new());
    wisp.collect(0.0, projection(), (&mut draws, &mut emissive), 0.5);
    assert!(draws.is_empty() && emissive.is_empty());
}

#[test]
fn a_living_wisp_is_a_flame_of_light_in_a_halo_with_its_sparks() {
    let mut wisp = Wisp::default();
    run(&mut wisp, 600);
    assert!(wisp.live() > 0, "it has thrown sparks by now");
    let (mut day, mut emissive) = (Vec::new(), Vec::new());
    wisp.collect(1000.0, projection(), (&mut day, &mut emissive), 0.0);
    assert!(emissive.is_empty(), "by day the light goes with the scene");
    assert!(!day.is_empty());
    let mut draws = Vec::new();
    wisp.collect(1000.0, projection(), (&mut draws, &mut emissive), 1.0);
    assert!(draws.is_empty());
    let flame = 1 + crate::effects::flame::flames(0.0, 0.0).len() * 2;
    assert!(emissive.len() > flame, "halo, flame and sparks");
    assert!(
        emissive
            .iter()
            .all(|d| matches!(d.kind, crate::assets::sprites::DrawKind::Glow { .. }))
    );
}

#[test]
fn it_flies_where_it_fights_and_comes_back_with_its_usual_flame() {
    let mut wisp = Wisp::default();
    run(&mut wisp, 60);
    let hunt = Hunt {
        x: 15.0,
        y: 8.0,
        z: 0.5,
        heat: 1.7,
    };
    wisp.send(Some(hunt));
    run(&mut wisp, 25);
    let (x, y, _) = wisp.position();
    assert!((x - 15.0).hypot(y - 8.0) < 0.3, "{x} {y}");
    assert!(wisp.heat > 1.6 && wisp.live() > 20);
    wisp.send(None);
    run(&mut wisp, 200);
    let (x, y, _) = wisp.position();
    assert!((x - ANCHOR.x).hypot(y - ANCHOR.y) < 1.6);
    assert!((wisp.heat - 1.0).abs() < 0.01);
}
