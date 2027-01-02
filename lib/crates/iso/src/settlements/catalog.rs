use std::collections::HashMap;

use iso_engine_core::settlements::{
    self as engine, SettlementConfig, SettlementLayout, ShapeShares, Zone, ZoneRole,
};

use crate::entities::EntityCatalog;
use crate::entities::wfc::WfcCatalog;

/// The schema version of the settlement content this validator accepts.
pub const SETTLEMENTS_SCHEMA_VERSION: u32 = 2;

/// What one zone grows: a multiplier per blueprint over its wfc weight, the weight.
#[derive(Clone, Debug, PartialEq)]
pub struct ZoneProfile {
    /// Density of village greenery here: `0` plants none, `1` keeps the catalogue's spacing.
    pub greens: f64,
    multipliers: Vec<f64>,
    lots: Vec<f64>,
}

impl ZoneProfile {
    /// The multiplier for the blueprint at `index` in the entity catalogue this was parsed with.
    pub fn multiplier(&self, index: usize) -> f64 {
        self.multipliers.get(index).copied().unwrap_or(0.0)
    }

    /// The weight the lots of this zone give the blueprint at `index`; `0` never raises it.
    pub fn lot(&self, index: usize) -> f64 {
        self.lots.get(index).copied().unwrap_or(0.0)
    }
}

/// A kind of place in a settlement and what it grows. Its role is in [`SettlementConfig::zones`], at the same place.
#[derive(Clone, Debug, PartialEq)]
pub struct SettlementZone {
    /// Stable identifier used by the content (`center`, `residential`…).
    pub id: String,
    /// What this zone grows.
    pub profile: ZoneProfile,
}

/// How the greenery of a settlement clusters around what is already standing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GreensRules {
    /// Columns between two trees far from every building.
    pub spacing: f64,
    /// Columns between two trees right beside a building, where they clump.
    pub tight: f64,
    /// Up to this distance from a building, the tight spacing rules.
    pub near: f64,
    /// From this distance on, the open spacing rules.
    pub far: f64,
    /// Columns of clearance kept in front of a façade, where nothing is planted.
    pub front: i32,
    /// The patio each building grows behind it.
    pub patio: PatioRules,
}

/// The cluster of greenery a building grows on its own back side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PatioRules {
    /// Share of buildings that grow one, in `[0, 1]`.
    pub chance: f64,
    /// Fewest plants a patio puts down.
    pub min: u32,
    /// Most plants a patio puts down.
    pub max: u32,
    /// How far behind the building the patio reaches, in columns.
    pub reach: i32,
    /// Share of patio plants that are a grove instead of a single tree, in `[0, 1]`.
    pub grove_chance: f64,
}

/// The validated settlement content: the field that lays settlements down.
#[derive(Clone, Debug, PartialEq)]
pub struct SettlementCatalog {
    /// The schema the file declared; always [`SETTLEMENTS_SCHEMA_VERSION`] after validation.
    pub schema_version: u32,
    /// Where the settlements are, how they are laid and what every one of them has to raise.
    pub config: SettlementConfig,
    /// What grows outside every settlement.
    pub wilderness: ZoneProfile,
    /// How the greenery of a settlement clusters around what is already standing.
    pub greens: GreensRules,
    /// The zones in file order, the same as in `config`.
    pub zones: Vec<SettlementZone>,
    plot: Vec<f64>,
}

impl SettlementCatalog {
    /// The weight with which the free columns of a 2×2 plot dress themselves with the blueprint at `index`.
    pub fn plot(&self, index: usize) -> f64 {
        self.plot.get(index).copied().unwrap_or(0.0)
    }
}

