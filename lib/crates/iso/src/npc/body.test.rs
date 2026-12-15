use super::super::wander::tests::ground_from;
use super::*;
use crate::grid::ChunkCoord;
use crate::npc::{NpcKind, Npcs, npc_look};
use crate::player::{PLAYER_RADIUS, create_player, step_player};

fn cell(x: i32, y: i32) -> WorldCoord {
    WorldCoord { x, y }
}

fn crowd_of(npcs: Vec<Npc>) -> Npcs {
    let mut crowd = Npcs::default();
    crowd.sync(&[ChunkCoord { cx: 0, cy: 0 }], |_| npcs.clone());
    crowd
}

#[test]
fn the_body_follows_the_feet_through_a_step() {
    let ground = ground_from(&["......", "......", "......"]);
    let mut crab = Npc::new(NpcKind::Crab, 3, cell(1, 1), 0);
    crab.rest_ticks = 0;
    let standing = crab.body();
    assert_eq!(standing.centre, GridPoint { x: 1.0, y: 1.0 });
    for _ in 0..4 {
        crate::npc::step_npc(&mut crab, &ground, |_| false);
    }
    assert!(crab.step.is_some(), "the crab set off");
    let walking = crab.body();
    let feet = crab.position();
    assert_eq!(walking.centre, feet);
    assert_ne!(walking.centre, standing.centre);
}

#[test]
fn a_body_has_the_size_of_its_logic_scaled_by_its_look() {
    let body = Npc::new(NpcKind::Crab, 3, cell(1, 1), 0).body();
    let (side, height) = NpcKind::Crab.body_size();
    let scale = npc_look(NpcKind::Crab, 3).scale;
    assert!((body.side - side * scale).abs() < 1e-12);
    assert!((body.height - height * scale).abs() < 1e-12);
}

#[test]
fn a_body_reaches_into_every_cell_its_square_overlaps() {
    let body = NpcBody {
        centre: GridPoint { x: 1.45, y: 2.0 },
        side: 0.4,
        elevation: 0.0,
        height: 0.5,
    };
    assert!(body.covers(cell(1, 2)));
    assert!(body.covers(cell(2, 2)));
    assert!(!body.covers(cell(1, 1)));
    assert!(!body.covers(cell(0, 2)));
}

#[test]
fn a_body_is_pressed_by_a_player_touching_it_at_its_level() {
    let body = NpcBody {
        centre: GridPoint { x: 2.0, y: 1.0 },
        side: 0.4,
        elevation: 0.0,
        height: 0.5,
    };
    let at = |x: f64| GridPoint { x, y: 1.0 };
    assert!(body.pressed_by(at(2.3), 0.0));
    assert!(!body.pressed_by(at(2.0 + PLAYER_RADIUS + 0.2 + 0.01), 0.0));
    assert!(
        !body.pressed_by(at(2.0), 0.6),
        "a player above it does not press"
    );
}

#[test]
fn the_player_walks_through_a_character_that_gives_way() {
    let mut crab = Npc::new(NpcKind::Crab, 3, cell(4, 1), 0);
    crab.rest_ticks = 0;
    let mut crowd = crowd_of(vec![crab]);
    let mut ground = ground_from(&["........", "........", "........"]);
    let mut player = create_player(&ground, GridPoint { x: 1.0, y: 1.0 });
    player.walk = GridPoint { x: 1.0, y: 0.0 };
    let start = crowd.iter().next().unwrap().position();
    for _ in 0..240 {
        step_player(&mut player, &mut ground, 1);
        crowd.set_presser(Some((
            GridPoint {
                x: player.x,
                y: player.y,
            },
            player.elevation + player.height,
        )));
        crowd.step(&ground, WorldCoord { x: 0, y: 0 }, 1);
    }
    assert!(player.x > 5.0, "nothing stopped the player: {}", player.x);
    let end = crowd.iter().next().unwrap().position();
    assert_ne!(start, end, "the character moved out of the way");
}
