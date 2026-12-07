//! Wave function collapse placement for the blueprints the biomes do not claim.

use std::collections::{HashMap, HashSet};

use crate::entities::blueprint::{EntityBlueprint, EntityCatalog};
use crate::entities::entity::{Entity, get_shape_footprint};
use crate::grid::{SpatialIndex, WorldCoord};
use crate::settlements::WorldSettlements;
use crate::terrain::{TerrainColumn, TerrainMaterial};

/// The schema version of the wfc content this validator accepts.
pub const WFC_SCHEMA_VERSION: u32 = 2;

/// A namespaced tape for the rolls of one chunk.
const ROLL_LABEL: &str = "wfc-placement:roll";

/// A namespaced tape for the clump noise of each `clusters` key.
const CLUSTER_LABEL: &str = "wfc-placement:cluster";

/// Validation of the `data/wfc.json` catalogue.
#[derive(Clone, Debug, PartialEq)]
pub enum WfcError {
    /// The JSON itself could not be read.
    Json(String),
    /// The declared schema is not the one this engine understands.
    UnsupportedSchema {
        /// What the file declared.
        found: u32,
        /// What this engine accepts.
        expected: u32,
    },
    /// The weight of nothing was not a positive, finite number.
    InvalidEmptyWeight {
        /// What the file declared.
        found: f64,
    },
    /// A weight was not a finite number of zero or more (zero keeps a blueprint out of the solve).
    InvalidWeight {
        /// The blueprint the weight was declared for.
        blueprint: String,
    },
    /// A weight is declared for a blueprint the entity catalogue does not have.
    UnknownBlueprint {
        /// The missing blueprint.
        blueprint: String,
    },
    /// A blueprint no biome claims has no weight, so it would silently stop growing.
    MissingBlueprint {
        /// The missing blueprint.
        blueprint: String,
    },
    /// A `maxPerChunk` entry names neither a blueprint nor a family.
    UnknownCapKey {
        /// The key as written.
        key: String,
    },
    /// A `maxPerChunk` cap was not a positive, finite number.
    InvalidCap {
        /// The key the cap was declared under.
        key: String,
        /// What the file declared.
        found: f64,
    },
    /// An empty family can never produce an entity, so its cap could never fire.
    EmptyFamily {
        /// The family as written.
        family: String,
    },
    /// A blueprint joins two families, making its count ambiguous.
    BlueprintInTwoFamilies {
        /// The blueprint in both families.
        blueprint: String,
        /// The first family named in file order.
        first: String,
        /// The second family named in file order.
        second: String,
    },
    /// A family id that is also a blueprint id, making `maxPerChunk` lookups ambiguous.
    FamilyCollidesWithBlueprint {
        /// The offending id.
        family: String,
    },
    /// A `clusters` rule lists a member the entity catalogue does not have.
    UnknownClusterMember {
        /// The cluster the member was listed in.
        key: String,
        /// The missing blueprint.
        blueprint: String,
    },
    /// A `clusters` rule has no members, a scale or multiplier that is not positive and finite,
    /// or a threshold outside `[0, 1]`.
    InvalidCluster {
        /// The key the rule was declared under.
        key: String,
    },
}

