use iso::debris::{EntityParts, Fragment, blast, build_ms, build_pose_at, shift_to_grid};
use iso::grid::WorldCoord;

use super::debris_view::Placed;

/// An entity going up out of its own debris: the pieces fly in while the entity itself is not drawn.
#[derive(Clone, Debug)]
pub(crate) struct Assembly {
    parts: EntityParts,
    fragments: Vec<Fragment>,
    /// The tile it goes up on.
    cell: WorldCoord,
    /// Block the entity stands on.
    base: f64,
    /// Real milliseconds since the first piece left the ground.
    ms: f64,
    /// Real milliseconds the whole build takes.
    length: f64,
    /// How much faster than their own fall the pieces fly, to be done in that time.
    pace: f64,
}

impl Assembly {
    /// The build in `length` ms of an entity made of `parts` on the tile `cell` and the block `base`.
    pub(crate) fn new(
        parts: &EntityParts,
        cell: WorldCoord,
        base: f64,
        (length, seed): (f64, u64),
    ) -> Self {
        let fragments = blast(parts, seed);
        Self {
            pace: build_ms(&fragments) / length.max(1.0),
            length,
            parts: parts.clone(),
            fragments,
            cell,
            base,
            ms: 0.0,
        }
    }

    /// Ages the build by `elapsed_ms` of real time.
    pub(crate) fn age(&mut self, elapsed_ms: f64) {
        self.ms += elapsed_ms.max(0.0);
    }

    /// Whether every piece has landed in its place.
    pub(crate) fn done(&self) -> bool {
        self.ms >= self.length
    }

    /// The tile it goes up on.
    pub(crate) const fn cell(&self) -> WorldCoord {
        self.cell
    }

    /// Every piece that has started to fly, put where the build has taken it.
    pub(crate) fn placed(&self) -> Vec<Placed> {
        let origin = [f64::from(self.cell.x) + 0.5, f64::from(self.cell.y) + 0.5];
        self.fragments
            .iter()
            .filter_map(|fragment| {
                let pose = build_pose_at(fragment, self.ms * self.pace)?;
                let part = &self.parts.parts[fragment.part];
                let moved = shift_to_grid(part.shift);
                Some(Placed {
                    sprite: part.sprite.clone(),
                    at: [
                        origin[0] + pose.at[0] - moved.x,
                        origin[1] + pose.at[1] - moved.y,
                        self.base + pose.at[2],
                    ],
                    scale: pose.scale,
                    alpha: pose.alpha,
                })
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "assembly.test.rs"]
mod tests;