/// Everything the settlement content can declare wrong.
#[derive(Clone, Debug, PartialEq)]
pub enum SettlementError {
    /// The JSON itself could not be read.
    Json(String),
    /// The declared schema is not the one this engine understands.
    UnsupportedSchema {
        /// What the file declared.
        found: u32,
        /// What this engine accepts.
        expected: u32,
    },
    /// A zone id was empty.
    EmptyZoneId,
    /// Two zones share an id.
    DuplicateZone {
        /// The duplicated id.
        id: String,
    },
    /// The engine cannot lay settlements out like this.
    Unlayable(engine::SettlementError),
    /// A greenery density was not finite and non-negative.
    InvalidGreens {
        /// The offending zone.
        zone: String,
    },
    /// A greenery rule was not a finite, positive, ascending set of distances.
    InvalidGreensRules,
    /// What every settlement has to raise names no entity.
    UnknownMust {
        /// The unknown id.
        id: String,
    },
    /// A patio rule was out of range: shares outside `[0, 1]`, a descending count or a reach of no columns at all.
    InvalidPatio,
    /// A default multiplier was not finite and non-negative.
    InvalidDefault {
        /// The offending zone.
        zone: String,
    },
    /// A weight multiplier was not finite and non-negative.
    InvalidMultiplier {
        /// The zone the multiplier was declared in.
        zone: String,
        /// The key it was declared under.
        key: String,
    },
    /// A weight key names neither a blueprint nor a wfc family.
    UnknownKey {
        /// The zone the key was declared in.
        zone: String,
        /// The key as written.
        key: String,
    },
}

impl std::fmt::Display for SettlementError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SettlementError::Json(reason) => {
                write!(f, "settlements JSON could not be parsed: {reason}")
            }
            SettlementError::UnsupportedSchema { found, expected } => write!(
                f,
                "unsupported settlements schema version {found}, expected {expected}"
            ),
            SettlementError::EmptyZoneId => write!(f, "a settlement zone has an empty id"),
            SettlementError::DuplicateZone { id } => {
                write!(f, "two settlement zones share the id {id}")
            }
            SettlementError::Unlayable(reason) => write!(f, "{reason}"),
            SettlementError::InvalidGreens { zone } => write!(
                f,
                "zone {zone} has a greens density that is not finite and non-negative"
            ),
            SettlementError::UnknownMust { id } => {
                write!(f, "every settlement must raise the unknown entity {id}")
            }
            SettlementError::InvalidGreensRules => write!(
                f,
                "greens needs finite, positive spacings with tight no wider than spacing, near no farther than far, and a front clearance of no fewer than zero columns"
            ),
            SettlementError::InvalidPatio => write!(
                f,
                "patio needs shares in [0, 1], min no greater than max and a reach of at least one column"
            ),
            SettlementError::InvalidDefault { zone } => write!(
                f,
                "zone {zone} has a default that is not finite and non-negative"
            ),
            SettlementError::InvalidMultiplier { zone, key } => write!(
                f,
                "zone {zone} gives {key} a multiplier that is not finite and non-negative"
            ),
            SettlementError::UnknownKey { zone, key } => write!(
                f,
                "zone {zone} references {key}, which is neither a blueprint nor a wfc family"
            ),
        }
    }
}

impl std::error::Error for SettlementError {}

#[derive(serde::Deserialize)]
struct RawCount<T> {
    min: T,
    max: T,
}

#[derive(Default, serde::Deserialize)]
struct RawShapes {
    #[serde(default)]
    notch: f64,
    #[serde(default)]
    shrink: f64,
    #[serde(default)]
    merge: f64,
    #[serde(default)]
    split: f64,
}

#[derive(serde::Deserialize)]
struct RawLayout {
    blocks: RawCount<i32>,
    block: i32,
    street: i32,
    edge: i32,
    exit: i32,
    trim: f64,
    #[serde(rename = "frontPark")]
    front_park: f64,
    lots: RawCount<u32>,
    #[serde(default, rename = "innerLots")]
    inner_lots: bool,
    #[serde(default)]
    shapes: RawShapes,
}

#[derive(serde::Deserialize)]
struct RawProfile {
    #[serde(default)]
    default: f64,
    #[serde(default)]
    greens: f64,
    #[serde(default)]
    weights: HashMap<String, f64>,
    #[serde(default)]
    lots: HashMap<String, f64>,
}

