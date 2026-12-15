//! The beds of the world, mixed once a frame from where the player stands: the wind of the biome
//! and the geysers on screen.

use iso::entities::EntityEffect;
use iso::projection::GridPoint;
use iso::services::soundscape::{
    BIRD_CALL_GAP_MS, BIRDS_PER_TREE, CRICKET_CALL_GAP_MS, bird_call_due, bird_level, combined,
    cricket_call_due, crickets_sing, distance, distance_gain, ease_volume, flies_level,
    geyser_level, waves_level, wind_level,
};
use iso::services::{AmbientLoop, AudioService, BIRD_CALLS, SoundEvent};

use crate::effects::emitters::{EffectSpot, geyser_burst};
use crate::effects::fire::{FireSpot, spot_phase};
use crate::game::soundscape_ground::{nearest_water, on_cricket_ground, trees_in_hearing};
use crate::game::state::Game;

/// Where a spot is, as a point of the grid.
fn point_of(spot: &FireSpot) -> GridPoint {
    GridPoint {
        x: spot.x,
        y: spot.y,
    }
}

/// The steam of the geysers in `effects`, heard from `listener` at `time_ms` of the wind clock the
/// jets are drawn by, so the sound swells with the burst on screen.
pub(crate) fn geyser_level_at(listener: GridPoint, effects: &[EffectSpot], time_ms: f64) -> f64 {
    combined(
        effects
            .iter()
            .filter(|spot| spot.kind == EntityEffect::Geyser)
            .map(|spot| {
                let gain = distance_gain(distance(point_of(&spot.at), listener));
                geyser_level(gain, geyser_burst(time_ms, spot_phase(&spot.at)))
            }),
    )
}

/// The steam-like buzz of the flies in `effects`, heard from `listener`.
pub(crate) fn flies_level_at(listener: GridPoint, effects: &[EffectSpot]) -> f64 {
    combined(
        effects
            .iter()
            .filter(|spot| spot.kind == EntityEffect::Flies)
            .map(|spot| flies_level(distance(point_of(&spot.at), listener))),
    )
}

/// The birdsong of trees at `trees` (cell centres), heard from `listener`, scaled by how much birds
/// sing in this phase (`phase_level`, from `bird_level`).
pub(crate) fn birds_level(listener: GridPoint, trees: &[GridPoint], phase_level: f64) -> f64 {
    phase_level
        * combined(
            trees
                .iter()
                .map(|tree| BIRDS_PER_TREE * distance_gain(distance(*tree, listener))),
        )
}

impl Game {
    /// Now and then a bird in the trees around sings one phrase, at the volume of the birdsong
    /// there: never within `BIRD_CALL_GAP_MS` of the last one, and rarer with fewer trees or less
    /// light.
    fn maybe_call_a_bird(
        &mut self,
        listener: GridPoint,
        phase: iso::lighting::BakePhase,
        frame_ms: f64,
    ) {
        self.since_bird_call_ms += frame_ms.max(0.0);
        if self.since_bird_call_ms < BIRD_CALL_GAP_MS {
            return;
        }
        let trees = trees_in_hearing(&self.manager, &self.items, listener);
        let level = birds_level(listener, &trees, bird_level(phase));
        if !bird_call_due(
            level,
            frame_ms,
            self.since_bird_call_ms,
            self.bird_random.roll(),
        ) {
            return;
        }
        self.since_bird_call_ms = 0.0;
        let phrase = (self.bird_random.roll() * f64::from(BIRD_CALLS)) as u8;
        self.audio
            .play_with_volume(SoundEvent::BirdCall(phrase.min(BIRD_CALLS - 1)), level);
    }

    /// Now and then, at night on grass, a cricket chirps one phrase: more often than the birds
    /// call, never within `CRICKET_CALL_GAP_MS` of the last one.
    fn maybe_chirp_a_cricket(
        &mut self,
        listener: GridPoint,
        phase: iso::lighting::BakePhase,
        frame_ms: f64,
    ) {
        self.since_cricket_call_ms += frame_ms.max(0.0);
        if !crickets_sing(phase) || self.since_cricket_call_ms < CRICKET_CALL_GAP_MS {
            return;
        }
        if !on_cricket_ground(&self.manager, listener)
            || !cricket_call_due(
                frame_ms,
                self.since_cricket_call_ms,
                self.bird_random.roll(),
            )
        {
            return;
        }
        self.since_cricket_call_ms = 0.0;
        self.audio.play(SoundEvent::CricketCall);
    }

    /// Mixes the beds for this frame from the player's position and eases each one there over
    /// `frame_ms`.
    pub(crate) fn update_soundscape(&mut self, frame_ms: f64) {
        self.audio.poll_ambient();
        let listener = GridPoint {
            x: self.player.x,
            y: self.player.y,
        };
        let phase = self
            .phase_override
            .unwrap_or_else(|| iso::lighting::phase_at(self.clock.tick));
        let cell = iso::player::physics::get_player_column(listener);
        let strength = self
            .manager
            .biomes()
            .map_or(iso::wind::DEFAULT_WIND_STRENGTH, |world| {
                world.biome(cell.x, cell.y).wind_strength
            });
        self.maybe_call_a_bird(listener, phase, frame_ms);
        self.maybe_chirp_a_cricket(listener, phase, frame_ms);
        let targets = [
            (AmbientLoop::Wind, wind_level(strength, self.wind_ms)),
            (
                AmbientLoop::Geyser,
                geyser_level_at(listener, &self.effect_spots, self.wind_ms),
            ),
            (
                AmbientLoop::Waves,
                waves_level(nearest_water(&self.manager, listener)),
            ),
            (
                AmbientLoop::Flies,
                flies_level_at(listener, &self.effect_spots),
            ),
        ];
        for (bed, target) in targets {
            let level = ease_volume(self.audio.ambient_level(bed), target, frame_ms);
            self.audio.set_ambient(bed, level);
        }
    }
}

#[cfg(test)]
#[path = "soundscape.test.rs"]
mod tests;
