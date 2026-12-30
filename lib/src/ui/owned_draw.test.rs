use super::*;

fn card(state: LevelState, covered: bool) -> LevelCard {
    LevelCard {
        sprite: String::new(),
        name: String::new(),
        traits: Vec::new(),
        prices: vec![Price {
            item: "wood".to_owned(),
            have: if covered { 3 } else { 1 },
            amount: 3,
            covered,
        }],
        state,
    }
}

#[test]
fn the_buttons_pop_past_their_size_and_settle() {
    assert!(pop(0.0).abs() < 1e-3);
    assert!((60..190).any(|age| pop(f64::from(age)) > 1.02));
    assert_eq!(pop(POP_MS * 3.0), 1.0);
}

#[test]
fn the_button_stays_raise_while_it_cannot_be_pressed() {
    let had = card(LevelState::Had, false);
    assert_eq!(raise_text(std::slice::from_ref(&had)).0, "build.top");
    let poor = [had.clone(), card(LevelState::Next, false)];
    assert_eq!(raise_text(&poor), ("levels.raise", false));
    let rich = [had, card(LevelState::Next, true)];
    assert_eq!(raise_text(&rich), ("levels.raise", true));
}

#[test]
fn narrow_columns_stack_their_prices() {
    assert_eq!(abreast(90.0, 3), 1);
    assert_eq!(abreast(300.0, 3), 3);
    assert_eq!(abreast(40.0, 0), 1);
}

#[test]
fn each_state_has_its_own_piece() {
    let pieces = [LevelState::Had, LevelState::Next, LevelState::Later].map(column_piece);
    assert!(pieces[0] != pieces[1] && pieces[1] != pieces[2] && pieces[0] != pieces[2]);
}
