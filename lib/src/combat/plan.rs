use iso::building::{
    BuildEntry, BuildGroup, BuildingCatalog, Raised, fits_by_hand, has_needs, takes_surface,
};
use iso::combat::{Cost, StructureKind, price_of, stood_blueprint};
use iso::entities::{Entity, EntityBlueprint};
use iso::grid::{WorldCoord, WorldRect, to_chunk_coord};
use iso::player::physics::get_player_column;
use iso::projection::GridPoint;
use iso::terrain::TerrainMaterial;

use super::fx::over;
use super::session::point_of;
use crate::game::Game;

/// Ticks what is not a defence takes to fly together: a small thing and what each column of it adds.
const RISE_TICKS: (u32, u32) = (14, 3);

/// What the player chose to build.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Plan {
    /// A structure of the fight, at its first level.
    Defence(StructureKind),
    /// An entry of the building list, in one of its looks.
    Entry { id: String, look: usize },
    /// The blueprint of that id, free of charge: what the editor holds.
    Free(String),
}

impl Plan {
    /// The first look of the entry called `id`.
    pub(crate) fn entry(id: &str) -> Self {
        Self::Entry {
            id: id.to_owned(),
            look: 0,
        }
    }

    /// Its shelf and entry in `catalog`, unless it is a defence.
    pub(crate) fn listed<'a>(
        &self,
        catalog: &'a BuildingCatalog,
    ) -> Option<(&'a BuildGroup, &'a BuildEntry)> {
        match self {
            Self::Defence(_) | Self::Free(_) => None,
            Self::Entry { id, .. } => catalog.entry(id),
        }
    }

    /// How many looks there are to choose from.
    pub(crate) fn looks(&self, catalog: &BuildingCatalog) -> usize {
        self.listed(catalog)
            .map_or(1, |(_, entry)| entry.raises.looks())
    }

    /// Goes on to the next look.
    pub(crate) fn turn(&mut self, catalog: &BuildingCatalog) {
        let looks = self.looks(catalog).max(1);
        if let Self::Entry { look, .. } = self {
            *look = (*look + 1) % looks;
        }
    }

    /// The ground it lays, unless it raises something.
    pub(crate) fn surface(&self, catalog: &BuildingCatalog) -> Option<TerrainMaterial> {
        self.listed(catalog)
            .and_then(|(_, entry)| match entry.raises {
                Raised::Surface(surface) => Some(surface),
                Raised::Looks(_) | Raised::Tool(_) => None,
            })
    }

    /// Whether it goes down in a line while the button is held: a perimeter, the ground and the editor's.
    pub(crate) fn runs_on(&self, catalog: &BuildingCatalog) -> bool {
        match self {
            Self::Defence(kind) => kind.bars() && *kind != StructureKind::Gate,
            Self::Entry { .. } => self.surface(catalog).is_some(),
            Self::Free(_) => true,
        }
    }
}

impl Game {
    /// What `plan` costs the player now.
    pub(crate) fn plan_cost(&self, plan: &Plan) -> Vec<Cost> {
        let cost = match plan {
            Plan::Defence(kind) => self
                .combat
                .catalog
                .level(*kind, 1)
                .map(|level| level.cost.as_slice()),
            Plan::Entry { .. } => plan
                .listed(&self.building)
                .map(|(_, entry)| entry.cost.as_slice()),
            Plan::Free(_) => None,
        };
        price_of(cost.unwrap_or_default(), self.builds_cheap())
    }

    /// The blueprint of the entity `plan` puts on `cell`; `None` for a surface.
    pub(crate) fn plan_blueprint(&self, plan: &Plan, cell: WorldCoord) -> Option<&EntityBlueprint> {
        match plan {
            Plan::Defence(kind) => {
                let base = &self.combat.catalog.level(*kind, 1)?.blueprint;
                let stand = self.combat.fight.stand_on(cell);
                self.blueprint(&stood_blueprint(*kind, base, stand))
            }
            Plan::Entry { look, .. } => {
                let (_, entry) = plan.listed(&self.building)?;
                self.blueprint(entry.raises.look(*look)?)
            }
            Plan::Free(id) => self.blueprint(id),
        }
    }

