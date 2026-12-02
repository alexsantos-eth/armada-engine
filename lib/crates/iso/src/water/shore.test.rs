use super::{SHORE_REACH, ShoreField};

/// A lake `size` cells across with land all around it.
fn lake(size: i32) -> ShoreField {
    ShoreField::new((0, 0), (size + 1, size + 1), |x, y| {
        (1..=size).contains(&x) && (1..=size).contains(&y)
    })
}

#[test]
fn land_is_the_shore_and_the_water_beside_it_is_one_cell_away() {
    let field = lake(9);

    assert_eq!(field.cell(0, 4), 0.0);
    assert_eq!(field.cell(1, 4), 1.0);
    assert_eq!(field.cell(2, 4), 2.0);
}

#[test]
fn distance_grows_towards_the_middle_of_the_lake() {
    let field = lake(9);

    assert!(field.cell(5, 5) > field.cell(3, 5));
    assert!(field.cell(3, 5) > field.cell(1, 5));
}

#[test]
fn the_waterline_is_zero_and_open_water_is_capped() {
    let field = lake(30);

    assert_eq!(field.corner(1, 10), 0.0, "a corner on the shore edge");
    assert!((field.corner(2, 10) - 1.0).abs() < 1e-5);
    assert_eq!(field.corner(15, 15), SHORE_REACH);
}

#[test]
fn the_corners_of_neighbouring_cells_agree() {
    let field = lake(9);

    assert_eq!(field.corners(3, 4)[1], field.corners(4, 4)[0]);
    assert_eq!(field.corners(3, 4)[2], field.corners(4, 5)[0]);
    assert_eq!(field.corners(3, 4)[3], field.corners(3, 5)[0]);
}

#[test]
fn what_lies_outside_the_field_is_open_water() {
    let field = lake(4);

    assert!(field.cell(-50, 3) > SHORE_REACH);
    assert!(field.cell(3, 90) > SHORE_REACH);
}

#[test]
fn an_obstacle_in_the_water_is_shore_for_the_cells_around_it() {
    let field = ShoreField::new((0, 0), (20, 20), |x, y| (x, y) != (10, 10));

    assert_eq!(field.cell(10, 10), 0.0);
    assert_eq!(field.cell(11, 10), 1.0);
    assert!(field.corner(10, 10) < 0.5);
}

#[test]
fn an_empty_rectangle_holds_nothing() {
    let field = ShoreField::new((5, 5), (4, 4), |_, _| true);

    assert!(field.cell(5, 5) > SHORE_REACH);
}
