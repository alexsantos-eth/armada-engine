//! Landing: maps a planet to the seed of the world generated when landing on it.

use super::system::PlanetId;

/// World seed for `planet`. Every planet returns `game_seed` today; hook for PLANETAS.md.
pub fn world_seed_for(_planet: PlanetId, game_seed: u64) -> u64 {
    game_seed
}

#[cfg(test)]
#[path = "landing.test.rs"]
mod tests;