impl std::fmt::Display for WfcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WfcError::Json(reason) => write!(f, "wfc JSON could not be parsed: {reason}"),
            WfcError::UnsupportedSchema { found, expected } => write!(
                f,
                "unsupported wfc schema version {found}, expected {expected}"
            ),
            WfcError::InvalidEmptyWeight { found } => {
                write!(
                    f,
                    "emptyWeight must be a positive, finite number, got {found}"
                )
            }
            WfcError::InvalidWeight { blueprint } => write!(
                f,
                "blueprint {blueprint} has an invalid weight: expected a finite number of zero or more"
            ),
            WfcError::UnknownBlueprint { blueprint } => {
                write!(
                    f,
                    "wfc references blueprint {blueprint}, which the entity catalogue does not have"
                )
            }
            WfcError::MissingBlueprint { blueprint } => write!(
                f,
                "blueprint {blueprint} is not claimed by any biome and has no wfc weight: it would never grow"
            ),
            WfcError::UnknownCapKey { key } => {
                write!(
                    f,
                    "maxPerChunk references {key}, which is neither a family nor a blueprint"
                )
            }
            WfcError::InvalidCap { key, found } => {
                write!(
                    f,
                    "maxPerChunk cap for {key} must be a positive, finite number, got {found}"
                )
            }
            WfcError::UnknownClusterMember { key, blueprint } => write!(
                f,
                "cluster {key} lists {blueprint}, which the entity catalogue does not have"
            ),
            WfcError::InvalidCluster { key } => write!(
                f,
                "cluster {key} needs members, a positive scale, inside and outside, and a threshold in [0, 1]"
            ),
            WfcError::EmptyFamily { family } => {
                write!(
                    f,
                    "family {family} has no members and can never produce an entity"
                )
            }
            WfcError::BlueprintInTwoFamilies {
                blueprint,
                first,
                second,
            } => write!(
                f,
                "blueprint {blueprint} belongs to both family {first} and family {second}"
            ),
            WfcError::FamilyCollidesWithBlueprint { family } => {
                write!(f, "family id {family} collides with a blueprint id")
            }
        }
    }
}

impl std::error::Error for WfcError {}

/// Where one key grows in clumps: its weight follows a smooth noise field, `inside` the clumps
/// and `outside` between them.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct ClusterRule {
    /// The blueprints that grow in the same clumps.
    pub members: Vec<String>,
    /// Cells per cycle of the noise: the clump size.
    pub scale: f64,
    /// The noise value above which a cell is in a clump, in `[0, 1]`.
    pub threshold: f64,
    /// The weight multiplier inside a clump.
    pub inside: f64,
    /// The weight multiplier between clumps.
    pub outside: f64,
}

/// How wide the blend between "outside" and "inside" is, in noise units.
const CLUSTER_EDGE: f64 = 0.12;

impl ClusterRule {
    /// The weight multiplier given the noise value of a cell.
    fn factor(&self, noise: f64) -> f64 {
        let t = ((noise - self.threshold) / CLUSTER_EDGE * 0.5 + 0.5).clamp(0.0, 1.0);
        self.outside + (self.inside - self.outside) * t * t * (3.0 - 2.0 * t)
    }
}

#[derive(serde::Deserialize)]
struct RawWfcCatalog {
    #[serde(rename = "schemaVersion")]
    schema_version: u32,
    #[serde(rename = "emptyWeight")]
    empty_weight: f64,
    weights: HashMap<String, f64>,
    #[serde(default)]
    families: HashMap<String, Vec<String>>,
    #[serde(default, rename = "maxPerChunk")]
    max_per_chunk: HashMap<String, f64>,
    #[serde(default)]
    clusters: HashMap<String, ClusterRule>,
}

/// The versioned wfc content catalogue: what may grow, and how often nothing does.
#[derive(Clone, Debug, PartialEq)]
pub struct WfcCatalog {
    /// The schema the file declared; always [`WFC_SCHEMA_VERSION`] after validation.
    pub schema_version: u32,
    /// How heavy "nothing grows here" is, relative to the weights of one blueprint.
    pub empty_weight: f64,
    /// The weight of each blueprint keyed by blueprint id.
    pub weights: HashMap<String, f64>,
    /// Named groups of blueprints; a cap keyed by a family id caps the whole group.
    pub families: HashMap<String, Vec<String>>,
    /// The most entities one chunk may grow of each key, keyed by family id or blueprint id.
    pub max_per_chunk: HashMap<String, f64>,
    /// The clump rules by name; the members of one rule share a noise field, so they clump together.
    pub clusters: HashMap<String, ClusterRule>,
}

impl WfcCatalog {
    /// The weight of `blueprint`, or `0.0` when the content does not list it (it never grows).
    pub fn weight_of(&self, blueprint: &str) -> f64 {
        self.weights.get(blueprint).copied().unwrap_or(0.0)
    }
}

