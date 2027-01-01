use iso_engine_core::biomes::{check_biomes, check_species};

use crate::entities::EntityCatalog;

pub use iso_engine_core::biomes::{BiomeError as BiomeRuleError, Species as BiomeTree};

/// The schema version of the biomes content this validator accepts.
pub const BIOMES_SCHEMA_VERSION: u32 = 1;

/// A single biome: its share of the world, its groves and its soil palette.
#[derive(Clone, Debug, PartialEq)]
pub struct Biome {
    /// Stable identifier used by the engine and the content files (`temperate_forest`…).
    pub id: String,
    /// Relative share of the world this biome covers; shares need not add up to anything.
    pub share: f64,
    /// Share of all world columns the biome grows its trees on, groves included.
    pub tree_coverage: f64,
    /// The species eligible here, lightest first; an empty list is a treeless biome.
    pub trees: Vec<BiomeTree>,
    /// Multiplier applied to swaying sprites' amplitude here; `0` is still air, `1` the authored amplitude.
    pub wind_strength: f64,
    /// Grass and path multipliers `0xRRGGBB`, ordered dark to light.
    pub grass_tints: Vec<u32>,
    /// Bare-ground multipliers `0xRRGGBB`, ordered dark to light.
    pub ground_tints: Vec<u32>,
    /// Whether snow lies over this biome: its grass is drawn as snow and its water freezes over.
    pub snowy: bool,
}

/// The versioned biomes catalogue, `schema_version` is [`BIOMES_SCHEMA_VERSION`].
#[derive(Clone, Debug, PartialEq)]
pub struct BiomeCatalog {
    /// The schema the file declared; always [`BIOMES_SCHEMA_VERSION`] after validation.
    pub schema_version: u32,
    /// The biomes in file order; indices into it are stable for one loaded catalogue.
    pub biomes: Vec<Biome>,
}

/// Error parsing or validating the biomes content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BiomeError {
    /// The JSON itself could not be read.
    Json(String),
    /// The declared schema is not the one this engine understands.
    UnsupportedSchema {
        /// What the file declared.
        found: u32,
        /// What this engine accepts.
        expected: u32,
    },
    /// The biomes do not make a world.
    Rules(BiomeRuleError),
    /// A soil tint was not a six-digit hex multiplier.
    InvalidColor {
        /// The biome the value was declared in.
        biome: String,
        /// Which palette carries it (`grassTints` or `groundTints`).
        field: &'static str,
        /// The value as written.
        value: String,
    },
    /// A wind strength was not a finite, non-negative number.
    InvalidWindStrength {
        /// The offending biome.
        id: String,
    },
}

impl std::fmt::Display for BiomeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BiomeError::Json(reason) => write!(f, "biomes JSON could not be parsed: {reason}"),
            BiomeError::UnsupportedSchema { found, expected } => write!(
                f,
                "unsupported biomes schema version {found}, expected {expected}"
            ),
            BiomeError::Rules(error) => write!(f, "{error}"),
            BiomeError::InvalidColor {
                biome,
                field,
                value,
            } => write!(
                f,
                "biome {biome} has an invalid {field} value {value:?}: expected six hex digits"
            ),
            BiomeError::InvalidWindStrength { id } => write!(
                f,
                "biome {id} has an invalid windStrength: expected a finite, non-negative number"
            ),
        }
    }
}

impl std::error::Error for BiomeError {}

impl From<BiomeRuleError> for BiomeError {
    fn from(error: BiomeRuleError) -> Self {
        Self::Rules(error)
    }
}

impl iso_engine_core::biomes::Biome for Biome {
    fn id(&self) -> &str {
        &self.id
    }

    fn share(&self) -> f64 {
        self.share
    }

    fn coverage(&self) -> f64 {
        self.tree_coverage
    }

    fn species(&self) -> &[BiomeTree] {
        &self.trees
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawBiome {
    id: String,
    share: f64,
    tree_coverage: f64,
    #[serde(default)]
    trees: Vec<BiomeTree>,
    #[serde(default = "default_wind_strength")]
    wind_strength: f64,
    grass_tints: Vec<String>,
    ground_tints: Vec<String>,
    #[serde(default)]
    snowy: bool,
}

/// A biome that declares no wind sways at the authored amplitude.
fn default_wind_strength() -> f64 {
    1.0
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawBiomeCatalog {
    schema_version: u32,
    biomes: Vec<RawBiome>,
}

/// Parses and validates the biomes content against the entity catalogue it references.
pub fn parse_biomes(json: &str, entities: &EntityCatalog) -> Result<BiomeCatalog, BiomeError> {
    let raw: RawBiomeCatalog =
        serde_json::from_str(json).map_err(|err| BiomeError::Json(err.to_string()))?;
    if raw.schema_version != BIOMES_SCHEMA_VERSION {
        return Err(BiomeError::UnsupportedSchema {
            found: raw.schema_version,
            expected: BIOMES_SCHEMA_VERSION,
        });
    }
    let mut biomes = Vec::with_capacity(raw.biomes.len());
    for biome in raw.biomes {
        if !biome.wind_strength.is_finite() || biome.wind_strength < 0.0 {
            return Err(BiomeError::InvalidWindStrength { id: biome.id });
        }
        biomes.push(Biome {
            grass_tints: parse_palette(&biome.id, "grassTints", &biome.grass_tints)?,
            ground_tints: parse_palette(&biome.id, "groundTints", &biome.ground_tints)?,
            id: biome.id,
            share: biome.share,
            tree_coverage: biome.tree_coverage,
            trees: biome.trees,
            wind_strength: biome.wind_strength,
            snowy: biome.snowy,
        });
    }
    let known: Vec<&str> = entities
        .entities
        .iter()
        .map(|blueprint| blueprint.id.as_str())
        .collect();
    check_biomes(&biomes)?;
    check_species(&biomes, &known)?;
    Ok(BiomeCatalog {
        schema_version: raw.schema_version,
        biomes,
    })
}

fn parse_palette(
    biome: &str,
    field: &'static str,
    values: &[String],
) -> Result<Vec<u32>, BiomeError> {
    if values.is_empty() {
        return Err(BiomeError::InvalidColor {
            biome: biome.to_owned(),
            field,
            value: String::new(),
        });
    }
    values
        .iter()
        .map(|value| {
            let digits = value.trim_start_matches('#');
            let parsed = u32::from_str_radix(digits, 16)
                .ok()
                .filter(|_| digits.len() == 6);
            parsed.ok_or_else(|| BiomeError::InvalidColor {
                biome: biome.to_owned(),
                field,
                value: value.clone(),
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "catalog.test.rs"]
mod tests;
