//! Tests for the normalized input.

use super::*;

#[test]
fn the_default_input_is_idle() {
    let input = NormalizedInput::default();
    assert_eq!(input.walk, GridPoint::default());
    assert!(!input.jump_pressed && !input.jump_held && !input.run);
    assert!(!input.jetpack_pressed && !input.gather_held);
}

#[test]
fn a_service_is_polled_for_a_fresh_input_each_frame() {
    struct Once(bool);
    impl InputService for Once {
        fn poll(&mut self) -> NormalizedInput {
            let jump = std::mem::replace(&mut self.0, false);
            NormalizedInput {
                jump_pressed: jump,
                ..NormalizedInput::default()
            }
        }
    }
    let mut service = Once(true);
    assert!(service.poll().jump_pressed);
    assert!(!service.poll().jump_pressed);
}
