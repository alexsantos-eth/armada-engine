//! Tests for the trophy's turn and where it is drawn.

use super::*;

const PROJECTION: ProjectionConfig = ProjectionConfig {
    tile_width: 150.0,
    tile_height: 75.0,
    elevation_step: Some(50.0),
    origin_x: 400.0,
    origin_y: 300.0,
};

fn trophy() -> Trophy {
    Trophy::at(WorldCoord { x: 10, y: 20 })
}

#[test]
fn it_stands_beside_the_spawn() {
    assert_eq!(
        trophy().cell(),
        iso::trophy::trophy_cell(WorldCoord { x: 10, y: 20 })
    );
}

#[test]
fn it_starts_on_the_first_frame_and_turns_with_time() {
    let mut trophy = trophy();
    assert_eq!(trophy.frame(24), 0);
    trophy.advance(iso::trophy::TURN_MS / 2.0);
    assert_eq!(trophy.frame(24), 12);
    trophy.advance(iso::trophy::TURN_MS / 2.0);
    assert_eq!(trophy.frame(24), 0);
}

#[test]
fn its_feet_are_those_of_a_figure_in_its_column() {
    let ink = InkBox {
        x: -0.5,
        y: -1.0,
        width: 1.0,
        height: 1.0,
    };
    let stand = trophy().stand_on(Some(2), PROJECTION, ink).unwrap();
    let cell = trophy().cell();
    assert_eq!(
        stand.at,
        GridPoint {
            x: f64::from(cell.x),
            y: f64::from(cell.y)
        }
    );
    assert_eq!(stand.feet, player_feet(stand.at, 2.0, PROJECTION));
    assert_eq!(stand.level, 2.0);
    assert_eq!(
        stand.layout,
        ink_layout(stand.feet, ink, PROJECTION.tile_width)
    );
}

#[test]
fn a_higher_column_lifts_it_on_screen() {
    let ink = InkBox {
        x: -0.5,
        y: -1.0,
        width: 1.0,
        height: 1.0,
    };
    let low = trophy().stand_on(Some(0), PROJECTION, ink).unwrap();
    let high = trophy().stand_on(Some(3), PROJECTION, ink).unwrap();
    assert!(high.feet.y < low.feet.y);
    assert_eq!(high.feet.x, low.feet.x);
}

#[test]
fn it_has_no_place_while_its_column_is_not_loaded() {
    let ink = InkBox {
        x: -0.5,
        y: -1.0,
        width: 1.0,
        height: 1.0,
    };
    assert_eq!(trophy().stand_on(None, PROJECTION, ink), None);
}