/// Parses and validates the wfc content against the entity catalogue it references, and against the
/// biomes (when given) to demand a weight for every blueprint no biome claims.
pub fn parse_wfc(
    json: &str,
    entities: &EntityCatalog,
    biomes: Option<&crate::biomes::catalog::BiomeCatalog>,
) -> Result<WfcCatalog, WfcError> {
    let raw: RawWfcCatalog =
        serde_json::from_str(json).map_err(|err| WfcError::Json(err.to_string()))?;
    if raw.schema_version != WFC_SCHEMA_VERSION {
        return Err(WfcError::UnsupportedSchema {
            found: raw.schema_version,
            expected: WFC_SCHEMA_VERSION,
        });
    }
    if !raw.empty_weight.is_finite() || raw.empty_weight <= 0.0 {
        return Err(WfcError::InvalidEmptyWeight {
            found: raw.empty_weight,
        });
    }
    let blueprint_ids: HashSet<&str> = entities
        .entities
        .iter()
        .map(|blueprint| blueprint.id.as_str())
        .collect();
    for (blueprint, weight) in &raw.weights {
        if !weight.is_finite() || *weight < 0.0 {
            return Err(WfcError::InvalidWeight {
                blueprint: blueprint.clone(),
            });
        }
        if !blueprint_ids.contains(blueprint.as_str()) {
            return Err(WfcError::UnknownBlueprint {
                blueprint: blueprint.clone(),
            });
        }
    }
    if let Some(biomes) = biomes {
        let claimed: HashSet<&str> = biomes
            .biomes
            .iter()
            .flat_map(|biome| biome.trees.iter().map(|tree| tree.blueprint.as_str()))
            .collect();
        for blueprint in &entities.entities {
            if blueprint.npc.is_some() || claimed.contains(blueprint.id.as_str()) {
                continue;
            }
            if !raw.weights.contains_key(&blueprint.id) {
                return Err(WfcError::MissingBlueprint {
                    blueprint: blueprint.id.clone(),
                });
            }
        }
    }
    let mut family_of: HashMap<&str, &str> = HashMap::new();
    let mut families: Vec<_> = raw.families.iter().collect();
    families.sort_by_key(|(family, _)| *family);
    for (family, members) in families {
        if family.is_empty() {
            return Err(WfcError::EmptyFamily {
                family: family.clone(),
            });
        }
        if blueprint_ids.contains(family.as_str()) {
            return Err(WfcError::FamilyCollidesWithBlueprint {
                family: family.clone(),
            });
        }
        if members.is_empty() {
            return Err(WfcError::EmptyFamily {
                family: family.clone(),
            });
        }
        for member in members {
            if !blueprint_ids.contains(member.as_str()) {
                return Err(WfcError::UnknownBlueprint {
                    blueprint: member.clone(),
                });
            }
            if let Some(first) = family_of.insert(member.as_str(), family.as_str()) {
                return Err(WfcError::BlueprintInTwoFamilies {
                    blueprint: member.clone(),
                    first: first.to_owned(),
                    second: family.clone(),
                });
            }
        }
    }
    for (key, cap) in &raw.max_per_chunk {
        if !blueprint_ids.contains(key.as_str()) && !raw.families.contains_key(key) {
            return Err(WfcError::UnknownCapKey { key: key.clone() });
        }
        if !cap.is_finite() || *cap < 1.0 {
            return Err(WfcError::InvalidCap {
                key: key.clone(),
                found: *cap,
            });
        }
    }
    for (key, rule) in &raw.clusters {
        if let Some(member) = rule
            .members
            .iter()
            .find(|member| !blueprint_ids.contains(member.as_str()))
        {
            return Err(WfcError::UnknownClusterMember {
                key: key.clone(),
                blueprint: member.clone(),
            });
        }
        let positive = |value: f64| value.is_finite() && value > 0.0;
        if rule.members.is_empty()
            || !positive(rule.scale)
            || !positive(rule.inside)
            || !positive(rule.outside)
            || !(0.0..=1.0).contains(&rule.threshold)
        {
            return Err(WfcError::InvalidCluster { key: key.clone() });
        }
    }
    Ok(WfcCatalog {
        schema_version: raw.schema_version,
        empty_weight: raw.empty_weight,
        weights: raw.weights,
        families: raw.families,
        max_per_chunk: raw.max_per_chunk,
        clusters: raw.clusters,
    })
}

/// A direct index into a chunk's columns: a bounds-checked grid of slots, no hashing.
struct Columns<'a> {
    columns: &'a [TerrainColumn],
    min_x: i32,
    min_y: i32,
    stride_x: usize,
    stride_y: usize,
    grid: Vec<Option<usize>>,
}

