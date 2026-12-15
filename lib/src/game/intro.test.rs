use super::{BLUR_MS, DURATION_MS, FADE_MS, Intro, START_ZOOM};

#[test]
fn the_shot_starts_far_and_a_held_one_starts_under_the_loading_picture() {
    let intro = Intro::new();
    assert!((intro.zoom_factor() - START_ZOOM).abs() < 1e-6);
    assert_eq!(intro.veil(), 0.0);
    assert!((Intro::held(0.0).veil() - 1.0).abs() < 1e-6);
    assert!(!intro.is_done());
}

#[test]
fn the_camera_closes_in_to_its_normal_zoom_and_the_picture_goes() {
    let mut intro = Intro::new();
    let mut last = intro.zoom_factor();
    let mut frames = 0;
    while !intro.is_done() {
        intro.advance(16.0, false);
        assert!(intro.zoom_factor() >= last - 1e-6);
        last = intro.zoom_factor();
        frames += 1;
        assert!(frames < 1000);
    }
    assert!((intro.zoom_factor() - 1.0).abs() < 1e-6);
    assert_eq!(intro.veil(), 0.0);
}

#[test]
fn a_held_shot_loses_its_picture_after_the_fade() {
    assert_eq!(Intro::held(FADE_MS).veil(), 0.0);
    assert!(Intro::held(FADE_MS / 2.0).veil() > 0.0);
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
    assert!(fast.zoom_factor() > late.zoom_factor());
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
fn the_blur_clears_smoothly_over_the_shot_and_a_held_shot_has_none() {
    let mut intro = Intro::new();
    assert_eq!(intro.blur_share(), 1.0);
    let mut last = 1.0;
    let mut frames = 0.0;
    while intro.blur_share() > 0.0 {
        intro.advance(16.0, false);
        frames += 16.0;
        assert!(intro.blur_share() <= last + 1e-6);
        assert!(last - intro.blur_share() < 0.1);
        last = intro.blur_share();
    }
    assert!((BLUR_MS..BLUR_MS + 32.0).contains(&frames));
    assert_eq!(Intro::held(0.0).blur_share(), 0.0);
}
