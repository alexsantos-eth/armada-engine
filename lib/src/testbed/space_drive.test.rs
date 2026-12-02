use super::*;

fn landed() -> SpaceExit {
    SpaceExit::Land { world_seed: 5 }
}

#[test]
fn a_landing_hands_the_script_on_to_the_world() {
    let (turn, note) = turn_after(Some(landed()), true, vec!["a.png".to_owned()]);
    assert_eq!(turn, Turn::Landed(landed()));
    assert_eq!(note, None);
}

#[test]
fn a_frame_carries_its_shots_to_be_written() {
    let (turn, note) = turn_after(None, false, vec!["a.png".to_owned()]);
    assert_eq!(turn, Turn::Frame(vec!["a.png".to_owned()]));
    assert_eq!(note, None);
}

#[test]
fn a_land_that_lands_nowhere_is_reported() {
    let (turn, note) = turn_after(None, true, Vec::new());
    assert_eq!(turn, Turn::Frame(Vec::new()));
    assert!(note.is_some_and(|note| note.contains("did nothing")));
}

#[test]
fn a_scripted_frame_counts_as_the_fixed_step() {
    assert_eq!(FRAME_MS, iso::simulation::STEP_MS);
}