impl<'a> Columns<'a> {
    fn of(columns: &'a [TerrainColumn]) -> Self {
        let mut min_x = i32::MAX;
        let mut min_y = i32::MAX;
        let mut max_x = i32::MIN;
        let mut max_y = i32::MIN;
        for column in columns {
            min_x = min_x.min(column.coord.x);
            min_y = min_y.min(column.coord.y);
            max_x = max_x.max(column.coord.x);
            max_y = max_y.max(column.coord.y);
        }
        let stride_x = (max_x - min_x + 1).max(1) as usize;
        let stride_y = (max_y - min_y + 1).max(1) as usize;
        let mut grid = vec![None; stride_x * stride_y];
        for (index, column) in columns.iter().enumerate() {
            let dx = (column.coord.x - min_x) as usize;
            let dy = (column.coord.y - min_y) as usize;
            grid[dx * stride_y + dy] = Some(index);
        }
        Self {
            columns,
            min_x,
            min_y,
            stride_x,
            stride_y,
            grid,
        }
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let dx = x - self.min_x;
        let dy = y - self.min_y;
        if dx < 0 || dy < 0 || dx as usize >= self.stride_x || dy as usize >= self.stride_y {
            return None;
        }
        self.grid[dx as usize * self.stride_y + dy as usize]
    }

    fn column(&self, x: i32, y: i32) -> Option<&'a TerrainColumn> {
        self.index(x, y).map(|index| &self.columns[index])
    }
}

/// Which blueprints the biomes already claim, in catalog order.
pub fn claimed_by_biomes(
    entities: &EntityCatalog,
    biomes: Option<&crate::biomes::field::WorldBiomes>,
) -> Vec<bool> {
    entities
        .entities
        .iter()
        .map(|blueprint| {
            biomes
                .map(|world| !world.species_of(&blueprint.id).is_empty())
                .unwrap_or(false)
        })
        .collect()
}

/// Every column of the blueprint's footprint anchored on `at`, or `None` when it runs off the
/// chunk's columns or hits a surface it does not admit.
fn footprint_cells_into(
    columns: &Columns<'_>,
    at: WorldCoord,
    blueprint: &EntityBlueprint,
    out: &mut Vec<WorldCoord>,
) -> bool {
    out.clear();
    let shape = &blueprint.shape;
    let surfaces = &blueprint.placement.surfaces;
    for (across, along) in
        (0..shape.width.max(1)).flat_map(|r| (0..shape.length.max(1)).map(move |c| (r, c)))
    {
        let (dx, dy) = shape.offset_of(along, across);
        let (x, y) = (at.x + dx, at.y + dy);
        let Some(column) = columns.column(x, y) else {
            return false;
        };
        if !blueprint.placement.allows_on(column.surface) {
            return false;
        }
        let required = surfaces
            .get(shape.slot_of(surfaces.len(), along, across))
            .copied()
            .unwrap_or(surfaces[0]);
        let stands_on_anchor = (along, across) == (0, 0)
            && blueprint
                .placement
                .additional_surfaces
                .contains(&column.surface);
        if column.surface != required && !stands_on_anchor {
            return false;
        }
        out.push(WorldCoord { x, y });
    }
    true
}

/// Every column of the blueprint's footprint anchored on `at`, or `None` when it runs off the
/// chunk's columns or hits a surface it does not admit.
fn footprint_cells(
    columns: &Columns<'_>,
    at: WorldCoord,
    blueprint: &EntityBlueprint,
) -> Option<Vec<WorldCoord>> {
    let mut cells = Vec::with_capacity(blueprint.shape.cell_count());
    footprint_cells_into(columns, at, blueprint, &mut cells).then_some(cells)
}

/// The elevation of a footprint: uniform across its dry cells, `0` when it only spans water.
fn footprint_elevation(columns: &Columns<'_>, cells: &[WorldCoord]) -> Option<i32> {
    let mut elevation: Option<i32> = None;
    for cell in cells {
        let column = columns.column(cell.x, cell.y)?;
        if column.surface == TerrainMaterial::Water {
            continue;
        }
        elevation = Some(match elevation {
            None => column.elevation,
            Some(prev) if prev == column.elevation => prev,
            _ => return None,
        });
    }
    Some(elevation.unwrap_or(0))
}