#[derive(serde::Deserialize)]
struct RawZone {
    id: String,
    role: ZoneRole,
    #[serde(default)]
    share: f64,
    #[serde(default)]
    uniform: bool,
    #[serde(flatten)]
    profile: RawProfile,
}

impl RawZone {
    /// The part it plays in a settlement, as the engine takes it.
    fn part(&self) -> Zone {
        Zone {
            role: self.role,
            share: self.share,
            uniform: self.uniform,
        }
    }
}

#[derive(serde::Deserialize)]
struct RawPatio {
    chance: f64,
    min: u32,
    max: u32,
    reach: i32,
    #[serde(rename = "groveChance")]
    grove_chance: f64,
}

#[derive(serde::Deserialize)]
struct RawGreens {
    spacing: f64,
    tight: f64,
    near: f64,
    far: f64,
    front: i32,
    patio: RawPatio,
}

#[derive(serde::Deserialize)]
struct RawSettlements {
    #[serde(rename = "schemaVersion")]
    schema_version: u32,
    spacing: i32,
    chance: f64,
    layout: RawLayout,
    wilderness: RawProfile,
    greens: RawGreens,
    zones: Vec<RawZone>,
    #[serde(default)]
    plot: HashMap<String, f64>,
    #[serde(default)]
    musts: Vec<String>,
}

/// Columns to a side of the lots the buildings of this game are made for.
const LOT: i32 = 2;

/// The block layout as the engine takes it.
fn layout_of(raw: &RawLayout) -> SettlementLayout {
    SettlementLayout {
        blocks: (raw.blocks.min, raw.blocks.max),
        block: raw.block,
        street: raw.street,
        edge: raw.edge,
        exit: raw.exit,
        trim: raw.trim,
        front_park: raw.front_park,
        lot: LOT,
        lots: (raw.lots.min, raw.lots.max),
        inner_lots: raw.inner_lots,
        shapes: ShapeShares {
            notch: raw.shapes.notch,
            shrink: raw.shapes.shrink,
            merge: raw.shapes.merge,
            split: raw.shapes.split,
        },
    }
}

/// Validates the greenery rules: finite, ordered distances and shares that read as shares.
fn greens_of(raw: &RawGreens) -> Result<GreensRules, SettlementError> {
    let distances = [raw.spacing, raw.tight, raw.near, raw.far];
    if distances
        .iter()
        .any(|value| !value.is_finite() || *value <= 0.0)
        || raw.tight > raw.spacing
        || raw.near > raw.far
        || raw.front < 0
    {
        return Err(SettlementError::InvalidGreensRules);
    }
    let shares = [raw.patio.chance, raw.patio.grove_chance];
    if shares
        .iter()
        .any(|value| !value.is_finite() || *value < 0.0 || *value > 1.0)
        || raw.patio.min > raw.patio.max
        || raw.patio.reach < 1
    {
        return Err(SettlementError::InvalidPatio);
    }
    Ok(GreensRules {
        spacing: raw.spacing,
        tight: raw.tight,
        near: raw.near,
        far: raw.far,
        front: raw.front,
        patio: PatioRules {
            chance: raw.patio.chance,
            min: raw.patio.min,
            max: raw.patio.max,
            reach: raw.patio.reach,
            grove_chance: raw.patio.grove_chance,
        },
    })
}

/// Resolves one weight map against the entity catalogue, expanding wfc families onto their members.
fn weights_of(
    raw: &HashMap<String, f64>,
    default: f64,
    zone: &str,
    entities: &EntityCatalog,
    wfc: &WfcCatalog,
) -> Result<Vec<f64>, SettlementError> {
    let index_of = |id: &str| {
        entities
            .entities
            .iter()
            .position(|blueprint| blueprint.id == id)
    };
    let mut multipliers = vec![default; entities.entities.len()];
    let mut keys: Vec<(&String, &f64)> = raw.iter().collect();
    keys.sort_by(|a, b| a.0.cmp(b.0));
    let mut families = Vec::new();
    let mut blueprints = Vec::new();
    for (key, multiplier) in keys {
        if !multiplier.is_finite() || *multiplier < 0.0 {
            return Err(SettlementError::InvalidMultiplier {
                zone: zone.to_owned(),
                key: key.clone(),
            });
        }
        match (index_of(key), wfc.families.get(key)) {
            (Some(index), _) => blueprints.push((index, *multiplier)),
            (None, Some(members)) => families.push((members, *multiplier)),
            (None, None) => {
                return Err(SettlementError::UnknownKey {
                    zone: zone.to_owned(),
                    key: key.clone(),
                });
            }
        }
    }
    for (members, multiplier) in families {
        for member in members {
            if let Some(index) = index_of(member) {
                multipliers[index] = multiplier;
            }
        }
    }
    for (index, multiplier) in blueprints {
        multipliers[index] = multiplier;
    }
    Ok(multipliers)
}

