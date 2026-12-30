use super::key_piece;
use crate::ui::skin::REQUIRED_PIECES;

#[test]
fn every_look_of_a_key_is_its_own_piece_of_the_kit() {
    let looks = [(true, true), (true, false), (false, true), (false, false)];
    let pieces = looks.map(|(accent, held)| key_piece(accent, held));
    for (at, piece) in pieces.iter().enumerate() {
        assert!(REQUIRED_PIECES.contains(piece));
        assert!(!pieces[..at].contains(piece));
    }
}