struct Caps {
    limits: Vec<f64>,
    members: Vec<Vec<usize>>,
    of_bp: Vec<Vec<usize>>,
}

/// Builds the cap table for `wfc` against `catalog`, in sorted key order for determinism.
fn build_caps(catalog: &EntityCatalog, wfc: &WfcCatalog) -> Caps {
    let mut entries: Vec<(&String, &f64)> = wfc.max_per_chunk.iter().collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));
    let mut limits = Vec::with_capacity(entries.len());
    let mut members: Vec<Vec<usize>> = Vec::with_capacity(entries.len());
    let mut of_bp = vec![Vec::new(); catalog.entities.len()];
    for (key, cap) in entries {
        let resolved: Vec<usize> = match wfc.families.get(key) {
            Some(names) => names
                .iter()
                .map(|name| {
                    catalog
                        .entities
                        .iter()
                        .position(|blueprint| &blueprint.id == name)
                        .expect("family members are validated blueprints")
                })
                .collect(),
            None => vec![
                catalog
                    .entities
                    .iter()
                    .position(|blueprint| &blueprint.id == key)
                    .expect("cap keys are validated blueprints or families"),
            ],
        };
        let index = limits.len();
        limits.push(*cap);
        members.push(resolved);
        for &bp in &members[index] {
            of_bp[bp].push(index);
        }
    }
    Caps {
        limits,
        members,
        of_bp,
    }
}

/// Removes `members` from every undecided cell once a cap is exhausted.
fn enforce_cap(remaining: &mut [Vec<usize>], absorbed: &[bool], members: &[usize]) {
    for (cell, possibilities) in remaining.iter_mut().enumerate() {
        if absorbed[cell] || possibilities.is_empty() {
            continue;
        }
        possibilities.retain(|blueprint| !members.contains(blueprint));
    }
}

fn near(point: WorldCoord, cells: &HashSet<WorldCoord>, gap: i32) -> bool {
    for dx in -gap..=gap {
        for dy in -gap..=gap {
            if cells.contains(&WorldCoord {
                x: point.x + dx,
                y: point.y + dy,
            }) {
                return true;
            }
        }
    }
    false
}

/// Whether placing `blueprint` anchored on `anchor` overlaps one of the `claimed` cells, or — when
/// `candidate` is the blueprint that was placed — lands within the same-type gap of one.
fn footprint_hits(
    anchor: WorldCoord,
    blueprint: &EntityBlueprint,
    claimed: &HashSet<WorldCoord>,
    candidate: usize,
    placed: usize,
) -> bool {
    for cell in get_shape_footprint(anchor, &blueprint.shape) {
        if claimed.contains(&cell) {
            return true;
        }
        if candidate == placed && near(cell, claimed, 1) {
            return true;
        }
    }
    false
}

/// Removes from every undecided cell the possibilities whose footprint touches `claimed`, or that
/// sit within the same-type gap of a claimed blueprint.
fn eliminate(
    columns: &[TerrainColumn],
    catalog: &EntityCatalog,
    remaining: &mut [Vec<usize>],
    absorbed: &[bool],
    claimed: &HashSet<WorldCoord>,
    blueprint: usize,
) {
    let reach = catalog
        .entities
        .iter()
        .map(|blueprint| blueprint.shape.length.max(blueprint.shape.width))
        .max()
        .unwrap_or(1)
        .max(1);
    let (min_x, min_y, max_x, max_y) = claimed.iter().fold(
        (i32::MAX, i32::MAX, i32::MIN, i32::MIN),
        |(min_x, min_y, max_x, max_y), &cell| {
            (
                min_x.min(cell.x),
                min_y.min(cell.y),
                max_x.max(cell.x),
                max_y.max(cell.y),
            )
        },
    );
    for (cell, possibilities) in remaining.iter_mut().enumerate() {
        if absorbed[cell] || possibilities.is_empty() {
            continue;
        }
        let anchor = columns[cell].coord;
        if anchor.x < min_x - reach
            || anchor.x > max_x + reach
            || anchor.y < min_y - reach
            || anchor.y > max_y + reach
        {
            continue;
        }
        let mut kept = Vec::with_capacity(possibilities.len());
        for &bp in possibilities.iter() {
            let blueprint_ref = &catalog.entities[bp];
            if !footprint_hits(anchor, blueprint_ref, claimed, bp, blueprint) {
                kept.push(bp);
            }
        }
        possibilities.clear();
        possibilities.extend(kept);
    }
}