/// Resolves one profile against the entity catalogue: its wfc multipliers and its lot weights.
fn profile_of(
    raw: &RawProfile,
    zone: &str,
    entities: &EntityCatalog,
    wfc: &WfcCatalog,
) -> Result<ZoneProfile, SettlementError> {
    if !raw.default.is_finite() || raw.default < 0.0 {
        return Err(SettlementError::InvalidDefault {
            zone: zone.to_owned(),
        });
    }
    if !raw.greens.is_finite() || raw.greens < 0.0 {
        return Err(SettlementError::InvalidGreens {
            zone: zone.to_owned(),
        });
    }
    Ok(ZoneProfile {
        greens: raw.greens,
        multipliers: weights_of(&raw.weights, raw.default, zone, entities, wfc)?,
        lots: weights_of(&raw.lots, 0.0, zone, entities, wfc)?,
    })
}

/// The places in the catalog of what every settlement raises: known entities that fit a plot.
fn musts_of(raw: &[String], entities: &EntityCatalog) -> Result<Vec<usize>, SettlementError> {
    raw.iter()
        .map(|id| {
            entities
                .entities
                .iter()
                .position(|entity| entity.id == *id)
                .ok_or_else(|| SettlementError::UnknownMust { id: id.clone() })
        })
        .collect()
}

/// Parses and validates the settlement content against the entity catalogue it places.
pub fn parse_settlements(
    json: &str,
    entities: &EntityCatalog,
    wfc: &WfcCatalog,
) -> Result<SettlementCatalog, SettlementError> {
    let raw: RawSettlements =
        serde_json::from_str(json).map_err(|err| SettlementError::Json(err.to_string()))?;
    if raw.schema_version != SETTLEMENTS_SCHEMA_VERSION {
        return Err(SettlementError::UnsupportedSchema {
            found: raw.schema_version,
            expected: SETTLEMENTS_SCHEMA_VERSION,
        });
    }
    let config = SettlementConfig {
        spacing: raw.spacing,
        chance: raw.chance,
        layout: layout_of(&raw.layout),
        zones: raw.zones.iter().map(RawZone::part).collect(),
        musts: musts_of(&raw.musts, entities)?,
        ..SettlementConfig::default()
    };
    config.check().map_err(SettlementError::Unlayable)?;
    let wilderness = profile_of(&raw.wilderness, "wilderness", entities, wfc)?;
    let greens = greens_of(&raw.greens)?;
    let mut zones = Vec::with_capacity(raw.zones.len());
    for zone in &raw.zones {
        if zone.id.is_empty() {
            return Err(SettlementError::EmptyZoneId);
        }
        if zones
            .iter()
            .any(|other: &SettlementZone| other.id == zone.id)
        {
            return Err(SettlementError::DuplicateZone {
                id: zone.id.clone(),
            });
        }
        let profile = profile_of(&zone.profile, &zone.id, entities, wfc)?;
        zones.push(SettlementZone {
            id: zone.id.clone(),
            profile,
        });
    }
    Ok(SettlementCatalog {
        schema_version: raw.schema_version,
        config,
        wilderness,
        greens,
        zones,
        plot: weights_of(&raw.plot, 0.0, "plot", entities, wfc)?,
    })
}

#[cfg(test)]
#[path = "catalog.test.rs"]
mod tests;
