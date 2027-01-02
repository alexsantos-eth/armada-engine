use super::*;

#[test]
fn the_editor_starts_raising_grass_within_its_limits() {
    assert_eq!(MAKER_BRUSH.surface, MAKER_SURFACES[0]);
    assert_eq!((MAKER_CONFIG.lowest, MAKER_CONFIG.highest), (-3, 8));
    assert_eq!(MAKER_CONFIG.undo_steps, 40);
}