/// The undecided cell with the fewest possibilities left, or `None` when everything is decided.
fn select_cell(remaining: &[Vec<usize>], absorbed: &[bool], decided: &[bool]) -> Option<usize> {
    let mut best: Option<usize> = None;
    for (cell, possibilities) in remaining.iter().enumerate() {
        if absorbed[cell] || decided[cell] || possibilities.is_empty() {
            continue;
        }
        match best {
            None => best = Some(cell),
            Some(current) if possibilities.len() < remaining[current].len() => best = Some(cell),
            _ => {}
        }
    }
    best
}

/// Deterministically rolls one value for column `(x, y)` of the world of `seed`.
fn roll(seed: u64, x: i32, y: i32) -> f64 {
    crate::terrain::noise::lattice_at(
        crate::terrain::derive_seed(seed, ROLL_LABEL),
        i64::from(x),
        i64::from(y),
    )
}

/// What the solver reads besides the terrain: the weights, the settlement zones that reshape them
/// per column, and the seed its rolls come from.
#[derive(Clone, Copy)]
pub struct WfcContent<'a> {
    /// The weight of every blueprint and of nothing growing.
    pub wfc: &'a WfcCatalog,
    /// The settlements whose zones multiply those weights; `None` grows a zoneless world.
    pub settlements: Option<&'a WorldSettlements>,
    /// The seed the solver's rolls draw from.
    pub seed: u64,
}

impl<'a> WfcContent<'a> {
    /// The content of a world without settlements: the catalogue's weights, as written.
    pub fn new(wfc: &'a WfcCatalog, seed: u64) -> Self {
        Self {
            wfc,
            settlements: None,
            seed,
        }
    }

    /// The same content, with the settlement field whose zones reshape the weights.
    pub fn in_settlements(mut self, settlements: Option<&'a WorldSettlements>) -> Self {
        self.settlements = settlements;
        self
    }
}

/// The weight of each blueprint on each column: the catalogue's weight times the multiplier of the
/// zone covering the column and the clump field of its key.
struct ZoneWeights {
    base: Vec<f64>,
    per_cell: Option<Vec<Vec<f64>>>,
    clumps: Vec<Vec<f64>>,
    clump_of: Vec<Option<usize>>,
}

impl ZoneWeights {
    fn of(columns: &[TerrainColumn], catalog: &EntityCatalog, content: WfcContent<'_>) -> Self {
        let base: Vec<f64> = catalog
            .entities
            .iter()
            .map(|blueprint| content.wfc.weight_of(&blueprint.id))
            .collect();
        let per_cell = content.settlements.map(|settlements| {
            let coords: Vec<WorldCoord> = columns.iter().map(|column| column.coord).collect();
            settlements
                .zones_over(&coords)
                .into_iter()
                .map(|zone| {
                    let profile = settlements.profile_of(zone);
                    base.iter()
                        .enumerate()
                        .map(|(bp, weight)| weight * profile.multiplier(bp))
                        .collect()
                })
                .collect()
        });
        let (clumps, clump_of) = clump_fields(columns, catalog, content);
        Self {
            base,
            per_cell,
            clumps,
            clump_of,
        }
    }

    fn at(&self, cell: usize, blueprint: usize) -> f64 {
        let weight = match &self.per_cell {
            Some(weights) => weights[cell][blueprint],
            None => self.base[blueprint],
        };
        match self.clump_of[blueprint] {
            Some(rule) => weight * self.clumps[rule][cell],
            None => weight,
        }
    }
}

