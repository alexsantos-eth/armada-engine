use super::*;

#[test]
fn only_corners_with_both_sides_lower_are_rounded() {
    let around = |x: i32, y: i32| Some((if x < 0 || y < 0 { 0 } else { 1 }, true));
    assert_eq!(corners_of((0, 0), 1, 1, around), FRONT);
    assert_eq!(corners_of((0, 0), 1, 1, |_, _| None), 0);
    assert_eq!(corners_of((0, 0), 1, 1, |_, _| Some((0, true))), 15);
    assert_eq!(corners_of((0, 0), 1, 1, |_, _| Some((0, false))), 0);
}

#[test]
fn a_block_keeps_the_corners_of_the_blocks_above_it() {
    let around = |x: i32, y: i32| Some((if x < 0 || y < 0 { 1 } else { 5 }, true));
    assert_eq!(corners_of((0, 0), 1, 1, around), 0);
    assert_eq!(corners_of((0, 0), 1, 3, around), FRONT);
}

#[test]
fn a_flat_outline_is_the_square() {
    assert_eq!(outline(0).len(), 4);
    assert_eq!(outline(FRONT).len(), 3 + 2 * STEPS + 1);
}

#[test]
fn the_outline_stays_inside_the_cell() {
    for (fx, fy) in outline(15) {
        assert!((0.0..=1.0).contains(&fx) && (0.0..=1.0).contains(&fy));
    }
}

#[test]
fn a_rounded_wall_end_stops_short_of_the_corner() {
    let columns = wall_columns(true, true);
    let first = columns.first().expect("a column");
    assert!(first.along > 0.0 && first.inset > 0.0);
    assert!(first.read < RADIUS);
    let last = columns.last().expect("a column");
    assert!(last.along < 1.0 && last.turn < 0.0);
}

#[test]
fn a_flat_wall_is_two_columns() {
    assert_eq!(wall_columns(false, false).len(), 2);
}

#[test]
fn every_mesh_indexes_its_own_vertices() {
    for mask in 0..16 {
        let mesh = mesh_of(mask);
        assert!(
            mesh.indices
                .iter()
                .all(|&i| usize::from(i) < mesh.vertices.len())
        );
        assert_eq!(mesh.indices.len() % 3, 0);
    }
}

#[test]
fn the_template_places_the_front_vertex_at_the_bottom_of_the_top() {
    let (x, y) = template_point(0.0, 0.0, SURFACE);
    assert_eq!(x, 256.0);
    assert!((y - 268.0).abs() < 1.0);
}
