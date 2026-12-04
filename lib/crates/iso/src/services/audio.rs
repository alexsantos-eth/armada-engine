//! Audio playback contract. The core describes what to play; the client renders it.

use crate::terrain::TerrainMaterial;

/// A one-shot sound requested by the game or its interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SoundEvent {
    Jump,
    /// Double jump from the air: the same chirp, an octave up.
    AirJump,
    Land,
    Footstep,
    Climb,
    /// The player entered the skid.
    Skid,
    /// A blow of the gathering swing lands on what is being harvested.
    HarvestHit,
    /// The last blow: what was being harvested gives way.
    HarvestFell,
    /// A heap of items tossed out of something felled lands on the ground.
    ItemDrop,
    /// The player picks up a heap and it goes into the inventory.
    ItemCollect,
    /// The backpack button opened the inventory.
    InventoryOpen,
    /// The backpack button closed the inventory.
    InventoryClose,
    /// A rabbit lands a step of its stroll.
    RabbitHop,
    /// A crab sets a step down: a couple of clicks of its legs.
    CrabStep,
    /// A bird in the trees around sings one short phrase; the number picks one of [`BIRD_CALLS`]
    /// phrases.
    BirdCall(u8),
    /// The player falls into the water; the volume follows how fast it went in.
    Splash,
    /// The player is thrown back by a body it walked into.
    Bump,
    /// A pickup was refused because the inventory has no room for it.
    InventoryFull,
    /// The jetpack was strapped on.
    JetpackOn,
    /// The jetpack was taken off.
    JetpackOff,
    /// The world was written to the save.
    Save,
    /// Coins went out for something at the market.
    ShopBuy,
    /// Something was sold at the market and coins came in.
    ShopSell,
}

/// How many different bird phrases the client bundles.
pub const BIRD_CALLS: u8 = 3;

/// What the feet land on, for the footsteps: the terrain's surfaces grouped by how they sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Footing {
    Grass,
    Sand,
    /// Bare earth.
    Dirt,
    /// Paths and stairs.
    Stone,
    /// Snow: the grass and the paths of a snowy biome (decided by the client, which knows the biome).
    Snow,
    /// A frozen lake.
    Ice,
}

impl Footing {
    /// How walking on `surface` sounds; `None` on water, where nobody walks.
    pub fn of(surface: TerrainMaterial) -> Option<Self> {
        match surface {
            TerrainMaterial::Grass => Some(Self::Grass),
            TerrainMaterial::Sand => Some(Self::Sand),
            TerrainMaterial::Ground => Some(Self::Dirt),
            TerrainMaterial::Path | TerrainMaterial::Stairs => Some(Self::Stone),
            TerrainMaterial::Ice => Some(Self::Ice),
            TerrainMaterial::Water => None,
        }
    }
}

/// A looping sound the client keeps playing until asked to stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SoundLoop {
    /// Footsteps at a walk on the given footing.
    Walk(Footing),
    /// Footsteps at a run on the given footing.
    Run(Footing),
    Jetpack,
    /// Strokes through the water.
    Swim,
}

/// A bed of sound the world keeps under everything, each at its own volume: the client mixes all of
/// them at once, apart from the player's own loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AmbientLoop {
    Wind,
    /// The steam of the geysers near by, swelling with each burst.
    Geyser,
    /// The surf of the water's edge, heard from the shore and from the water.
    Waves,
    /// Crickets of a warm night, on grass.
    Crickets,
    /// The buzz of the flies around the spots that attract them.
    Flies,
}

/// Audio playback contract.
pub trait AudioService {
    /// Plays a one-shot sound.
    fn play(&mut self, event: SoundEvent);
    /// Plays a one-shot sound scaled to `volume` (0.0..=1.0) of its loudness.
    fn play_with_volume(&mut self, event: SoundEvent, volume: f64) {
        let _ = volume;
        self.play(event);
    }
    /// Plays a one-shot sound raised by `semitones`; a client that cannot shift it plays it as is.
    fn play_pitched(&mut self, event: SoundEvent, semitones: i32) {
        let _ = semitones;
        self.play(event);
    }
    /// Plays `sound` in a loop instead of the current one, or stops looping when `None`.
    fn play_loop(&mut self, sound: Option<SoundLoop>) {
        let _ = sound;
    }
    /// Keeps `sound` playing at `volume` (0.0..=1.0), or silent at `0.0`.
    fn set_ambient(&mut self, sound: AmbientLoop, volume: f64) {
        let _ = (sound, volume);
    }
    /// Sets the master volume (0.0..=1.0).
    fn set_volume(&mut self, volume: f64);
}

#[cfg(test)]
#[path = "audio.test.rs"]
mod tests;
