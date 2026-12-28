//! Tests for the arena's map and the way to the prey.

use super::*;

/// A ground given by a drawing: a digit is a level, `~` water and `#` something solid at level 0.
pub(crate) struct Drawn(pub(crate) Vec<&'static str>);

impl Drawn {
    fn at(&self, x: i32, y: i32) -> Option<char> {
        let row = self.0.get(usize::try_from(y).ok()?)?;
        row.chars().nth(usize::try_from(x).ok()?)
    }
}

impl ArenaGround for Drawn {
    fn level_at(&self, x: i32, y: i32) -> Option<i32> {
        match self.at(x, y)? {
            '~' => None,
            '#' => Some(0),
            digit => digit.to_digit(10).map(|level| level as i32),
        }
    }

    fn solids_around(&self, centre: WorldCoord, radius: i32) -> Vec<WorldCoord> {
        let mut cells = Vec::new();
        for y in centre.y - radius..=centre.y + radius {
            for x in centre.x - radius..=centre.x + radius {
                if self.at(x, y) == Some('#') {
                    cells.push(WorldCoord { x, y });
                }
            }
        }
        cells
    }
}

fn cell(x: i32, y: i32) -> WorldCoord {
    WorldCoord { x, y }
}

fn walk(map: &ArenaMap, field: &FlowField, from: WorldCoord) -> Vec<WorldCoord> {
    let mut way = vec![from];
    while let Some(next) = field.toward(map, way[way.len() - 1]) {
        way.push(next);
        assert!(way.len() < 100, "the way never ends");
    }
    way
}

#[test]
fn the_map_closes_water_solids_and_what_is_outside() {
    let map = ArenaMap::read(&Drawn(vec!["00~", "0#1", "002"]), cell(1, 1), 1);
    assert_eq!(map.level(cell(0, 0)), Some(0));
    assert_eq!(map.level(cell(2, 0)), None);
    assert_eq!(map.level(cell(1, 1)), None);
    assert_eq!(map.level(cell(5, 5)), None);
    assert!(map.opens(cell(2, 1), 0));
    assert!(!map.opens(cell(2, 2), 0), "two blocks up is a wall");
}

#[test]
fn the_flood_walks_around_a_wall() {
    let map = ArenaMap::read(&Drawn(vec!["00000", "0###0", "00000"]), cell(2, 1), 2);
    let field = FlowField::flood(&map, &[(cell(2, 0), 0.0)]);
    let way = walk(&map, &field, cell(2, 2));
    assert_eq!(way.last(), Some(&cell(2, 0)));
    assert!(way.iter().all(|at| map.level(*at).is_some()));
    assert!(way.len() >= 6, "no corner of the wall is cut: {way:?}");
}

#[test]
fn a_cliff_and_a_moat_have_no_way() {
    let map = ArenaMap::read(&Drawn(vec!["0~030", "0~030", "0~030"]), cell(2, 1), 2);
    let field = FlowField::flood(&map, &[(cell(2, 1), 0.0)]);
    assert!(field.cost(&map, cell(2, 0)).is_finite());
    assert!(field.cost(&map, cell(0, 1)).is_infinite());
    assert!(field.cost(&map, cell(3, 1)).is_infinite());
    assert!(field.cost(&map, cell(40, 1)).is_infinite());
    assert_eq!(field.toward(&map, cell(0, 1)), None);
}

#[test]
fn stairs_cost_more_than_flat_ground() {
    let map = ArenaMap::read(&Drawn(vec!["010", "0~0", "000"]), cell(1, 1), 1);
    let field = FlowField::flood(&map, &[(cell(0, 0), 0.0)]);
    assert!(field.cost(&map, cell(1, 0)) > 1.5);
}

#[test]
fn a_tempting_prey_draws_from_further_away() {
    let map = ArenaMap::read(&Drawn(vec!["0000000"]), cell(3, 0), 3);
    let even = FlowField::flood(&map, &[(cell(0, 0), 0.0), (cell(6, 0), 0.0)]);
    assert_eq!(even.toward(&map, cell(2, 0)), Some(cell(1, 0)));
    let lured = FlowField::flood(&map, &[(cell(0, 0), 0.0), (cell(6, 0), -4.0)]);
    assert_eq!(lured.toward(&map, cell(2, 0)), Some(cell(3, 0)));
}

#[test]
fn a_solid_prey_can_still_be_reached() {
    let map = ArenaMap::read(&Drawn(vec!["00#"]), cell(1, 0), 1);
    let field = FlowField::flood(&map, &[(cell(2, 0), 0.0)]);
    assert_eq!(field.toward(&map, cell(1, 0)), Some(cell(2, 0)));
}
