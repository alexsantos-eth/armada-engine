use iso::debris::{EntityParts, Fragment, blast, build_ms, build_pose_at, shift_to_grid};
use iso::entities::Entity;

use super::debris_view::Placed;

/// An entity going up out of its own debris: the pieces fly in and the entity is put back when they land.
#[derive(Clone)]
pub(crate) struct Assembly {
    parts: EntityParts,
    fragments: Vec<Fragment>,
    /// Columns (x, y) of the anchor tile's centre.
    origin: [f64; 2],
    /// Block the entity stands on.
    base: f64,
    /// Real milliseconds since the first piece left the ground.
    ms: f64,
    /// Real milliseconds the whole build takes.
    length: f64,
    entity: Entity,
}

impl std::fmt::Debug for Assembly {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Assembly({}/{} ms)", self.ms, self.length)
    }
}

impl Assembly {
    /// The build of `entity`, made of `parts`, on the tile centred at `origin` and the block `base`.
    pub(crate) fn new(
        entity: Entity,
        parts: &EntityParts,
        origin: [f64; 2],
        base: f64,
        seed: u64,
    ) -> Self {
        let fragments = blast(parts, seed);
        Self {
            length: build_ms(&fragments),
            parts: parts.clone(),
            fragments,
            origin,
            base,
            ms: 0.0,
            entity,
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

    /// The entity the build raises, to put back once it is done.
    pub(crate) fn into_entity(self) -> Entity {
        self.entity
    }

    /// Every piece that has started to fly, put where the build has taken it.
    pub(crate) fn placed(&self) -> Vec<Placed> {
        self.fragments
            .iter()
            .filter_map(|fragment| {
                let pose = build_pose_at(fragment, self.ms)?;
                let part = &self.parts.parts[fragment.part];
                let moved = shift_to_grid(part.shift);
                Some(Placed {
                    sprite: part.sprite.clone(),
                    at: [
                        self.origin[0] + pose.at[0] - moved.x,
                        self.origin[1] + pose.at[1] - moved.y,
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
