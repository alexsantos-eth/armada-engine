use crate::save::CloudStatus;

use super::{
    MESSAGE_SECONDS, MESSAGES, Mode, ModePicker, ModeSet, PULSE_GROWTH, PULSE_SECONDS, TAP,
    advance_share, line_key, loading_layout, message_at, message_size, mode_at, mode_layout,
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
        let layout = mode_layout(width, height, ModeSet::new(true, CloudStatus::Off, true));
        let settings = layout.settings.expect("it is asked for");
        let resume = layout.resume.expect("a game to go back to");
        for button in [resume, layout.survival, layout.creative, settings] {
            assert!((button.x + button.w / 2.0 - width / 2.0).abs() < 0.01);
            assert!(button.x >= 0.0 && button.x + button.w <= width);
            assert!(button.y + button.h < height);
        }
        assert!(resume.y + resume.h < layout.survival.y);
        assert!(layout.survival.y + layout.survival.h < layout.creative.y);
        assert!(layout.creative.y + layout.creative.h < settings.y);
        let phone = mode_layout(width, height, ModeSet::new(false, CloudStatus::Off, true));
        assert_eq!((phone.creative, phone.settings), (settings, None));
    }
}

#[test]
fn a_point_picks_the_button_under_it() {
    let layout = mode_layout(
        800.0,
        600.0,
        ModeSet::new(true, CloudStatus::Anonymous, true),
    );
    let on = |rect: macroquad::prelude::Rect| mode_at(&layout, rect.x + 2.0, rect.y + 2.0);
    assert_eq!(on(layout.survival), Some(Mode::Survival));
    assert_eq!(on(layout.creative), Some(Mode::Creative));
    let settings = layout.settings.expect("it is asked for");
    assert_eq!(on(settings), Some(Mode::Settings));
    assert_eq!(
        on(layout.resume.expect("it is asked for")),
        Some(Mode::Continue)
    );
    let (_, account) = layout.account.expect("an online save has an account");
    assert_eq!(on(account), Some(Mode::Account));
    assert_eq!(
        on(layout.save.expect("a guest has the disk")),
        Some(Mode::Save)
    );
    assert_eq!(mode_at(&layout, 1.0, 1.0), None);
}

#[test]
fn a_press_counts_only_when_it_lets_go_over_the_button_it_began_on() {
    let layout = mode_layout(
        800.0,
        600.0,
        ModeSet::new(true, CloudStatus::Anonymous, true),
    );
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

#[test]
fn only_a_guest_gets_the_disk_and_a_linked_account_gets_the_whole_row() {
    let guest = mode_layout(
        800.0,
        600.0,
        ModeSet::new(true, CloudStatus::Anonymous, false),
    );
    let linked = mode_layout(800.0, 600.0, ModeSet::new(true, CloudStatus::Linked, false));
    let off = mode_layout(800.0, 600.0, ModeSet::new(true, CloudStatus::Off, false));
    let (_, guest_button) = guest.account.expect("online");
    let disk = guest.save.expect("a guest has the disk");
    assert!(guest_button.x + guest_button.w < disk.x);
    assert_eq!(disk.y, guest_button.y);
    assert_eq!(linked.save, None);
    assert_eq!((off.account, off.save, off.resume), (None, None, None));
}
