use super::*;
use crate::terrain::TerrainMaterial;

fn catalog() -> EntityCatalog {
    serde_json::from_str(include_str!("../../../../data/entities.json"))
        .expect("the catalogue parses")
}

fn field(surface: impl Fn(i32, i32) -> TerrainMaterial) -> Vec<TerrainColumn> {
    let mut columns = Vec::new();
    for x in SPAWN_CENTRE.x - 12..SPAWN_CENTRE.x + 12 {
        for y in SPAWN_CENTRE.y - 12..SPAWN_CENTRE.y + 12 {
            let surface = surface(x, y);
            columns.push(TerrainColumn {
                coord: WorldCoord { x, y },
                elevation: 0,
                surface,
                walkable: surface != TerrainMaterial::Water,
            });
        }
    }
    columns
}

#[test]
fn the_ship_lies_behind_the_spawn_on_open_grass() {
    let columns = field(|_, _| TerrainMaterial::Grass);
    let mut placed = SpatialIndex::new();
    let ship = raise_crashed_ship(&columns, &catalog(), &mut placed, SPAWN_CENTRE).expect("a ship");
    assert_eq!(ship.type_(), CRASHED_SHIP);
    assert_eq!(
        (ship.x(), ship.y()),
        (ideal_anchor(SPAWN_CENTRE).x, ideal_anchor(SPAWN_CENTRE).y)
    );
    assert!(!placed.is_occupied(SPAWN_CENTRE));
}

#[test]
fn the_ship_lies_on_sand_and_keeps_off_the_water() {
    let columns = field(|x, _| {
        if x < SPAWN_CENTRE.x - 2 {
            TerrainMaterial::Water
        } else {
            TerrainMaterial::Sand
        }
    });
    let mut placed = SpatialIndex::new();
    let ship = raise_crashed_ship(&columns, &catalog(), &mut placed, SPAWN_CENTRE).expect("a ship");
    assert!(ship.x() >= SPAWN_CENTRE.x - 2);
    assert!(!placed.is_occupied(SPAWN_CENTRE));
}

#[test]
fn no_ship_without_grass_or_without_the_spawn_in_view() {
    let sea = field(|_, _| TerrainMaterial::Water);
    assert!(raise_crashed_ship(&sea, &catalog(), &mut SpatialIndex::new(), SPAWN_CENTRE).is_none());
    let far: Vec<TerrainColumn> = field(|_, _| TerrainMaterial::Grass)
        .into_iter()
        .filter(|column| column.coord.x > SPAWN_CENTRE.x)
        .collect();
    assert!(raise_crashed_ship(&far, &catalog(), &mut SpatialIndex::new(), SPAWN_CENTRE).is_none());
}
