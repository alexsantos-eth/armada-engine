use super::{FADE_MS, ModeChoice};
use crate::ui::{Mode, SignInChoice};

#[test]
fn the_picture_fades_out_over_the_world() {
    let mut choice = ModeChoice::new();
    assert!((choice.veil() - 1.0).abs() < 1e-6);
    choice.advance(f64::from(FADE_MS) / 2.0, |_| None);
    assert!(choice.veil() > 0.0 && choice.veil() < 1.0);
    choice.advance(f64::from(FADE_MS), |_| None);
    assert_eq!(choice.veil(), 0.0);
}

#[test]
fn nothing_is_picked_without_a_press() {
    let mut choice = ModeChoice::new();
    assert_eq!(choice.advance(2000.0, |_| None), None);
}

#[test]
fn a_held_choice_is_already_faded_in_and_never_picks() {
    let mut held = ModeChoice::held();
    assert_eq!(held.veil(), 0.0);
    assert_eq!(held.advance(1000.0, |_| None), None);
}

#[test]
fn survival_is_said_once_the_picture_is_gone_and_creative_locks_the_buttons() {
    let mut early = ModeChoice::new();
    assert_eq!(early.advance(10.0, |_| Some(Mode::Survival)), None);
    let mut choice = ModeChoice::new();
    choice.advance(f64::from(FADE_MS), |_| None);
    assert_eq!(
        choice.advance(16.0, |_| Some(Mode::Creative)),
        Some(Mode::Creative)
    );
    assert_eq!(choice.advance(16.0, |_| Some(Mode::Survival)), None);
}

#[test]
fn the_settings_open_over_the_buttons_until_they_close() {
    let mut choice = ModeChoice::new();
    choice.advance(f64::from(FADE_MS), |_| None);
    choice.advance(16.0, |_| Some(Mode::Settings));
    assert!(choice.settings.is_some());
    assert_eq!(choice.advance(16.0, |_| Some(Mode::Survival)), None);
    choice.tune(|_| false);
    assert!(choice.settings.is_some());
    choice.tune(|_| true);
    assert!(choice.settings.is_none());
    assert_eq!(
        choice.advance(16.0, |_| Some(Mode::Survival)),
        Some(Mode::Survival)
    );
}

#[test]
fn held_settings_stay_open() {
    let mut held = ModeChoice::held_settings();
    held.tune(|_| true);
    assert!(held.settings.is_some());
}

#[test]
fn the_paused_menu_is_already_faded_in_offers_to_go_on_and_still_picks() {
    let mut paused = ModeChoice::paused();
    assert_eq!(paused.veil(), 0.0);
    assert!(paused.set(true).resume);
    assert_eq!(
        paused.advance(16.0, |_| Some(Mode::Continue)),
        Some(Mode::Continue)
    );
    assert!(!ModeChoice::new().set(true).resume);
}

#[test]
fn the_google_dialog_covers_the_buttons_until_the_player_answers() {
    let mut choice = ModeChoice::paused();
    choice.open_sign_in();
    assert_eq!(choice.advance(16.0, |_| Some(Mode::Continue)), None);
    assert_eq!(choice.ask(|_| None), None);
    assert!(choice.signin.is_some());
    assert_eq!(
        choice.ask(|_| Some(SignInChoice::Later)),
        Some(SignInChoice::Later)
    );
    assert!(choice.signin.is_none());
    assert_eq!(
        choice.advance(16.0, |_| Some(Mode::Continue)),
        Some(Mode::Continue)
    );
}

#[test]
fn a_held_google_dialog_stays_open() {
    let mut held = ModeChoice::held_sign_in();
    assert_eq!(held.ask(|_| Some(SignInChoice::Later)), None);
    assert!(held.signin.is_some());
}
