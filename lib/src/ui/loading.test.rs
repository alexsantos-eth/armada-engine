use super::{
    MESSAGE_SECONDS, MESSAGES, Mode, ModePicker, PULSE_GROWTH, PULSE_SECONDS, TAP, advance_share,
    backdrop_path, cover_rect, line_key, loading_layout, message_at, message_size, mode_at,
    mode_layout, wrap_lines,
};

#[test]
fn the_bar_and_the_message_sit_at_the_bottom_of_the_screen() {
    for (width, height) in [(1200.0, 760.0), (360.0, 740.0)] {
        let layout = loading_layout(width, height, 0.5);
        assert!((layout.bar.x + layout.bar.w / 2.0 - width / 2.0).abs() < 0.01);
        assert!(layout.bar.y + layout.bar.h < height);
        assert!(layout.bar.y > height * 0.7);
        assert!(layout.message_bottom < layout.bar.y);
    }
}

#[test]
fn a_narrow_screen_keeps_the_bar_and_the_message_off_its_edges() {
    let layout = loading_layout(300.0, 600.0, 0.5);
    assert!(layout.bar.x >= 28.0 - 0.01);
    assert!(layout.message_width <= 300.0 - 56.0 + 0.01);
}

#[test]
fn the_fill_grows_with_the_share_and_stays_inside_the_bar() {
    let empty = loading_layout(800.0, 600.0, 0.0);
    let half = loading_layout(800.0, 600.0, 0.5);
    let full = loading_layout(800.0, 600.0, 1.0);
    assert_eq!(empty.fill.w, 0.0);
    assert!((half.fill.w * 2.0 - full.fill.w).abs() < 0.01);
    assert!(full.fill.x + full.fill.w <= full.bar.x + full.bar.w);
    assert_eq!(loading_layout(800.0, 600.0, 7.0), full);
}

#[test]
fn the_backdrop_covers_the_screen_whatever_its_shape() {
    for (width, height) in [(1280.0, 720.0), (390.0, 844.0), (800.0, 800.0)] {
        let cover = cover_rect(width, height, 16.0 / 9.0);
        assert!(cover.x <= 0.01 && cover.y <= 0.01);
        assert!(cover.x + cover.w >= width - 0.01 && cover.y + cover.h >= height - 0.01);
        assert!((cover.w / cover.h - 16.0 / 9.0).abs() < 0.01);
        assert!((cover.x + cover.w / 2.0 - width / 2.0).abs() < 0.01);
    }
}

#[test]
fn every_message_has_something_to_say() {
    for key in (0..MESSAGES).map(line_key).chain([TAP.to_owned()]) {
        let message = iso::i18n::tr(&key);
        assert_ne!(message, key, "{key} is not in the catalog");
        assert!(!message.trim().is_empty());
    }
}

#[test]
fn the_message_changes_every_few_seconds_and_visits_them_all_before_repeating() {
    assert_ne!(message_at(0.0), message_at(MESSAGE_SECONDS + 0.1));
    assert_eq!(message_at(0.0), message_at(MESSAGE_SECONDS - 0.1));
    let mut seen: Vec<String> = (0..MESSAGES)
        .map(|turn| message_at(turn as f64 * MESSAGE_SECONDS + 0.1))
        .collect();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), MESSAGES);
    assert_eq!(message_at(-3.0), message_at(0.0));
}

#[test]
fn a_message_wraps_into_lines_that_fit_the_column() {
    let measure = |text: &str| text.chars().count() as f32 * 10.0;
    let lines = wrap_lines("Convenciendo al ciervo de que no muerdes", 200.0, measure);
    assert!(lines.len() > 1);
    for line in &lines {
        assert!(measure(line) <= 200.0, "{line} is too wide");
    }
    assert_eq!(lines.join(" "), "Convenciendo al ciervo de que no muerdes");
}

#[test]
fn a_word_wider_than_the_column_stands_alone_and_nothing_is_lost() {
    let measure = |text: &str| text.chars().count() as f32 * 10.0;
    let lines = wrap_lines("a extraordinariamente b", 80.0, measure);
    assert_eq!(lines, ["a", "extraordinariamente", "b"]);
    assert!(wrap_lines("   ", 80.0, measure).is_empty());
}

