use super::*;

#[test]
fn the_arrow_follows_the_step_towards_the_village() {
    let at = |x, y| WorldCoord { x, y };
    assert_eq!(signpost_id(at(1, 0)), "signpost_px");
    assert_eq!(signpost_id(at(-1, 0)), "signpost_mx");
    assert_eq!(signpost_id(at(0, 1)), "signpost_py");
    assert_eq!(signpost_id(at(0, -1)), "signpost_my");
}
