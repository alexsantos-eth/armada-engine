use super::*;

#[test]
fn the_arrow_follows_the_step_towards_the_village() {
    let at = |x, y| WorldCoord { x, y };
    assert_eq!(signpost_id(at(1, 0)), "signpost_px");
    assert_eq!(signpost_id(at(-1, 0)), "signpost_mx");
    assert_eq!(signpost_id(at(0, 1)), "signpost_py");
    assert_eq!(signpost_id(at(0, -1)), "signpost_my");
}

#[test]
fn a_post_stands_one_step_into_the_road_from_its_end() {
    let at = |x, y| WorldCoord { x, y };
    let gate = Gate {
        at: at(10, 4),
        toward: at(-1, 0),
    };
    assert_eq!(post_of(&gate), at(9, 4));
}
