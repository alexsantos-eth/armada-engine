use super::*;
use iso::guide::GUIDE_STEPS;

#[test]
fn only_the_ship_and_the_shops_lead_somewhere() {
    let led: Vec<bool> = GUIDE_STEPS
        .into_iter()
        .map(|step| goal_of(step).is_some())
        .collect();
    assert_eq!(
        led,
        [
            true, false, true, true, false, false, false, false, false, false, false, false, false,
            false, false, false, false
        ]
    );
}

#[test]
fn a_new_step_starts_over_on_screen() {
    let mut view = GuideView::new(Guide::landing());
    view.age_ms = 900.0;
    view.found = Some((GridPoint { x: 1.0, y: 2.0 }, 3));
    view.turn();
    assert!(view.age_ms == 0.0 && view.found.is_none());
}

#[test]
fn only_who_lands_for_the_first_time_is_guided() {
    assert_eq!(opening(None, false), Guide::landing());
    let skipped = opening(None, true);
    assert!(skipped.step.is_none() && skipped.lessons == Lessons::all());
    let old = serde_json::json!({ "world": 1 });
    assert_eq!(opening(Some(&old), false), Guide::over());
    let halfway = iso::guide::with_guide(old, &Guide::at(GuideStep::Tool));
    assert_eq!(opening(Some(&halfway), false), Guide::at(GuideStep::Tool));
}
