//! Tests for what the player builds.

use super::*;
use crate::combat::catalog::tests::content;

fn tower() -> Structure {
    Structure::built(
        &content(),
        StructureKind::DartTower,
        WorldCoord { x: 2, y: 3 },
        1,
    )
}

#[test]
fn it_goes_up_to_its_last_level_whole_each_time() {
    let catalog = content();
    let mut one = tower();
    assert_eq!(one.at(), GridPoint { x: 2.0, y: 3.0 });
    one.hit(10.0);
    assert!(one.share(&catalog) < 1.0);
    assert!(one.raise(&catalog) && one.raise(&catalog));
    assert_eq!((one.level, one.share(&catalog)), (3, 1.0));
    assert!(one.above(&catalog).is_none());
    assert!(!one.raise(&catalog));
}

#[test]
fn it_comes_down_with_enough_blows() {
    let mut one = tower();
    assert!(!one.hit(50.0));
    assert_eq!(one.shaken, SHAKEN_TICKS);
    assert!(one.hit(50.0));
}

#[test]
fn its_cracks_close_only_in_the_calm() {
    let catalog = content();
    let mut one = tower();
    one.hit(30.0);
    one.cooldown = 1;
    one.age(&catalog, false);
    assert_eq!((one.health, one.cooldown), (60.0, 0));
    for _ in 0..400 {
        one.age(&catalog, true);
    }
    assert_eq!(one.share(&catalog), 1.0);
}

#[test]
fn it_puts_itself_together_once_and_kicks_against_its_blow() {
    let catalog = content();
    let mut one = tower();
    assert!(!one.works());
    let told = (0..BUILD_TICKS + 5)
        .filter(|_| one.age(&catalog, true))
        .count();
    assert!(told == 1 && one.works());
    one.kick(GridPoint { x: 2.0, y: 9.0 });
    assert_eq!(
        (one.recoil, one.aim),
        (RECOIL_TICKS, GridPoint { x: 0.0, y: 1.0 })
    );
    assert!(one.raise(&catalog) && !one.works());
}

#[test]
fn the_ship_takes_four_cells_and_is_reached_from_any_side() {
    let catalog = content();
    let ship = Structure::built(&catalog, StructureKind::Ship, WorldCoord { x: 4, y: 7 }, 1);
    assert_eq!(ship.at(), GridPoint { x: 4.5, y: 7.5 });
    let cells: Vec<_> = ship.cells().map(|cell| (cell.x, cell.y)).collect();
    assert_eq!(cells, [(4, 7), (5, 7), (4, 8), (5, 8)]);
    let near = ship.near(GridPoint { x: 9.0, y: 7.2 });
    assert_eq!(near, GridPoint { x: 5.0, y: 7.2 });
    let tower = Structure::built(
        &catalog,
        StructureKind::DartTower,
        WorldCoord { x: 1, y: 2 },
        1,
    );
    assert_eq!(tower.near(GridPoint { x: 9.0, y: 9.0 }), tower.at());
    assert_eq!(tower.cells().count(), 1);
}
