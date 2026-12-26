use std::collections::HashSet;

use super::wander::{Npc, step_npc};
use crate::grid::{ChunkCoord, WorldCoord, to_chunk_coord};
use crate::player::PlayerGround;
use crate::projection::GridPoint;

/// The characters of the chunks that are live, in the order of their ids.
#[derive(Clone, Debug, Default)]
pub struct Npcs {
    list: Vec<Npc>,
    chunks: HashSet<ChunkCoord>,
    /// Where a running player is, if one is: the skittish animals near it bolt.
    threat: Option<WorldCoord>,
    /// Where the player is, however it moves: the alert animals near it take wing.
    watcher: Option<WorldCoord>,
    /// Where the player's body is and the level of its feet: whoever it presses on gives way.
    presser: Option<(GridPoint, f64)>,
}

impl Npcs {
    /// Matches the crowd to the chunks in `live`: the characters at home in a chunk that left are dropped.
    pub fn sync(
        &mut self,
        live: &[ChunkCoord],
        mut spawn: impl FnMut(ChunkCoord) -> Vec<Npc>,
    ) -> bool {
        let wanted: HashSet<ChunkCoord> = live.iter().copied().collect();
        let before = self.list.len();
        let mut changed = false;
        if self.chunks.iter().any(|chunk| !wanted.contains(chunk)) {
            self.chunks.retain(|chunk| wanted.contains(chunk));
            self.list
                .retain(|npc| wanted.contains(&to_chunk_coord(npc.home)));
            changed = self.list.len() != before;
        }
        for &chunk in live {
            if !self.chunks.insert(chunk) {
                continue;
            }
            let born = spawn(chunk);
            changed |= !born.is_empty();
            self.list.extend(born);
        }
        if changed {
            self.list.sort_by_key(|npc| npc.id);
        }
        changed
    }

    /// Tells the crowd where a running player is (`None` when nobody runs).
    pub fn set_threat(&mut self, threat: Option<WorldCoord>) {
        self.threat = threat;
    }

    /// Tells the crowd where the player is, however it moves: the alert animals near it take wing.
    pub fn set_watcher(&mut self, watcher: Option<WorldCoord>) {
        self.watcher = watcher;
    }

    /// Tells the crowd where the player's body is and its feet's level (`None` when it does not push anybody).
    pub fn set_presser(&mut self, presser: Option<(GridPoint, f64)>) {
        self.presser = presser;
    }

    /// Steps everybody `ticks` ticks, in id order.
    pub fn step<G: PlayerGround>(&mut self, ground: &G, player: WorldCoord, ticks: u32) {
        for _ in 0..ticks {
            for index in 0..self.list.len() {
                let mut npc = self.list[index];
                let alert = npc.gait.flee.is_some_and(|flee| flee.alert);
                npc.fright = self
                    .threat
                    .or(self.watcher.filter(|_| alert))
                    .filter(|threat| {
                        npc.gait.flee.is_some_and(|flee| {
                            (threat.x - npc.cell.x).abs() <= flee.radius
                                && (threat.y - npc.cell.y).abs() <= flee.radius
                        })
                    });
                npc.shove = self
                    .presser
                    .filter(|(point, feet)| npc.body().pressed_by(*point, *feet))
                    .map(|(point, _)| point);
                let others = &self.list;
                step_npc(&mut npc, ground, |cell| {
                    cell == player
                        || others
                            .iter()
                            .enumerate()
                            .any(|(other, held)| other != index && held.claims(cell))
                });
                self.list[index] = npc;
            }
            self.list.retain(|npc| !npc.gone);
        }
    }

    /// Everybody, in id order.
    pub fn iter(&self) -> impl Iterator<Item = &Npc> {
        self.list.iter()
    }

    /// How many characters are alive.
    pub fn len(&self) -> usize {
        self.list.len()
    }

    /// Whether nobody is alive.
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
}

#[cfg(test)]
#[path = "crowd.test.rs"]
mod tests;
