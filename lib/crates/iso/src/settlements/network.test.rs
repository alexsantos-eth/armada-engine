use super::super::field::tests::{Fixture, catalog_of};
use super::*;
use std::collections::HashSet;

fn world(chance: f64) -> WorldSettlements {
    let catalog = catalog_of(Fixture {
        chance,
        ..Fixture::default()
    });
    WorldSettlements::new(7, &catalog)
}

fn cells(world: &WorldSettlements, x0: i32, y0: i32, size: i32) -> Vec<WorldCoord> {
    let _ = world;
    (y0..y0 + size)
        .flat_map(|y| (x0..x0 + size).map(move |x| WorldCoord { x, y }))
        .collect()
}

#[test]
fn a_chunk_paves_the_same_columns_whoever_asks() {
    let world = world(0.5);
    let whole = cells(&world, -64, -64, 192);
    let paved: HashSet<_> = whole
        .iter()
        .zip(world.roads_over(&whole))
        .filter(|(_, on)| *on)
        .map(|(c, _)| *c)
        .collect();
    for (x0, y0) in [(-64, -64), (0, 32), (96, 64), (32, -32)] {
        let chunk = cells(&world, x0, y0, 32);
        for (c, on) in chunk.iter().zip(world.roads_over(&chunk)) {
            assert_eq!(on, paved.contains(c), "{c:?}");
        }
    }
}

#[test]
fn the_roads_join_every_site_to_its_neighbours() {
    let world = world(1.0);
    let spacing = world.catalog().spacing;
    let area = cells(&world, 0, 0, spacing * 3);
    let on: HashSet<_> = area
        .iter()
        .zip(world.roads_over(&area))
        .filter(|(_, on)| *on)
        .map(|(c, _)| *c)
        .collect();
    let gates = |sx, sy| {
        world
            .settlement_of_site(sx, sy)
            .expect("every site hosts")
            .gates()
    };
    for (a, b) in [
        (gates(0, 1)[EAST], gates(1, 1)[WEST]),
        (gates(1, 0)[SOUTH], gates(1, 1)[NORTH]),
        (gates(1, 1)[EAST], gates(2, 1)[WEST]),
    ] {
        assert!(on.contains(&a) && on.contains(&b), "{a:?} {b:?}");
        // The two gates are one connected road.
        let mut seen = HashSet::from([a]);
        let mut open = vec![a];
        while let Some(at) = open.pop() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let next = WorldCoord {
                    x: at.x + dx,
                    y: at.y + dy,
                };
                if on.contains(&next) && seen.insert(next) {
                    open.push(next);
                }
            }
        }
        assert!(seen.contains(&b), "{a:?} does not reach {b:?}");
    }
}

#[test]
fn empty_sites_still_carry_the_roads_through() {
    let world = world(0.001);
    let area = cells(&world, 0, 0, 140);
    let paved = world.roads_over(&area).into_iter().filter(|on| *on).count();
    assert!(paved > 100);
}
