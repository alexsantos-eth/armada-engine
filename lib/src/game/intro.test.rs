use super::{DURATION_MS, FADE_MS, Intro, START_ZOOM};

#[test]
fn the_shot_starts_close_and_under_the_loading_picture() {
    let intro = Intro::new();
    assert!((intro.zoom_factor() - START_ZOOM).abs() < 1e-6);
    assert!((intro.veil() - 1.0).abs() < 1e-6);
    assert!(!intro.is_done());
}

#[test]
fn the_camera_pulls_back_to_its_normal_zoom_and_the_picture_goes() {
    let mut intro = Intro::new();
    let mut last = intro.zoom_factor();
    let mut frames = 0;
    while !intro.is_done() {
        intro.advance(16.0, false);
        assert!(intro.zoom_factor() <= last + 1e-6);
        last = intro.zoom_factor();
        frames += 1;
        assert!(frames < 1000);
    }
    assert!((intro.zoom_factor() - 1.0).abs() < 1e-6);
    assert_eq!(intro.veil(), 0.0);
}

#[test]
fn the_picture_is_gone_after_the_fade() {
    let mut intro = Intro::new();
    intro.advance(f64::from(FADE_MS), false);
    assert_eq!(intro.veil(), 0.0);
    assert!(!intro.is_done());
}

#[test]
fn a_tap_only_cuts_the_shot_short_after_its_first_moments() {
    let mut early = Intro::new();
    early.advance(100.0, true);
    let mut plain = Intro::new();
    plain.advance(100.0, false);
    assert_eq!(early, plain);

    let mut late = Intro::new();
    late.advance(1000.0, false);
    let mut fast = late;
    late.advance(100.0, false);
    fast.advance(100.0, true);
    assert!(fast.zoom_factor() < late.zoom_factor());
}

#[test]
fn a_held_shot_never_moves_nor_ends() {
    let mut held = Intro::held(2000.0);
    let before = held;
    held.advance(5000.0, true);
    assert_eq!(held, before);
    assert!(!held.is_done());
    assert_eq!(Intro::held(1e9).zoom_factor(), 1.0);
    assert_eq!(Intro::held(-5.0), Intro::held(0.0));
    assert!(Intro::held(DURATION_MS).veil() == 0.0);
}

#[test]
fn the_camera_starts_between_the_monkey_and_the_ship_and_ends_on_the_monkey() {
    let mut intro = Intro::new();
    assert!((intro.framing() - 1.0).abs() < 1e-6);
    intro.advance(f64::from(DURATION_MS), false);
    assert_eq!(intro.framing(), 0.0);
}

#[test]
fn the_starting_zoom_gives_way_to_what_fits_on_screen() {
    let mut intro = Intro::new();
    intro.fit(1.3);
    assert!((intro.zoom_factor() - 1.3).abs() < 1e-6);
    intro.fit(5.0);
    assert!((intro.zoom_factor() - START_ZOOM).abs() < 1e-6);
    intro.fit(0.9);
    assert!((intro.zoom_factor() - 0.9).abs() < 1e-6);
    intro.fit(0.1);
    assert!((intro.zoom_factor() - 0.75).abs() < 1e-6);
}
