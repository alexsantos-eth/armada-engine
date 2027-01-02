use std::collections::HashSet;

use iso_engine_core::building::{self, BuildCatalog, BuildCatalogError};
use serde::Deserialize;

use crate::combat::{Cost, refund_of};
use crate::entities::EntityCatalog;
use crate::items::ItemCatalog;
use crate::terrain::TerrainMaterial;

/// The version of `data/building.json` this engine reads.
pub const BUILDING_SCHEMA_VERSION: u32 = 1;

/// What one entry of the list puts in the world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Raised {
    /// An entity, in the look the player picks among these blueprints.
    Looks(Vec<String>),
    /// The surface of a column.
    Surface(TerrainMaterial),
    /// A tool of the player's, made on the spot instead of put in the world.
    Tool(String),
}

impl Raised {
    /// The blueprint of its look number `look`, going round; `None` for a surface.
    pub fn look(&self, look: usize) -> Option<&str> {
        match self {
            Self::Looks(looks) => looks.get(look % looks.len().max(1)).map(String::as_str),
            Self::Surface(_) | Self::Tool(_) => None,
        }
    }

    /// How many looks the player has to choose from.
    pub fn looks(&self) -> usize {
        match self {
            Self::Looks(looks) => looks.len(),
            Self::Surface(_) | Self::Tool(_) => 1,
        }
    }
}

/// One thing the player can build; the key of its name is `building.<id>`.
pub type BuildEntry = building::BuildEntry<Raised>;

/// A shelf of the list; the key of its texts is `building.group.<id>`.
pub type BuildGroup = building::BuildGroup<Raised>;

/// The validated content of `data/building.json`.
pub type BuildingCatalog = BuildCatalog<Raised>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEntry {
    id: String,
    #[serde(default)]
    looks: Vec<String>,
    surface: Option<TerrainMaterial>,
    tool: Option<String>,
    cost: Vec<Cost>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawGroup {
    id: String,
    needs: Option<String>,
    entries: Vec<RawEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RawBuilding {
    schema_version: u32,
    groups: Vec<RawGroup>,
}

/// What the content can declare wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuildingError {
    Json(String),
    Schema(u32),
    /// An entry that makes nothing, or more than one of an entity, a surface and a tool.
    Shape(String),
    /// An id or a blueprint listed twice.
    Repeated(String),
    /// An entry without a price, or with an empty one.
    Price(String),
    UnknownItem(String),
    UnknownBlueprint(String),
}

impl std::fmt::Display for BuildingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(reason) => write!(f, "building content is not valid JSON: {reason}"),
            Self::Schema(found) => write!(f, "building content has schema version {found}"),
            Self::Shape(id) => write!(f, "{id} has to be either looks, a surface or a tool"),
            Self::Repeated(id) => write!(f, "{id} is listed twice"),
            Self::Price(id) => write!(f, "{id} has no price"),
            Self::UnknownItem(item) => write!(f, "a price names the unknown item {item}"),
            Self::UnknownBlueprint(id) => write!(f, "the list names the unknown entity {id}"),
        }
    }
}

impl std::error::Error for BuildingError {}

impl From<BuildCatalogError> for BuildingError {
    fn from(error: BuildCatalogError) -> Self {
        match error {
            BuildCatalogError::Repeated(id) => Self::Repeated(id),
            BuildCatalogError::NoPrice(id) => Self::Price(id),
        }
    }
}

/// Checks one entry against the items and the entities; `seen` holds the looks already listed.
fn checked(
    raw: RawEntry,
    seen: &mut HashSet<String>,
    (items, known): (&ItemCatalog, &HashSet<&str>),
) -> Result<BuildEntry, BuildingError> {
    let raised = match (raw.looks.is_empty(), raw.surface, raw.tool) {
        (false, None, None) => Raised::Looks(raw.looks),
        (true, Some(surface), None) => Raised::Surface(surface),
        (true, None, Some(tool)) => Raised::Tool(tool),
        _ => return Err(BuildingError::Shape(raw.id)),
    };
    if let Raised::Tool(tool) = &raised
        && items.tool(tool).is_none()
    {
        return Err(BuildingError::UnknownItem(tool.clone()));
    }
    if let Some(cost) = raw
        .cost
        .iter()
        .find(|cost| items.item(&cost.item).is_none())
    {
        return Err(BuildingError::UnknownItem(cost.item.clone()));
    }
    if let Raised::Looks(looks) = &raised {
        for look in looks {
            if !known.contains(look.as_str()) {
                return Err(BuildingError::UnknownBlueprint(look.clone()));
            }
            if !seen.insert(look.clone()) {
                return Err(BuildingError::Repeated(look.clone()));
            }
        }
    }
    Ok(BuildEntry {
        id: raw.id,
        raises: raised,
        cost: raw.cost,
    })
}

/// Parses `json` and checks it against the items and the entities it names.
pub fn parse_building(
    json: &str,
    items: &ItemCatalog,
    entities: &EntityCatalog,
) -> Result<BuildingCatalog, BuildingError> {
    let raw: RawBuilding =
        serde_json::from_str(json).map_err(|error| BuildingError::Json(error.to_string()))?;
    if raw.schema_version != BUILDING_SCHEMA_VERSION {
        return Err(BuildingError::Schema(raw.schema_version));
    }
    let known: HashSet<&str> = entities
        .entities
        .iter()
        .map(|entity| entity.id.as_str())
        .collect();
    let mut seen = HashSet::new();
    let mut groups = Vec::new();
    for group in raw.groups {
        if let Some(needs) = group.needs.as_ref()
            && !known.contains(needs.as_str())
        {
            return Err(BuildingError::UnknownBlueprint(needs.clone()));
        }
        let entries = group
            .entries
            .into_iter()
            .map(|entry| checked(entry, &mut seen, (items, &known)))
            .collect::<Result<_, _>>()?;
        groups.push(BuildGroup {
            id: group.id,
            needs: group.needs,
            entries,
        });
    }
    Ok(BuildCatalog::new(groups)?)
}

/// Has the items know what taking down each thing of `list` gives back; what already has a harvest keeps it.
pub fn teach_dismantling(list: &BuildingCatalog, items: &mut ItemCatalog) {
    for entry in list.groups().iter().flat_map(|group| &group.entries) {
        let Raised::Looks(looks) = &entry.raises else {
            continue;
        };
        for look in looks {
            if items.harvest_rule(look).is_none() {
                items.dismantles(look, refund_of(&entry.cost));
            }
        }
    }
}

#[cfg(test)]
#[path = "catalog.test.rs"]
pub(crate) mod tests;