/// The multiplier of every clump rule on every column, and which rule each blueprint follows.
fn clump_fields(
    columns: &[TerrainColumn],
    catalog: &EntityCatalog,
    content: WfcContent<'_>,
) -> (Vec<Vec<f64>>, Vec<Option<usize>>) {
    let wfc = content.wfc;
    let mut keys: Vec<&String> = wfc.clusters.keys().collect();
    keys.sort();
    let mut clump_of = vec![None; catalog.entities.len()];
    let mut fields = Vec::with_capacity(keys.len());
    for (index, key) in keys.into_iter().enumerate() {
        let rule = &wfc.clusters[key];
        for (bp, blueprint) in catalog.entities.iter().enumerate() {
            if rule.members.contains(&blueprint.id) {
                clump_of[bp] = Some(index);
            }
        }
        let stream = crate::terrain::derive_seed(content.seed, &format!("{CLUSTER_LABEL}:{key}"));
        fields.push(
            columns
                .iter()
                .map(|column| {
                    let noise = crate::terrain::noise::value_noise(
                        stream,
                        f64::from(column.coord.x),
                        f64::from(column.coord.y),
                        rule.scale,
                    );
                    rule.factor(noise)
                })
                .collect(),
        );
    }
    (fields, clump_of)
}

/// Collapsed cells per [`WfcSolve::advance`] step.
const CELLS_PER_STEP: usize = 16;

/// Where a [`WfcSolve`] is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SolveStage {
    /// Listing the blueprints each cell could hold, one blueprint per step.
    Candidates(usize),
    /// Collapsing cells, a few per step.
    Collapse,
    Done,
}

/// The solve of one chunk as steps, so it can be spread over frames. It holds no borrow of its
/// inputs: the caller hands the same ones to every step.
pub struct WfcSolve {
    weights: ZoneWeights,
    caps: Caps,
    counts: Vec<f64>,
    occupied: Vec<bool>,
    remaining: Vec<Vec<usize>>,
    absorbed: Vec<bool>,
    decided: Vec<bool>,
    grown: Vec<Option<usize>>,
    stage: SolveStage,
}

impl WfcSolve {
    #[must_use]
    pub fn new(
        columns: &[TerrainColumn],
        catalog: &EntityCatalog,
        content: WfcContent<'_>,
        placed: &SpatialIndex<Entity>,
    ) -> Self {
        let n = columns.len();
        let caps = build_caps(catalog, content.wfc);
        let counts = vec![0.0; caps.limits.len()];
        let occupied = columns
            .iter()
            .map(|column| placed.at(column.coord).next().is_some())
            .collect();
        Self {
            weights: ZoneWeights::of(columns, catalog, content),
            caps,
            counts,
            occupied,
            remaining: vec![Vec::new(); n],
            absorbed: vec![false; n],
            decided: vec![false; n],
            grown: vec![None; n],
            stage: SolveStage::Candidates(0),
        }
    }

    #[must_use]
    pub fn is_done(&self) -> bool {
        self.stage == SolveStage::Done
    }

    /// Does the next unit of work with the inputs `new` was given; returns whether the solve is
    /// done and its entities can be taken with [`finish`](Self::finish).
    pub fn advance(
        &mut self,
        columns: &[TerrainColumn],
        catalog: &EntityCatalog,
        content: WfcContent<'_>,
        claimed: &[bool],
    ) -> bool {
        match self.stage {
            SolveStage::Candidates(bp) => {
                self.list_candidates(columns, catalog, content.wfc, claimed, bp);
                self.stage = if bp + 1 < catalog.entities.len() {
                    SolveStage::Candidates(bp + 1)
                } else {
                    SolveStage::Collapse
                };
            }
            SolveStage::Collapse => {
                if !self.collapse(columns, catalog, content) {
                    self.stage = SolveStage::Done;
                }
            }
            SolveStage::Done => {}
        }
        self.is_done()
    }

    fn list_candidates(
        &mut self,
        columns: &[TerrainColumn],
        catalog: &EntityCatalog,
        wfc: &WfcCatalog,
        claimed: &[bool],
        bp: usize,
    ) {
        let blueprint = &catalog.entities[bp];
        if blueprint.npc.is_some() || claimed.get(bp).copied().unwrap_or(false) {
            return;
        }
        if wfc.weight_of(&blueprint.id) <= 0.0 {
            return;
        }
        let columns_view = Columns::of(columns);
        let mut scratch = Vec::with_capacity(blueprint.shape.cell_count());
        for (cell, column) in columns.iter().enumerate() {
            if self.weights.at(cell, bp) <= 0.0 {
                continue;
            }
            let anchor = column.coord;
            if !footprint_cells_into(&columns_view, anchor, blueprint, &mut scratch) {
                continue;
            }
            if scratch
                .iter()
                .any(|&coord| match columns_view.index(coord.x, coord.y) {
                    Some(index) => self.occupied[index],
                    None => true,
                })
            {
                continue;
            }
            if footprint_elevation(&columns_view, &scratch).is_none() {
                continue;
            }
            self.remaining[cell].push(bp);
        }
    }

