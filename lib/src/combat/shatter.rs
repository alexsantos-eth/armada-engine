use iso::grid::{ChunkCoord, to_chunk_coord};
use iso::harvest::blast_targets;
use iso::player::physics::get_player_column;
use iso::projection::GridPoint;
use iso::services::SoundEvent;

use super::fx::over;
use crate::game::Game;

/// How loud what an explosion breaks is.
const CRASH: f64 = 0.7;

/// The chunk `centre` and the eight around it.
fn around(centre: ChunkCoord) -> impl Iterator<Item = ChunkCoord> {
    (0..9).map(move |index| ChunkCoord {
        cx: centre.cx + index % 3 - 1,
        cy: centre.cy + index / 3 - 1,
    })
}

impl Game {
    /// Blows up over the ground at `(at, level)`, drawn `height` blocks up, and breaks what `radius` columns reach.
    pub(crate) fn blow_up(&mut self, (at, level): (GridPoint, f64), (height, radius): (f64, f64)) {
        self.combat.fx.explode(over(at, height), radius);
        if self.maker.is_some() {
            return;
        }
        let centre = to_chunk_coord(get_player_column(at));
        let manager = &self.manager;
        let nearby = around(centre)
            .filter_map(|coord| manager.entities_chunk(coord))
            .flatten();
        let broken = blast_targets((at, level), radius, nearby, &self.items);
        let mut crashed = false;
        for one in broken {
            let yields = self
                .items
                .harvest_rule(&one.target.blueprint)
                .map_or_else(Vec::new, |rule| rule.yields.clone());
            crashed |= self.fell(&one.target, &yields, one.push).is_some();
        }
        if crashed {
            self.hear(SoundEvent::HarvestFell, CRASH);
        }
    }
}

#[cfg(test)]
#[path = "shatter.test.rs"]
mod tests;
