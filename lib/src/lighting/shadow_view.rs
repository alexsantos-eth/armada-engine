use std::ops::{Deref, DerefMut};

use iso::assets::stairs_sprite_source;
use iso::grid::{ChunkCoord, WorldCoord, WorldRect};
use iso::lighting::BakePhase;
use iso::terrain::{TerrainColumn, TerrainMaterial};
use iso::world::ChunkManager;
use iso_engine::lighting::{BoxMetrics, ShadowVolumes};
use iso_engine::shadows::{
    BakedShadowConfig, BakedShadows, ShadowWorld, SilhouetteMasks, StandingSprite,
};

use crate::game::config::PHASE_TRANSITION_SECONDS;

/// The solid shape of every entity model, written by `artifacts/vox/clay/vox_shadow.py`.
const SHADOW_VOLUMES: &[u8] = include_bytes!("../../content/volumes/shadow-volumes.bin");

/// How the shadows are baked: the engine's defaults, easing in with the colours of a phase.
pub const SHADOWS: BakedShadowConfig = BakedShadowConfig {
    fade_seconds: PHASE_TRANSITION_SECONDS,
    ..BakedShadowConfig::DEFAULT
};

/// Ground shadows draw over the terrain of their own column and under anything standing on it.
pub const GROUND_SHADOW_LAYER: i32 = SHADOWS.layer;

/// The world as the shadows of the engine read it.
pub struct ShadowLand<'a>(pub &'a ChunkManager);

impl ShadowWorld for ShadowLand<'_> {
    type Material = TerrainMaterial;

    fn columns(&self, chunk: ChunkCoord) -> Option<&[TerrainColumn]> {
        self.0.terrain_chunk(chunk)
    }

    fn column_at(&self, cell: WorldCoord) -> Option<TerrainColumn> {
        self.0.column_at(cell.x, cell.y)
    }

    fn standing(&self, chunk: ChunkCoord) -> impl Iterator<Item = StandingSprite<'_>> {
        let entities = self.0.entities_chunk(chunk).unwrap_or_default();
        entities.iter().map(|entity| StandingSprite {
            source: entity.texture_source(),
            cell: WorldCoord {
                x: entity.x(),
                y: entity.y(),
            },
            footprint: entity.footprint(),
            elevation: f64::from(entity.elevation()),
        })
    }

    fn is_loaded(&self, chunk: ChunkCoord) -> bool {
        self.0.is_discovered(chunk)
    }

    fn is_shown(&self, chunk: ChunkCoord) -> bool {
        self.0.is_visible(chunk)
    }

    fn stairs_source(&self, up: WorldCoord) -> Option<&str> {
        stairs_sprite_source(up)
    }
}

/// The baked shadows of every shown chunk, and the phase of the day they are baked for.
pub struct ShadowScene {
    phase: BakePhase,
    baked: BakedShadows,
}

impl ShadowScene {
    /// An empty scene for `phase`, sampling `masks`.
    pub fn new(phase: BakePhase, masks: SilhouetteMasks, metrics: BoxMetrics) -> Self {
        let volumes = ShadowVolumes::read(SHADOW_VOLUMES).unwrap_or_else(|reason| {
            eprintln!("warning: {reason}; entity shadows fall back to their cut-outs");
            ShadowVolumes::default()
        });
        Self {
            phase,
            baked: BakedShadows::with_config(SHADOWS, masks, volumes, metrics, phase.light()),
        }
    }

    /// The phase used by the current bake.
    pub fn phase(&self) -> BakePhase {
        self.phase
    }

    /// Selects a phase and bakes everything again under its light.
    pub fn set_phase(&mut self, phase: BakePhase) {
        self.phase = phase;
        self.baked.set_light(phase.light());
    }

    /// Takes the shadow of what was just removed from the world off the cells of `area`.
    pub fn erase(&mut self, manager: &ChunkManager, area: WorldRect) {
        self.baked.erase(&ShadowLand(manager), area);
    }

    /// Spends the frame's budget bringing the bake up to date for `shown`.
    pub fn update(&mut self, manager: &ChunkManager, shown: &[ChunkCoord], dt_seconds: f32) {
        self.baked.update(&ShadowLand(manager), shown, dt_seconds);
    }

    /// Whether the bake has nothing left to do for `shown`.
    pub fn settled(&self, manager: &ChunkManager, shown: &[ChunkCoord]) -> bool {
        self.baked.settled(&ShadowLand(manager), shown)
    }
}

impl Deref for ShadowScene {
    type Target = BakedShadows;

    fn deref(&self) -> &BakedShadows {
        &self.baked
    }
}

impl DerefMut for ShadowScene {
    fn deref_mut(&mut self) -> &mut BakedShadows {
        &mut self.baked
    }
}

#[cfg(test)]
#[path = "shadow_view.test.rs"]
mod tests;
