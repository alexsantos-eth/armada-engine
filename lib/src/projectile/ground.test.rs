use super::*;
use iso::grid::WorldCoord;
use iso::player::PlayerObstacle;
use iso::terrain::TerrainColumn;

struct Fake {
    surface: TerrainMaterial,
    obstacles: Vec<PlayerObstacle>,
}

impl PlayerGround for Fake {
    fn column_at(&self, x: i32, y: i32) -> Option<TerrainColumn> {
        (x >= 0).then_some(TerrainColumn {
            coord: WorldCoord { x, y },
            elevation: 2,
            surface: self.surface,
            walkable: true,
        })
    }
    fn occupancy_at(&self, _x: i32, _y: i32) -> Vec<PlayerObstacle> {
        self.obstacles.clone()
    }
}

fn obstacle(walkable: bool, elevation: f64, height: f64) -> PlayerObstacle {
    PlayerObstacle {
        walkable,
        height: Some(height),
        elevation: Some(elevation),
        collision_at: Some(1.0),
        centre: None,
    }
}

#[test]
fn bare_terrain_is_its_own_top() {
    let ground = Fake {
        surface: TerrainMaterial::Grass,
        obstacles: Vec::new(),
    };

    let floor = floor_at(&ground, 3, 3).expect("a floor");
    assert_eq!(floor.top, 2.0);
    assert!(!floor.water);
}

#[test]
fn water_is_marked() {
    let ground = Fake {
        surface: TerrainMaterial::Water,
        obstacles: Vec::new(),
    };

    assert!(floor_at(&ground, 0, 0).expect("a floor").water);
}

#[test]
fn a_solid_entity_raises_the_floor_to_its_top() {
    let ground = Fake {
        surface: TerrainMaterial::Grass,
        obstacles: vec![obstacle(false, 2.0, 3.0)],
    };

    assert_eq!(floor_at(&ground, 1, 1).expect("a floor").top, 5.0);
}

#[test]
fn a_walkable_entity_lets_a_shot_through() {
    let ground = Fake {
        surface: TerrainMaterial::Grass,
        obstacles: vec![obstacle(true, 2.0, 3.0)],
    };

    assert_eq!(floor_at(&ground, 1, 1).expect("a floor").top, 2.0);
}

#[test]
fn off_the_world_there_is_no_floor() {
    let ground = Fake {
        surface: TerrainMaterial::Grass,
        obstacles: Vec::new(),
    };

    assert_eq!(floor_at(&ground, -1, 0), None);
}