    /// Collapses up to [`CELLS_PER_STEP`] cells; returns whether any cell is left to collapse.
    fn collapse(
        &mut self,
        columns: &[TerrainColumn],
        catalog: &EntityCatalog,
        content: WfcContent<'_>,
    ) -> bool {
        let wfc = content.wfc;
        let blueprints = &catalog.entities;
        let columns_view = Columns::of(columns);
        for _ in 0..CELLS_PER_STEP {
            let Some(cell) = select_cell(&self.remaining, &self.absorbed, &self.decided) else {
                return false;
            };
            let column = columns[cell].coord;
            let total: f64 = self.remaining[cell]
                .iter()
                .map(|&bp| self.weights.at(cell, bp))
                .sum::<f64>()
                + wfc.empty_weight;
            let mut roll_value = roll(content.seed, column.x, column.y) * total;
            let mut pick: Option<usize> = None;
            for &bp in &self.remaining[cell] {
                let weight = self.weights.at(cell, bp);
                if roll_value < weight {
                    pick = Some(bp);
                    break;
                }
                roll_value -= weight;
            }
            self.decided[cell] = true;
            let Some(bp) = pick else { continue };
            self.grown[cell] = Some(bp);
            for &cap in &self.caps.of_bp[bp] {
                self.counts[cap] += 1.0;
                if self.counts[cap] >= self.caps.limits[cap] {
                    enforce_cap(&mut self.remaining, &self.absorbed, &self.caps.members[cap]);
                }
            }
            let cells = footprint_cells(&columns_view, column, &blueprints[bp])
                .unwrap_or_else(|| vec![column]);
            let mut claimed_coords: HashSet<WorldCoord> = HashSet::with_capacity(cells.len());
            for &coord in &cells {
                claimed_coords.insert(coord);
                if let Some(index) = columns_view.index(coord.x, coord.y) {
                    self.absorbed[index] = true;
                }
            }
            eliminate(
                columns,
                catalog,
                &mut self.remaining,
                &self.absorbed,
                &claimed_coords,
                bp,
            );
        }
        true
    }

    /// The entities the solve grew, in column order, standing in `placed`.
    pub fn finish(
        self,
        columns: &[TerrainColumn],
        catalog: &EntityCatalog,
        placed: &mut SpatialIndex<Entity>,
    ) -> Vec<Entity> {
        let columns_view = Columns::of(columns);
        let mut entities = Vec::new();
        for (cell, blueprint) in self.grown.iter().enumerate() {
            let Some(bp) = blueprint else { continue };
            let blueprint = &catalog.entities[*bp];
            let anchor = columns[cell].coord;
            let Some(cells) = footprint_cells(&columns_view, anchor, blueprint) else {
                continue;
            };
            let Some(level) = footprint_elevation(&columns_view, &cells) else {
                continue;
            };
            let entity = Entity::new(anchor.x, anchor.y, blueprint, level);
            let footprint = get_shape_footprint(anchor, &blueprint.shape);
            let _ = placed.insert(entity.clone(), &footprint);
            entities.push(entity);
        }
        entities
    }
}

/// Solves one chunk and returns the entities it grows, in column order.
pub fn solve_chunk(
    columns: &[TerrainColumn],
    catalog: &EntityCatalog,
    content: WfcContent<'_>,
    claimed: &[bool],
    placed: &mut SpatialIndex<Entity>,
) -> Vec<Entity> {
    let mut solve = WfcSolve::new(columns, catalog, content, placed);
    while !solve.advance(columns, catalog, content, claimed) {}
    solve.finish(columns, catalog, placed)
}

#[cfg(test)]
#[path = "wfc.test.rs"]
mod tests;
