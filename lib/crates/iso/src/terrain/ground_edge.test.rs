use super::ground_edge_mask;
use crate::grid::WorldCoord;

const HERE: WorldCoord = WorldCoord { x: 5, y: 9 };

fn mask_with(ground: &[(i32, i32)]) -> u8 {
    ground_edge_mask(HERE, |at| ground.contains(&(at.x - HERE.x, at.y - HERE.y)))
}

#[test]
fn grass_far_from_ground_has_no_edge() {
    assert_eq!(mask_with(&[]), 0);
    assert_eq!(mask_with(&[(3, 0), (0, -4)]), 0);
}

#[test]
fn ground_on_a_side_touches_its_two_corners() {
    assert_eq!(mask_with(&[(1, 0)]), 1 | 2);
    assert_eq!(mask_with(&[(0, 1)]), 2 | 4);
    assert_eq!(mask_with(&[(-1, 0)]), 4 | 8);
    assert_eq!(mask_with(&[(0, -1)]), 8 | 1);
}

#[test]
fn ground_on_a_diagonal_touches_one_corner() {
    assert_eq!(mask_with(&[(1, -1)]), 1);
    assert_eq!(mask_with(&[(1, 1)]), 2);
    assert_eq!(mask_with(&[(-1, 1)]), 4);
    assert_eq!(mask_with(&[(-1, -1)]), 8);
}

#[test]
fn ground_all_round_touches_every_corner() {
    let ring: Vec<(i32, i32)> = (-1..=1)
        .flat_map(|dx| (-1..=1).map(move |dy| (dx, dy)))
        .filter(|&d| d != (0, 0))
        .collect();
    assert_eq!(mask_with(&ring), 15);
}
