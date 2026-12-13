//! Deterministic placement of entities over materialized terrain columns.

use crate::entities::blueprint::{EntityBlueprint, EntityCatalog};
use crate::entities::entity::{Entity, get_entity_footprint_for, get_shape_footprint};
use std::collections::HashMap;

use crate::biomes::field::WorldBiomes;
use crate::grid::{CellMap, SpatialIndex, WorldCoord};
use crate::terrain::{TerrainColumn, TerrainMaterial};

/// Result of placing every eligible definition over the given columns.
pub struct PlacementResult {
    /// Placed entities, in definition order then column order.
    pub entities: Vec<Entity>,
    /// Spatial index over every placed entity's whole footprint.
    pub index: SpatialIndex<Entity>,
}

/// Minimum free blocks between instances of the same entity when the catalog does not say
/// otherwise.
const DEFAULT_GAP: i32 = 1;

/// Columns per instance of one blueprint, on average.
const DEFAULT_DENSITY: u64 = 400;

/// Deterministic roll for one blueprint at one column, used as its spawn chance.
fn placement_roll(id: &str, x: i32, y: i32) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x1000_0000_01b3;
    let mut hash = OFFSET;
    for byte in id
        .as_bytes()
        .iter()
        .copied()
        .chain(x.to_le_bytes())
        .chain(y.to_le_bytes())
    {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(PRIME);
    }
    hash ^= hash >> 30;
    hash = hash.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    hash ^= hash >> 27;
    hash = hash.wrapping_mul(0x94d0_49bb_1331_11eb);
    hash ^ (hash >> 31)
}

/// Lookups shared by every placement check of one placement pass.
pub struct PlacementContext<'a> {
    columns: &'a CellMap<TerrainColumn>,
    placed: &'a mut SpatialIndex<Entity>,
}

impl<'a> PlacementContext<'a> {
    pub fn new(columns: &'a CellMap<TerrainColumn>, placed: &'a mut SpatialIndex<Entity>) -> Self {
        Self { columns, placed }
    }

    pub fn column(&self, x: i32, y: i32) -> Option<&TerrainColumn> {
        self.columns.get(WorldCoord { x, y }).ok().flatten()
    }

    pub fn is_taken(&self, x: i32, y: i32) -> bool {
        self.placed.is_occupied(WorldCoord { x, y })
    }
}

/// A validated position for one entity instance.
pub struct Placement {
    pub anchor: WorldCoord,
    pub footprint: Vec<WorldCoord>,
    pub elevation: i32,
}

/// How thickly the world is populated, and how close instances of one type may stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlacementRules {
    /// Free blocks required between instances of the same type (Chebyshev, diagonals included).
    pub gap: i32,
    /// Columns per instance of one blueprint, on average. One always places.
    pub density: u64,
}

impl Default for PlacementRules {
    fn default() -> Self {
        Self {
            gap: DEFAULT_GAP,
            density: DEFAULT_DENSITY,
        }
    }
}

/// One-off content for the placement pass: the world's biomes, the wfc catalogue and the seed.
#[derive(Clone, Copy)]
pub struct PlacementContent<'a> {
    /// The biomes tree species grow in; biome-claimed blueprints never enter the wfc pass.
    pub biomes: Option<&'a WorldBiomes>,
    /// The wfc catalogue for everything else; `None` keeps the plain density roll.
    pub wfc: Option<&'a crate::entities::wfc::WfcCatalog>,
    /// The settlements whose semantic zones reshape what grows where; `None` grows a zoneless
    /// world, where every column reads the weights and the tree coverage as written.
    pub settlements: Option<&'a crate::settlements::WorldSettlements>,
    /// The seed the solver's rolls draw from.
    pub seed: u64,
}

/// Where a [`PlacementPass`] is: the blueprints one by one, then the three passes that follow.
enum PassStage {
    /// The ship at the spawn, before anything else claims the ground.
    Crash,
    Blueprint(usize),
    Lots,
    /// The wfc solve, started on the first step of the stage.
    Wfc(Option<Box<(crate::entities::wfc::WfcSolve, Vec<bool>)>>),
    Greens,
    Done,
}