#[test]
fn the_bar_never_sits_still_before_the_load_is_over() {
    let mut shown = 0.0;
    for _ in 0..600 {
        let next = advance_share(shown, 0.2, 1.0 / 60.0);
        assert!(next > shown);
        assert!(next < 0.97);
        shown = next;
    }
}

#[test]
fn the_bar_catches_up_with_the_load_and_fills_only_when_it_is_over() {
    assert!(advance_share(0.1, 0.8, 0.5) > 0.4);
    let mut shown = 0.5;
    for _ in 0..600 {
        shown = advance_share(shown, 0.9, 1.0 / 60.0);
        assert!(shown < 1.0);
    }
    for _ in 0..600 {
        shown = advance_share(shown, 1.0, 1.0 / 60.0);
    }
    assert!(shown > 0.999);
    assert!(advance_share(0.97, 0.3, 1.0) <= 0.97);
}

#[test]
fn the_picture_follows_the_shape_of_the_screen() {
    assert!(backdrop_path(1280.0, 720.0).ends_with("landscape.png"));
    assert!(backdrop_path(390.0, 844.0).ends_with("portrait.png"));
    assert!(backdrop_path(800.0, 800.0).ends_with("landscape.png"));
    for path in [backdrop_path(2.0, 1.0), backdrop_path(1.0, 2.0)] {
        assert!(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(path)
                .is_file()
        );
    }
}

#[test]
fn only_the_tap_prompt_pulses_and_it_changes_size_not_opacity() {
    assert_eq!(
        message_size(&message_at(0.0), 1.234),
        message_size(&message_at(0.0), 5.0)
    );
    let small = message_size(&iso::i18n::tr(TAP), 0.0);
    let big = message_size(&iso::i18n::tr(TAP), PULSE_SECONDS / 2.0);
    assert!((big / small - (1.0 + PULSE_GROWTH)).abs() < 1e-4);
    assert!((message_size(&iso::i18n::tr(TAP), PULSE_SECONDS) - small).abs() < 1e-3);
}

#[test]
fn the_mode_buttons_are_stacked_centred_and_on_screen() {
    for (width, height) in [(1200.0, 760.0), (360.0, 740.0), (240.0, 500.0)] {
        let layout = mode_layout(width, height);
        for button in [layout.survival, layout.creative] {
            assert!((button.x + button.w / 2.0 - width / 2.0).abs() < 0.01);
            assert!(button.x >= 0.0 && button.x + button.w <= width);
            assert!(button.y + button.h < height);
        }
        assert!(layout.survival.y + layout.survival.h < layout.creative.y);
    }
}

#[test]
fn a_point_picks_the_button_under_it() {
    let layout = mode_layout(800.0, 600.0);
    let on = |rect: macroquad::prelude::Rect| mode_at(&layout, rect.x + 2.0, rect.y + 2.0);
    assert_eq!(on(layout.survival), Some(Mode::Survival));
    assert_eq!(on(layout.creative), Some(Mode::Creative));
    assert_eq!(mode_at(&layout, 1.0, 1.0), None);
}

#[test]
fn a_press_counts_only_when_it_lets_go_over_the_button_it_began_on() {
    let layout = mode_layout(800.0, 600.0);
    let on = |rect: macroquad::prelude::Rect| Some((rect.x + 2.0, rect.y + 2.0));
    let mut picker = ModePicker::default();
    assert_eq!(picker.settle(&layout, on(layout.creative), None), None);
    assert_eq!(
        picker.settle(&layout, None, on(layout.creative)),
        Some(Mode::Creative)
    );
    picker.settle(&layout, on(layout.creative), None);
    assert_eq!(picker.settle(&layout, None, on(layout.survival)), None);
    assert_eq!(picker.settle(&layout, None, on(layout.survival)), None);
    assert_eq!(picker.settle(&layout, None, None), None);
}
