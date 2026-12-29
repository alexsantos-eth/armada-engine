use super::*;
use iso::combat::StructureKind;

#[test]
fn the_ghost_follows_what_the_editor_holds() {
    let (tree, rock) = (Plan::Free("tree".into()), Plan::Free("rock".into()));
    assert!(takes_over(Some(&tree), None));
    assert!(takes_over(Some(&tree), Some(&rock)));
    assert!(
        takes_over(None, Some(&rock)),
        "putting the tool down ends it"
    );
    assert!(!takes_over(Some(&tree), Some(&tree)));
    assert!(!takes_over(None, None));
}

#[test]
fn a_choice_of_the_build_list_is_left_alone() {
    let tree = Plan::Free("tree".into());
    for chosen in [Plan::entry("palm"), Plan::Defence(StructureKind::Fence)] {
        assert!(!takes_over(Some(&tree), Some(&chosen)));
        assert!(!takes_over(None, Some(&chosen)));
    }
}