/// The placement of one chunk as a pass that can stop between steps: each [`advance`] does one
/// blueprint or one of the later passes, so a caller without threads can spread it over frames.
/// It holds no borrow of its inputs; the caller hands the same ones to every step.
///
/// [`advance`]: PlacementPass::advance
pub struct PlacementPass {
    columns_map: CellMap<TerrainColumn>,
    placed: SpatialIndex<Entity>,
    entities: Vec<Entity>,
    by_surface: HashMap<TerrainMaterial, Vec<usize>>,
    zone_of: Option<Vec<Option<usize>>>,
    biome_of: Vec<usize>,
    formation_of: Vec<Option<usize>>,
    stage: PassStage,
}

impl PlacementPass {
    /// Indexes `columns` and samples biome, formation and settlement zone once per column.
    #[must_use]
    pub fn new(columns: &[TerrainColumn], content: PlacementContent<'_>) -> Self {
        let mut columns_map = CellMap::new();
        for column in columns {
            let _ = columns_map.insert(column.coord, *column);
        }
        let mut by_surface: HashMap<TerrainMaterial, Vec<usize>> = HashMap::new();
        for (index, column) in columns.iter().enumerate() {
            by_surface.entry(column.surface).or_default().push(index);
        }
        let zone_of = content.settlements.map(|settlements| {
            let coords: Vec<WorldCoord> = columns.iter().map(|column| column.coord).collect();
            settlements.zones_over(&coords)
        });
        let mut biome_of = Vec::with_capacity(columns.len());
        let mut formation_of = Vec::with_capacity(columns.len());
        for column in columns {
            match content.biomes {
                Some(world) => {
                    biome_of.push(world.biome_index(column.coord.x, column.coord.y));
                    formation_of.push(world.formation(column.coord.x, column.coord.y));
                }
                None => {
                    biome_of.push(0);
                    formation_of.push(None);
                }
            }
        }
        Self {
            columns_map,
            placed: SpatialIndex::new(),
            entities: Vec::new(),
            by_surface,
            zone_of,
            biome_of,
            formation_of,
            stage: PassStage::Crash,
        }
    }

    /// Whether every pass has run.
    #[must_use]
    pub fn is_done(&self) -> bool {
        matches!(self.stage, PassStage::Done)
    }

    /// Does the next unit of work with the same inputs `new` was given; returns whether the pass
    /// is done.
    pub fn advance(
        &mut self,
        columns: &[TerrainColumn],
        catalog: &EntityCatalog,
        rules: PlacementRules,
        content: PlacementContent<'_>,
    ) -> bool {
        match self.stage {
            PassStage::Crash => {
                if let Some(ship) = crate::entities::crash_site::raise_crashed_ship(
                    columns,
                    catalog,
                    &mut self.placed,
                    crate::entities::crash_site::spawn_centre(content.settlements),
                ) {
                    self.entities.push(ship);
                }
                self.stage = PassStage::Blueprint(0);
            }
            PassStage::Blueprint(index) => match catalog.entities.get(index) {
                Some(blueprint) => {
                    self.place_blueprint(columns, blueprint, rules, content);
                    self.stage = PassStage::Blueprint(index + 1);
                }
                None => self.stage = PassStage::Lots,
            },
            PassStage::Lots => {
                if let Some(settlements) = content.settlements {
                    let mut raised = crate::entities::lots::raise_lots(
                        columns,
                        catalog,
                        &mut self.placed,
                        crate::entities::lots::LotsContent {
                            settlements,
                            seed: content.seed,
                        },
                    );
                    self.entities.append(&mut raised);
                    let mut posts = crate::entities::signposts::raise_signposts(
                        columns,
                        catalog,
                        &mut self.placed,
                        settlements,
                    );
                    self.entities.append(&mut posts);
                }
                self.stage = PassStage::Wfc(None);
            }
            PassStage::Wfc(_) => self.advance_wfc(columns, catalog, content),
            PassStage::Greens => {
                if let Some(settlements) = content.settlements {
                    let standing = self.entities.clone();
                    let mut greens = crate::entities::greenery::plant_greens(
                        columns,
                        catalog,
                        &standing,
                        &mut self.placed,
                        crate::entities::greenery::GreensContent {
                            settlements,
                            biomes: content.biomes,
                            seed: content.seed,
                        },
                    );
                    self.entities.append(&mut greens);
                }
                self.stage = PassStage::Done;
            }
            PassStage::Done => {}
        }
        self.is_done()
    }

