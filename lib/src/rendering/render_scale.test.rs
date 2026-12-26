use super::*;

fn window(scale: &mut RenderScale, frame_ms: f64, missed: u32) {
    for index in 0..WINDOW_FRAMES {
        scale.observe(if index < missed { frame_ms } else { 16.7 });
    }
}

#[test]
fn it_starts_sharp_and_stays_there_while_frames_are_on_time() {
    let mut scale = RenderScale::new();

    for _ in 0..10 {
        window(&mut scale, 16.7, 0);
    }

    assert_eq!(scale.scale(), 1.0);
}

#[test]
fn a_window_with_enough_missed_frames_goes_one_step_softer() {
    let mut scale = RenderScale::new();

    window(&mut scale, 33.4, MISSES_TO_DROP);

    assert_eq!(scale.scale(), SCALE_STEPS[1]);
}

#[test]
fn a_few_missed_frames_change_nothing() {
    let mut scale = RenderScale::new();

    window(&mut scale, 33.4, MISSES_TO_DROP - 1);

    assert_eq!(scale.scale(), 1.0);
}

#[test]
fn it_never_goes_softer_than_the_last_step() {
    let mut scale = RenderScale::new();

    for _ in 0..10 {
        window(&mut scale, 33.4, WINDOW_FRAMES);
    }

    assert_eq!(scale.scale(), SCALE_STEPS[SCALE_STEPS.len() - 1]);
}

#[test]
fn a_hidden_page_is_not_a_missed_frame() {
    let mut scale = RenderScale::new();

    for _ in 0..(WINDOW_FRAMES * 4) {
        scale.observe(HIDDEN_FRAME_MS);
    }

    assert_eq!(scale.scale(), 1.0);
}

#[test]
fn clean_windows_bring_the_sharpness_back_one_step_at_a_time() {
    let mut scale = RenderScale::new();
    window(&mut scale, 33.4, WINDOW_FRAMES);
    window(&mut scale, 33.4, WINDOW_FRAMES);
    assert_eq!(scale.scale(), SCALE_STEPS[2]);

    for _ in 0..CALM_WINDOWS_TO_RISE {
        window(&mut scale, 16.7, 0);
    }

    assert_eq!(scale.scale(), SCALE_STEPS[1]);
}

#[test]
fn a_sharper_step_that_fails_makes_the_next_try_wait_longer() {
    let mut scale = RenderScale::new();
    window(&mut scale, 33.4, WINDOW_FRAMES);
    for _ in 0..CALM_WINDOWS_TO_RISE {
        window(&mut scale, 16.7, 0);
    }
    assert_eq!(scale.scale(), 1.0);

    window(&mut scale, 33.4, WINDOW_FRAMES);
    for _ in 0..CALM_WINDOWS_TO_RISE {
        window(&mut scale, 16.7, 0);
    }

    assert_eq!(scale.scale(), SCALE_STEPS[1]);
    for _ in 0..CALM_WINDOWS_TO_RISE {
        window(&mut scale, 16.7, 0);
    }
    assert_eq!(scale.scale(), 1.0);
}

#[test]
fn a_sharper_step_that_holds_resets_the_wait() {
    let mut scale = RenderScale::new();
    window(&mut scale, 33.4, WINDOW_FRAMES);
    for _ in 0..CALM_WINDOWS_TO_RISE + 1 {
        window(&mut scale, 16.7, 0);
    }
    assert_eq!(scale.calm_needed, CALM_WINDOWS_TO_RISE);
}
