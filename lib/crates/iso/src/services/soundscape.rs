use crate::ai::NpcKind;
use crate::lighting::BakePhase;
use crate::npc::Npc;
use crate::projection::GridPoint;
use crate::sound::{HearingConfig, RareCall};

use super::audio::SoundEvent;

/// What one tree adds to the birdsong at its full volume: a stand of trees sings, one tree barely does.
pub const BIRDS_PER_TREE: f64 = 0.22;
/// How often a bird sings at full birdsong, in a grove close by at dawn: an event, minutes apart.
pub const BIRD_CALLS_PACE: RareCall = RareCall {
    gap_ms: 120_000.0,
    per_minute: 1.0,
};

/// Geyser level while it only steams, as a share of its level at the height of a burst.
pub const GEYSER_QUIET: f64 = 0.3;

/// How loud the wind blows for a biome of `strength` (its `windStrength`, about 1.5 to 5).
pub fn wind_level(strength: f64, time_ms: f64) -> f64 {
    let base = ((strength - 0.5) / 8.0).clamp(0.05, 0.5);
    let gust = 0.5 + 0.5 * (time_ms / 4100.0).sin() * (time_ms / 2300.0 + 1.3).sin();
    (base * (0.6 + 0.6 * gust)).clamp(0.0, 1.0)
}

/// How much the birds sing in `phase`: most at dawn, less through the day, a few at sunset and none at night.
pub fn bird_level(phase: BakePhase) -> f64 {
    match phase {
        BakePhase::Dawn => 1.0,
        BakePhase::Morning => 0.85,
        BakePhase::Day => 0.7,
        BakePhase::Afternoon => 0.55,
        BakePhase::Sunset => 0.4,
        BakePhase::Dusk => 0.2,
        BakePhase::Night => 0.0,
    }
}

/// A geyser's level from its distance gain and how hard it is blowing (`0.0..=1.0`).
pub fn geyser_level(gain: f64, blow: f64) -> f64 {
    gain * (GEYSER_QUIET + (1.0 - GEYSER_QUIET) * blow.clamp(0.0, 1.0))
}

/// Columns from the water within which the surf is heard.
pub const WAVES_REACH: f64 = 8.0;
/// Loudest the surf gets, at the water's edge.
pub const WAVES_LOUDEST: f64 = 0.7;

/// How loud the surf sounds `nearest` columns from the water (`None` when there is none about).
pub fn waves_level(nearest: Option<f64>) -> f64 {
    let Some(nearest) = nearest.filter(|nearest| nearest.is_finite() && *nearest < WAVES_REACH)
    else {
        return 0.0;
    };
    let left = 1.0 - nearest.max(0.0) / WAVES_REACH;
    WAVES_LOUDEST * left * left
}

/// Whether crickets chirp in `phase`: only at night.
pub fn crickets_sing(phase: BakePhase) -> bool {
    phase == BakePhase::Night
}

/// How often a cricket calls on a night: more often than the birds.
pub const CRICKET_CALLS_PACE: RareCall = RareCall {
    gap_ms: 40_000.0,
    per_minute: 1.5,
};

/// How far a swarm of flies carries, as a share of how far other sources do.
pub const FLIES_HEARING_SCALE: f64 = 2.0;

/// The buzz of a swarm `distance` columns away: it only carries a short way.
pub fn flies_level(distance: f64) -> f64 {
    HearingConfig::DEFAULT.gain(distance * FLIES_HEARING_SCALE) * 0.8
}

/// The sound an animal of `kind` makes when it sets a step down.
pub fn footfall_of(kind: NpcKind) -> Option<SoundEvent> {
    match kind {
        NpcKind::Rabbit => Some(SoundEvent::RabbitHop),
        NpcKind::Crab => Some(SoundEvent::CrabStep),
        NpcKind::Chicken | NpcKind::Hen | NpcKind::Deer => None,
    }
}

/// The footfalls of the animals that set a step down since `before` (their ids and [`Npc::footfalls`] then).
pub fn footfall_sounds<'a>(
    before: &[(u64, u32)],
    npcs: impl IntoIterator<Item = &'a Npc>,
    listener: GridPoint,
) -> Vec<(SoundEvent, f64)> {
    let mut sounds: Vec<(SoundEvent, f64)> = Vec::new();
    for npc in npcs {
        let stepped = before
            .iter()
            .find(|(id, _)| *id == npc.id)
            .is_some_and(|(_, footfalls)| *footfalls != npc.footfalls);
        if !stepped {
            continue;
        }
        let gain = HearingConfig::DEFAULT.gain_between(npc.position(), listener);
        if gain <= 0.0 {
            continue;
        }
        let Some(event) = footfall_of(npc.species) else {
            continue;
        };
        match sounds.iter_mut().find(|(known, _)| *known == event) {
            Some((_, loudest)) => *loudest = loudest.max(gain),
            None => sounds.push((event, gain)),
        }
    }
    sounds
}

#[cfg(test)]
#[path = "soundscape.test.rs"]
mod tests;