    /// The finished placement; call once [`is_done`](Self::is_done).
    #[must_use]
    pub fn finish(self) -> PlacementResult {
        PlacementResult {
            entities: self.entities,
            index: self.placed,
        }
    }

    /// One step of the wfc pass; leaves for the greenery when the solve is done or there is no
    /// catalogue.
    fn advance_wfc(
        &mut self,
        columns: &[TerrainColumn],
        catalog: &EntityCatalog,
        content: PlacementContent<'_>,
    ) {
        use crate::entities::wfc::{WfcContent, WfcSolve, claimed_by_biomes};
        let Some(wfc) = content.wfc else {
            self.stage = PassStage::Greens;
            return;
        };
        let wfc_content = WfcContent::new(wfc, content.seed).in_settlements(content.settlements);
        let PassStage::Wfc(solve) = &mut self.stage else {
            return;
        };
        let running = solve.get_or_insert_with(|| {
            Box::new((
                WfcSolve::new(columns, catalog, wfc_content, &self.placed),
                claimed_by_biomes(catalog, content.biomes),
            ))
        });
        let (solve, claimed) = &mut **running;
        if solve.advance(columns, catalog, wfc_content, claimed) {
            let PassStage::Wfc(Some(running)) =
                std::mem::replace(&mut self.stage, PassStage::Greens)
            else {
                return;
            };
            let (solve, _) = *running;
            let mut grown = solve.finish(columns, catalog, &mut self.placed);
            self.entities.append(&mut grown);
        }
    }

    /// The biome pass for one blueprint: its anchors, in column order.
    fn place_blueprint(
        &mut self,
        columns: &[TerrainColumn],
        blueprint: &EntityBlueprint,
        rules: PlacementRules,
        content: PlacementContent<'_>,
    ) {
        if blueprint.npc.is_some() {
            return;
        }
        let biomes = content.biomes;
        let gated = biomes.map(|world| world.species_of(&blueprint.id));
        let biome_claimed = gated
            .as_ref()
            .is_some_and(|memberships| !memberships.is_empty());
        if content.wfc.is_some() && !biome_claimed {
            return;
        }
        let Some(anchor_surface) = blueprint.placement.surfaces.first() else {
            return;
        };
        let mut anchor_surfaces = vec![*anchor_surface];
        for &extra in &blueprint.placement.additional_surfaces {
            if !anchor_surfaces.contains(&extra) {
                anchor_surfaces.push(extra);
            }
        }
        let empty: Vec<usize> = Vec::new();
        let anchors: Vec<usize> = anchor_surfaces
            .iter()
            .flat_map(|surface| {
                self.by_surface
                    .get(surface)
                    .unwrap_or(&empty)
                    .iter()
                    .copied()
            })
            .collect();
        for &index in &anchors {
            let column = &columns[index];
            let anchor = column.coord;
            match &gated {
                Some(memberships) if !memberships.is_empty() => {
                    let biome = self.biome_of[index];
                    let allowed = memberships
                        .iter()
                        .find(|(biome_of, _)| *biome_of == biome)
                        .is_some_and(|&(_, species)| self.formation_of[index] == Some(species));
                    if !allowed {
                        continue;
                    }
                    if self
                        .zone_of
                        .as_ref()
                        .is_some_and(|zones| zones[index].is_some())
                    {
                        continue;
                    }
                }
                _ => {
                    if rules.density > 1
                        && !placement_roll(&blueprint.id, anchor.x, anchor.y)
                            .is_multiple_of(rules.density)
                    {
                        continue;
                    }
                }
            }
            let mut context = PlacementContext::new(&self.columns_map, &mut self.placed);
            let Some(placement) = find_placement(anchor, blueprint, &mut context, rules.gap) else {
                continue;
            };
            let entity = Entity::new(
                placement.anchor.x,
                placement.anchor.y,
                blueprint,
                placement.elevation,
            );
            if self
                .placed
                .insert(entity.clone(), &placement.footprint)
                .is_err()
            {
                continue;
            }
            self.entities.push(entity);
        }
    }
}

