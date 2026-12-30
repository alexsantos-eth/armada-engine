use std::collections::HashSet;

use macroquad::prelude::KeyCode;

use super::{Action, LISTED};
use crate::controls::Button;

#[test]
fn every_listed_action_has_its_own_id_a_name_and_a_key() {
    let mut ids = HashSet::new();
    for action in LISTED {
        let id = action.id().expect("a listed action is saved");
        assert!(ids.insert(id), "{id} is repeated");
        for lang in [iso::i18n::Lang::En, iso::i18n::Lang::Es] {
            let key = format!("controls.action.{id}");
            assert_ne!(iso::i18n::tr_in(lang, &key), key);
        }
        assert!(action.defaults()[0].is_some());
    }
}

#[test]
fn no_two_listed_actions_open_with_the_same_key() {
    let mut keys = HashSet::new();
    for button in LISTED.into_iter().flat_map(Action::defaults).flatten() {
        assert!(keys.insert(button), "{button:?} is repeated");
    }
}

#[test]
fn a_number_picks_the_card_at_its_place() {
    let first = Some(Button::Key(KeyCode::Key1));
    assert_eq!(Action::Pick(0).defaults(), [first, None]);
    assert_eq!(Action::Tool(0).defaults(), [first, None]);
    assert_eq!(Action::Pick(9).defaults(), [None, None]);
    assert_eq!(Action::Pick(0).id(), None);
    assert_eq!(Action::Pick(0).name(), "");
}
