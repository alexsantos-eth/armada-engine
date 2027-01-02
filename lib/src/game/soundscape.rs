use iso::entities::EntityEffect;
use iso::projection::GridPoint;
use iso::services::soundscape::{
    BIRD_CALLS_PACE, BIRDS_PER_TREE, CRICKET_CALLS_PACE, bird_level, crickets_sing, flies_level,
    geyser_level, waves_level, wind_level,
};
use iso::services::{AmbientLoop, AudioService, BIRD_CALLS, SoundEvent};
use iso::sound::{HearingConfig, columns_between, heard_together};

use crate::effects::emitters::{EffectSpot, geyser_burst};
use crate::effects::fire::FireSpot;
use crate::game::soundscape_ground::{nearest_water, on_cricket_ground, trees_in_hearing};
use crate::game::state::Game;

/// Where a spot is, as a point of the grid.
fn point_of(spot: &FireSpot) -> GridPoint {
    GridPoint {
        x: spot.x,
        y: spot.y,
    }
}

/// The steam of the geysers in `effects`, heard from `listener` at `time_ms`.
pub(crate) fn geyser_level_at(listener: GridPoint, effects: &[EffectSpot], time_ms: f64) -> f64 {
    heard_together(
        effects
            .iter()
            .filter(|spot| spot.kind == EntityEffect::Geyser)
            .map(|spot| {
                let gain = HearingConfig::DEFAULT.gain_between(point_of(&spot.at), listener);
                geyser_level(gain, geyser_burst(time_ms, spot.at.phase()))
            }),
    )
}

/// The steam-like buzz of the flies in `effects`, heard from `listener`.
pub(crate) fn flies_level_at(listener: GridPoint, effects: &[EffectSpot]) -> f64 {
    heard_together(
        effects
            .iter()
            .filter(|spot| spot.kind == EntityEffect::Flies)
            .map(|spot| flies_level(columns_between(point_of(&spot.at), listener))),
    )
}

/// The birdsong of trees at `trees` (cell centres), heard from `listener`, scaled by how much birds sing.
pub(crate) fn birds_level(listener: GridPoint, trees: &[GridPoint], phase_level: f64) -> f64 {
    phase_level
        * heard_together(
            trees
                .iter()
                .map(|tree| BIRDS_PER_TREE * HearingConfig::DEFAULT.gain_between(*tree, listener)),
        )
}

impl Game {
    /// Now and then a bird in the trees around sings one phrase, at the volume of the birdsong there.
    fn maybe_call_a_bird(
        &mut self,
        listener: GridPoint,
        phase: iso::lighting::BakePhase,
        frame_ms: f64,
    ) {
        self.since_bird_call_ms += frame_ms.max(0.0);
        if self.since_bird_call_ms < BIRD_CALLS_PACE.gap_ms {
            return;
        }
        let trees = trees_in_hearing(&self.manager, &self.items, listener);
        let level = birds_level(listener, &trees, bird_level(phase));
        if !BIRD_CALLS_PACE.is_due(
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

    /// Now and then, at night on grass, a cricket chirps one phrase: more often than the birds call.
    fn maybe_chirp_a_cricket(
        &mut self,
        listener: GridPoint,
        phase: iso::lighting::BakePhase,
        frame_ms: f64,
    ) {
        self.since_cricket_call_ms += frame_ms.max(0.0);
        if !crickets_sing(phase) || self.since_cricket_call_ms < CRICKET_CALLS_PACE.gap_ms {
            return;
        }
        if !on_cricket_ground(&self.manager, listener)
            || !CRICKET_CALLS_PACE.is_due(
                1.0,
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

    /// Mixes the beds for this frame from the player's position and eases each one there over `frame_ms`.
    pub(crate) fn update_soundscape(&mut self, frame_ms: f64) {
        self.audio.mixer.poll();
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
            .map_or(iso::wind::WindConfig::DEFAULT.strength, |world| {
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
            self.audio.mixer.ease_bed(bed, target, frame_ms);
        }
    }
}

#[cfg(test)]
#[path = "soundscape.test.rs"]
mod tests;
