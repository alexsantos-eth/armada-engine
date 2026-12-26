use super::super::wander::tests::ground_from;
use super::*;
use crate::npc::NpcKind;

const A: ChunkCoord = ChunkCoord { cx: 0, cy: 0 };
const B: ChunkCoord = ChunkCoord { cx: 1, cy: 0 };

fn born_in(chunk: ChunkCoord) -> Vec<Npc> {
    let x = chunk.cx * crate::grid::CHUNK_SIZE;
    vec![
        Npc::new(
            NpcKind::Crab,
            u64::from(x.unsigned_abs()) + 2,
            WorldCoord { x: x + 1, y: 1 },
            0,
        ),
        Npc::new(
            NpcKind::Crab,
            u64::from(x.unsigned_abs()) + 1,
            WorldCoord { x: x + 3, y: 3 },
            0,
        ),
    ]
}

#[test]
fn chunks_bring_and_take_their_characters() {
    let mut npcs = Npcs::default();
    assert!(npcs.is_empty());
    assert!(npcs.sync(&[A, B], born_in));
    assert_eq!(npcs.len(), 4);
    let ids: Vec<u64> = npcs.iter().map(|npc| npc.id).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    assert_eq!(ids, sorted);

    assert!(!npcs.sync(&[A, B], |_| panic!("a live chunk is not born twice")));
    assert!(npcs.sync(&[B], born_in));
    assert_eq!(npcs.len(), 2);
    assert!(npcs.iter().all(|npc| to_chunk_coord(npc.home) == B));
}

#[test]
fn nobody_shares_a_cell_nor_walks_onto_the_player() {
    let ground = ground_from(&["0000", "0000", "0000", "0000"]);
    let player = WorldCoord { x: 2, y: 2 };
    let mut npcs = Npcs::default();
    npcs.sync(&[A], |_| {
        (0..4)
            .map(|index| {
                Npc::new(
                    NpcKind::Crab,
                    index + 1,
                    WorldCoord {
                        x: index as i32,
                        y: 0,
                    },
                    0,
                )
            })
            .collect()
    });
    for _ in 0..5_000 {
        npcs.step(&ground, player, 1);
        let all: Vec<&Npc> = npcs.iter().collect();
        for (index, npc) in all.iter().enumerate() {
            assert!(!npc.claims(player));
            for other in &all[index + 1..] {
                assert!(!other.claims(npc.cell));
                assert!(npc.target().is_none_or(|target| !other.claims(target)));
            }
        }
    }
    assert!(npcs.iter().any(|npc| npc.cell != npc.home));
}

#[test]
fn a_running_player_scares_only_the_skittish_who_are_near() {
    let ground = ground_from(&["0000000000", "0000000000", "0000000000"]);
    let near = Npc::new(NpcKind::Chicken, 1, WorldCoord { x: 4, y: 1 }, 0);
    let far = Npc::new(NpcKind::Chicken, 2, WorldCoord { x: 9, y: 1 }, 0);
    let crab = Npc::new(NpcKind::Crab, 3, WorldCoord { x: 3, y: 1 }, 0);
    let mut npcs = Npcs::default();
    npcs.sync(&[A], |_| vec![near, far, crab]);
    let player = WorldCoord { x: 2, y: 1 };
    npcs.step(&ground, player, 1);
    assert!(npcs.iter().all(|npc| npc.fright.is_none()));
    npcs.set_threat(Some(player));
    npcs.step(&ground, player, 1);
    let frights: Vec<(u64, bool)> = npcs.iter().map(|n| (n.id, n.fright.is_some())).collect();
    assert_eq!(frights, vec![(1, true), (2, false), (3, false)]);
    npcs.set_threat(None);
    npcs.step(&ground, player, 1);
    assert!(npcs.iter().all(|npc| npc.fright.is_none()));
}

#[test]
fn only_the_characters_the_player_presses_on_are_shoved() {
    let ground = ground_from(&["......", "......", "......"]);
    let mut npcs = Npcs::default();
    npcs.sync(&[ChunkCoord { cx: 0, cy: 0 }], |_| {
        vec![
            Npc::new(NpcKind::Crab, 1, WorldCoord { x: 1, y: 1 }, 0),
            Npc::new(NpcKind::Crab, 2, WorldCoord { x: 4, y: 1 }, 0),
        ]
    });
    let at = crate::projection::GridPoint { x: 1.1, y: 1.0 };
    npcs.set_presser(Some((at, 0.0)));
    npcs.step(&ground, WorldCoord { x: 0, y: 0 }, 1);
    let shoved: Vec<bool> = npcs.iter().map(|npc| npc.shove.is_some()).collect();
    assert_eq!(shoved, vec![true, false]);
    npcs.set_presser(None);
    npcs.step(&ground, WorldCoord { x: 0, y: 0 }, 1);
    assert!(npcs.iter().all(|npc| npc.shove.is_none()));
}

#[test]
fn a_walking_player_scares_the_alert_animals_only() {
    let ground = ground_from(&["0000000000", "0000000000", "0000000000"]);
    let bird = Npc::new(NpcKind::Bird, 1, WorldCoord { x: 4, y: 1 }, 0);
    let chicken = Npc::new(NpcKind::Chicken, 2, WorldCoord { x: 4, y: 1 }, 0);
    let mut npcs = Npcs::default();
    npcs.sync(&[A], |_| vec![bird, chicken]);
    let player = WorldCoord { x: 2, y: 1 };
    npcs.set_watcher(Some(player));
    npcs.step(&ground, player, 1);
    let frights: Vec<(u64, bool)> = npcs.iter().map(|n| (n.id, n.fright.is_some())).collect();
    assert_eq!(frights, vec![(1, true), (2, false)]);
}

#[test]
fn a_bird_that_flew_off_leaves_the_crowd() {
    let ground = ground_from(&["000000000000000000000000", "000000000000000000000000"]);
    let mut bird = Npc::new(NpcKind::Bird, 1, WorldCoord { x: 3, y: 1 }, 0);
    bird.rest_ticks = 100;
    let mut npcs = Npcs::default();
    npcs.sync(&[A], |_| vec![bird]);
    let player = WorldCoord { x: 2, y: 1 };
    npcs.set_watcher(Some(player));
    npcs.step(&ground, player, 400);
    assert!(npcs.is_empty());
}
