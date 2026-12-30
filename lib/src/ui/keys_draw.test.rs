use super::*;

#[test]
fn every_face_of_the_mouse_has_its_own_icon() {
    let faces = [MouseFace::Rest, MouseFace::Right, MouseFace::Wheel];
    assert_eq!(faces.map(mouse_icon), MICE);
}
