//! The galaxy: a seed that yields star systems on demand.
//!
//! Systems are identified by `SystemId`; each one is generated purely from the galaxy seed and its
//! id, so the same seed always gives the same systems.

use super::math::hash3;
use super::system::StarSystem;

/// Index of a star system in the galaxy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SystemId(pub u32);

/// Seeded generator of star systems.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Galaxy {
    seed: u64,
}

impl Galaxy {
    pub fn from_seed(seed: u64) -> Self {
        Self { seed }
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// The system the ship starts in.
    pub fn home(&self) -> SystemId {
        SystemId(0)
    }

    /// The system the gate of `id` leads to.
    pub fn next(&self, id: SystemId) -> SystemId {
        SystemId(id.0.wrapping_add(1))
    }

    /// Generates system `id`; pure in `(seed, id)`.
    pub fn system(&self, id: SystemId) -> StarSystem {
        StarSystem::generate(id, hash3(self.seed, i64::from(id.0), 0x5157, 0))
    }
}

#[cfg(test)]
#[path = "galaxy.test.rs"]
mod tests;
