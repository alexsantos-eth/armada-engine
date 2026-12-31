use super::*;
use iso::guide::GUIDE_STEPS;

#[test]
fn a_mark_stays_over_what_is_on_screen_and_stops_at_the_edge_of_the_way() {
    let room = Rect::new(40.0, 100.0, 300.0, 600.0);
    assert_eq!(edge_point(room, (200.0, 300.0)), (200.0, 300.0));
    let right = edge_point(room, (1190.0, 400.0));
    assert!((right.0 - 340.0).abs() < 1e-3 && (right.1 - 400.0).abs() < 1e-3);
    let above = edge_point(room, (190.0, -900.0));
    assert!((above.0 - 190.0).abs() < 1e-3 && (above.1 - 100.0).abs() < 1e-3);
    let corner = edge_point(room, (-900.0, 2000.0));
    assert!(corner.0 >= 39.9 && corner.1 <= 700.1);
}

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
    assert!(skipped.step.is_none() && skipped.lessons == Lessons::ALL);
    let old = serde_json::json!({ "world": 1 });
    assert_eq!(opening(Some(&old), false), Guide::over());
    let halfway = iso::guide::with_guide(old, &Guide::at(GuideStep::Tool));
    assert_eq!(opening(Some(&halfway), false), Guide::at(GuideStep::Tool));
}
