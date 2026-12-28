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
    /// A bird in the trees around sings one short phrase; the number picks one of [`BIRD_CALLS`] phrases.
    BirdCall(u8),
    /// A cricket in the grass chirps a short phrase, on a night now and then.
    CricketCall,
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
    /// The player lets a stone fly.
    Throw,
    /// A dart tower shoots.
    DartShot,
    /// A boulder tower throws.
    BoulderShot,
    /// A boulder bursts on the ground.
    BoulderBurst,
    /// The wisp leaves the player's side for a raider.
    WispLeap,
    /// The wisp sets a raider on fire.
    WispStrike,
    /// A beaten raider bursts into its clay.
    RaiderBurst,
    /// A structure finishes putting itself together.
    TowerReady,
    /// The ring of a new upgrade.
    Nova,
    /// A tower breathes fire.
    FlameBreath,
    /// A bolt of light goes off.
    Bolt,
    /// The player touches a boon.
    Boon,
    /// Something hits a raider.
    RaiderHit,
    /// A raider falls apart.
    RaiderFall,
    /// The player takes in a spark of experience.
    SparkCollect,
    /// A raider's blow lands on the player.
    PlayerHurt,
    /// The player falls.
    PlayerFall,
    /// The player reached a new level.
    LevelUp,
    /// The player picked the upgrade of a level.
    Upgrade,
    /// A raid is coming.
    RaidHorn,
    /// A raid is over.
    RaidCleared,
    /// A structure was built or raised.
    TowerBuild,
    /// A gate opens or shuts.
    GateSwing,
    /// A structure came down.
    TowerFall,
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
}

/// A bed of sound the world keeps under everything, each at its own volume: the client mixes all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AmbientLoop {
    Wind,
    /// The steam of the geysers near by, swelling with each burst.
    Geyser,
    /// The surf of the water's edge, heard from the shore and from the water.
    Waves,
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