/// Places entities over `columns`: the biome pass first, then a building on every settlement lot,
/// then the wfc solver for the rest, and last the greenery of any settlement covering them.
#[must_use = "place entities before discovering more chunks"]
pub fn place_entities_with_content(
    columns: &[TerrainColumn],
    catalog: &EntityCatalog,
    rules: PlacementRules,
    content: PlacementContent<'_>,
) -> PlacementResult {
    let mut pass = PlacementPass::new(columns, content);
    while !pass.advance(columns, catalog, rules, content) {}
    pass.finish()
}

/// Validates one instance of `blueprint` anchored at `anchor` over `columns`, with `placed` already
/// standing: what an editor asks before it puts an entity down by hand.
pub fn placement_by_hand(
    anchor: WorldCoord,
    blueprint: &EntityBlueprint,
    columns: &[TerrainColumn],
    placed: &[Entity],
) -> Option<Placement> {
    let mut columns_map = CellMap::new();
    for column in columns {
        let _ = columns_map.insert(column.coord, *column);
    }
    let mut index = SpatialIndex::new();
    for entity in placed {
        let footprint = get_entity_footprint_for(entity);
        let _ = index.insert(entity.clone(), &footprint);
    }
    let mut context = PlacementContext::new(&columns_map, &mut index);
    find_placement(anchor, blueprint, &mut context, 0)
}

/// Validates one instance of `blueprint` anchored on `column`.
pub(crate) fn find_placement(
    anchor: WorldCoord,
    blueprint: &EntityBlueprint,
    context: &mut PlacementContext,
    gap: i32,
) -> Option<Placement> {
    let shape = &blueprint.shape;
    let surfaces = &blueprint.placement.surfaces;

    let anchor_cell = context.column(anchor.x, anchor.y)?;
    if !blueprint.placement.allows_on(anchor_cell.surface) {
        return None;
    }
    if anchor_cell.surface != surfaces[0]
        && !blueprint
            .placement
            .additional_surfaces
            .contains(&anchor_cell.surface)
    {
        return None;
    }
    if context.is_taken(anchor.x, anchor.y) {
        return None;
    }

    let water = surfaces.contains(&TerrainMaterial::Water);
    let land = surfaces.iter().any(|s| *s != TerrainMaterial::Water);
    let reaches_over_water = water && land;

    let mut elevation: Option<i32> = None;
    for (across, along) in
        (0..shape.width.max(1)).flat_map(|r| (0..shape.length.max(1)).map(move |c| (r, c)))
    {
        let (dx, dy) = shape.offset_of(along, across);
        let (x, y) = (anchor.x + dx, anchor.y + dy);
        let cell = context.column(x, y)?;
        if !blueprint.placement.allows_on(cell.surface) {
            return None;
        }
        let required = surfaces
            .get(shape.slot_of(surfaces.len(), along, across))
            .copied()
            .unwrap_or(surfaces[0]);
        let stands_on_anchor = (along, across) == (0, 0)
            && blueprint
                .placement
                .additional_surfaces
                .contains(&cell.surface);
        if cell.surface != required && !stands_on_anchor {
            return None;
        }
        if context.is_taken(x, y) {
            return None;
        }
        if reaches_over_water && required == TerrainMaterial::Water {
            continue;
        }
        let e = cell.elevation;
        elevation = match elevation {
            None => Some(e),
            Some(prev) if prev == e => Some(e),
            _ => return None,
        };
    }

    if gap > 0 {
        let (nx, ny) = shape.size();
        let (last_x, last_y) = (anchor.x + nx - 1, anchor.y + ny - 1);
        let rect = crate::grid::WorldRect {
            min_x: anchor.x - gap,
            min_y: anchor.y - gap,
            max_x: last_x + gap,
            max_y: last_y + gap,
        };
        if context
            .placed
            .any_in_rect(rect, |e| e.type_() == blueprint.id)
        {
            return None;
        }
    }

    Some(Placement {
        anchor,
        footprint: get_shape_footprint(anchor, shape),
        elevation: elevation.unwrap_or(0),
    })
}

#[cfg(test)]
#[path = "placement.test.rs"]
mod tests;
