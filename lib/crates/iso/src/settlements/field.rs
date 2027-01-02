use std::ops::Deref;
use std::sync::Arc;

use iso_engine_core::settlements as engine;

use super::catalog::{SettlementCatalog, ZoneProfile};
use crate::terrain::{TerrainGenerator, TerrainMaterial};

/// The settlements of a world, laid out by the engine, with what the content grows on each of their zones.
#[derive(Clone, Debug)]
pub struct WorldSettlements {
    laid: engine::WorldSettlements,
    catalog: Arc<SettlementCatalog>,
}

impl Deref for WorldSettlements {
    type Target = engine::WorldSettlements;

    fn deref(&self) -> &Self::Target {
        &self.laid
    }
}

impl WorldSettlements {
    /// Builds the settlement field for `catalog` in the world of `seed`.
    pub fn new(seed: u64, catalog: &SettlementCatalog) -> Self {
        Self {
            laid: engine::WorldSettlements::new(seed, catalog.config.clone())
                .expect("a parsed catalog can be laid out"),
            catalog: Arc::new(catalog.clone()),
        }
    }

    /// The same field laid over the terrain `generator` raises: only grass and earth are built on.
    pub fn on_ground(mut self, generator: TerrainGenerator) -> Self {
        self.laid = self.laid.on_land(move |at| {
            let column = generator.column_at(at);
            let is_land = matches!(
                column.surface,
                TerrainMaterial::Grass | TerrainMaterial::Ground
            );
            is_land.then_some(column.elevation)
        });
        self
    }

    /// The content this field was built from.
    pub fn catalog(&self) -> &SettlementCatalog {
        &self.catalog
    }

    /// The id of the zone owning column `(x, y)`, or `None` out in the wild.
    pub fn zone_id_at(&self, x: i32, y: i32) -> Option<&str> {
        self.zone_at(x, y)
            .map(|zone| self.catalog.zones[zone].id.as_str())
    }

    /// What grows on column `(x, y)`: its zone's profile, or the wilderness profile outside.
    pub fn profile_at(&self, x: i32, y: i32) -> &ZoneProfile {
        self.profile_of(self.zone_at(x, y))
    }

    /// What an already resolved zone grows; `None` is the wilderness outside every settlement.
    pub fn profile_of(&self, zone: Option<usize>) -> &ZoneProfile {
        match zone {
            Some(zone) => &self.catalog.zones[zone].profile,
            None => &self.catalog.wilderness,
        }
    }

    /// How thickly an already resolved zone grows its greenery; `0` plants none.
    pub fn greens_of(&self, zone: Option<usize>) -> f64 {
        match zone {
            Some(zone) => self.catalog.zones[zone].profile.greens,
            None => 0.0,
        }
    }

    /// The spacing the greenery of `zone` keeps at `distance` columns from the nearest building.
    pub fn greens_spacing(&self, zone: Option<usize>, distance: f64) -> Option<f64> {
        let density = self.greens_of(zone);
        if density <= 0.0 {
            return None;
        }
        let rules = &self.catalog.greens;
        let reach = (rules.far - rules.near).max(f64::EPSILON);
        let share = ((distance - rules.near) / reach).clamp(0.0, 1.0);
        let spacing = rules.tight + (rules.spacing - rules.tight) * share;
        Some((spacing / density).max(1.0))
    }
}

#[cfg(test)]
#[path = "field.test.rs"]
mod tests;