    /// Columns `plan` covers along x and along y.
    pub(crate) fn plan_size(&self, plan: &Plan) -> (i32, i32) {
        self.plan_blueprint(plan, get_player_column(self.hero_point()))
            .map_or((1, 1), |blueprint| blueprint.shape.size())
    }

    /// Whether what the shelf of `plan` needs stands near `cell`.
    pub(crate) fn plan_allowed(&self, plan: &Plan, cell: WorldCoord) -> bool {
        plan.listed(&self.building)
            .is_none_or(|(group, _)| has_needs(&self.manager, group, cell))
    }

    /// Whether `plan` fits on `cell`.
    pub(crate) fn plan_fits(&self, plan: &Plan, cell: WorldCoord) -> bool {
        if let Some(surface) = plan.surface(&self.building) {
            return takes_surface(&self.manager, cell, surface);
        }
        self.plan_blueprint(plan, cell)
            .is_some_and(|blueprint| fits_by_hand(&self.manager, cell, blueprint).is_some())
    }

    /// Puts `plan` up on `cell`, free of charge; tells whether it did.
    pub(crate) fn put_plan(&mut self, plan: &Plan, cell: WorldCoord) -> bool {
        if let Plan::Defence(kind) = plan {
            return self.put_structure(*kind, cell, 1);
        }
        if !self.plan_fits(plan, cell) {
            return false;
        }
        match plan.surface(&self.building) {
            Some(surface) => self.lay_surface(cell, surface),
            None => self.raise_entity(plan, cell),
        }
    }

    /// Lays `surface` on the ground of `cell`.
    fn lay_surface(&mut self, cell: WorldCoord, surface: TerrainMaterial) -> bool {
        let Some(level) = self
            .manager
            .column_at(cell.x, cell.y)
            .map(|column| column.elevation)
        else {
            return false;
        };
        if self.manager.edit_column(cell, level, surface).is_err() {
            return false;
        }
        if let Some(shadows) = self.shadows.as_mut() {
            shadows.forget(to_chunk_coord(cell));
        }
        let foot = over(point_of(cell), f64::from(level));
        self.combat.fx.dust(foot, 0.6);
        true
    }

    /// Has the entity of `plan` fly together on `cell`.
    fn raise_entity(&mut self, plan: &Plan, cell: WorldCoord) -> bool {
        let Some(blueprint) = self.plan_blueprint(plan, cell).cloned() else {
            return false;
        };
        let Some(level) = fits_by_hand(&self.manager, cell, &blueprint) else {
            return false;
        };
        let entity = Entity::new(cell.x, cell.y, &blueprint, level);
        let entity = match plan {
            Plan::Free(_) => entity,
            _ => entity.built(),
        };
        if !self.manager.put_entity(entity) {
            return false;
        }
        let (wide, deep) = blueprint.shape.size();
        if let Some(parts) = self
            .entity_parts
            .of_sprite(&blueprint.asset.sprite)
            .cloned()
        {
            let ticks = RISE_TICKS.0 + RISE_TICKS.1 * (wide * deep).unsigned_abs();
            self.assemble_parts(&parts, (cell, level), ticks);
        }
        if let Some(shadows) = self.shadows.as_mut() {
            let near = iso::harvest::shadow_area(cell);
            let area = WorldRect {
                max_x: near.max_x + wide - 1,
                max_y: near.max_y + deep - 1,
                ..near
            };
            shadows.erase(&self.manager, area);
        }
        let middle = GridPoint {
            x: f64::from(cell.x) + f64::from(wide - 1) / 2.0,
            y: f64::from(cell.y) + f64::from(deep - 1) / 2.0,
        };
        let spread = 0.9 * f64::from(wide.max(deep));
        self.combat.fx.dust(over(middle, f64::from(level)), spread);
        true
    }
}

#[cfg(test)]
#[path = "plan.test.rs"]
mod tests;
