use std::collections::{HashMap, HashSet};

use iso_engine_core::inventory::{ItemAmount, StackLimits};

use crate::entities::EntityCatalog;
use crate::terrain::TerrainMaterial;

/// The item content schema this parser accepts.
pub const ITEMS_SCHEMA_VERSION: u32 = 1;

/// Highest tool tier, the last level of the tool progression.
pub const MAX_TOOL_TIER: u8 = 10;

/// Gathering speed of each tool tier, in tenths of the bare-hand speed (tier 1 is index 0).
pub const TOOL_SPEED_TENTHS: [u32; MAX_TOOL_TIER as usize] =
    [10, 20, 35, 60, 100, 180, 350, 600, 1000, 5000];

/// Gathering speed of `tier`, in tenths of the bare-hand speed; tier 0 is bare hands.
pub fn tool_speed_tenths(tier: u8) -> u32 {
    let index = usize::from(tier.clamp(1, MAX_TOOL_TIER)) - 1;
    TOOL_SPEED_TENTHS[index]
}

/// How rare an item is, which decides its price band in the economy and the colour of its slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemRarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

impl ItemRarity {
    /// The name the kit's slot piece carries: `slot` for common, `slot_<name>` for the rest.
    pub fn slot_piece(self) -> &'static str {
        match self {
            Self::Common => "slot",
            Self::Uncommon => "slot_uncommon",
            Self::Rare => "slot_rare",
            Self::Epic => "slot_epic",
            Self::Legendary => "slot_legendary",
        }
    }

    /// The i18n key of its name.
    pub fn label_key(self) -> &'static str {
        match self {
            Self::Common => "rarity.common",
            Self::Uncommon => "rarity.uncommon",
            Self::Rare => "rarity.rare",
            Self::Epic => "rarity.epic",
            Self::Legendary => "rarity.legendary",
        }
    }

    /// The three tones of the sparks it throws when picked up (lit top, left side, right side), vivid versions.
    pub fn spark_tones(self) -> [u32; 3] {
        match self {
            Self::Common => [0xffffff, 0xf4ead0, 0xdccfa6],
            Self::Uncommon => [0xd4ffa0, 0x9cf26a, 0x62d63c],
            Self::Rare => [0xb4e6ff, 0x72c4ff, 0x3f94f0],
            Self::Epic => [0xeccaff, 0xc48cff, 0x9560ee],
            Self::Legendary => [0xffeaa0, 0xffbe5c, 0xff8c38],
        }
    }

    /// The semitones above the pickup chime's own note of the notes it gains, played as an arpeggio after it.
    pub fn chime_intervals(self) -> &'static [i32] {
        match self {
            Self::Common => &[],
            Self::Uncommon => &[4],
            Self::Rare => &[4, 7],
            Self::Epic => &[4, 7, 12],
            Self::Legendary => &[4, 7, 12, 16],
        }
    }
}

/// The family a tool belongs to; a harvest rule asks for one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolKind {
    Axe,
    Pickaxe,
    Net,
    /// The builder's: it gathers nothing and helps to build.
    Hammer,
    /// A device that gathers nothing: it switches a button of the HUD on.
    Gadget,
}

/// One carriable item.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemDef {
    pub id: String,
    /// Name shown to the player.
    pub name: String,
    /// Most units one inventory slot holds.
    pub stack: u32,
    pub rarity: ItemRarity,
    /// Colour of the chips a blow knocks off what yields it, as six hex digits (`a0703c`).
    #[serde(default)]
    color: Option<String>,
    /// The pieces of the voxel kit (`iso::debris`) that stand for it: when what yields it comes apart, pieces.
    #[serde(default)]
    pub pieces: Vec<String>,
    /// Where it turns up on its own for whoever explores, if it does.
    #[serde(default)]
    pub loose: Option<Loose>,
}

/// How an item lies loose in the world.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Loose {
    pub surfaces: Vec<TerrainMaterial>,
    /// How often it turns up against the others of its ground.
    pub weight: u32,
}

impl ItemDef {
    /// Its name in the current language; the catalog's own `name` when no translation has it.
    pub fn label(&self) -> String {
        crate::i18n::tr_or(&format!("item.{}", self.id), &self.name)
    }

    /// The colour of its chips as `0xRRGGBB`, if it declares one.
    pub fn color(&self) -> Option<u32> {
        self.color
            .as_deref()
            .and_then(|hex| u32::from_str_radix(hex, 16).ok())
    }
}

/// What a tool does besides gathering faster.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolPerk {
    /// Felling a target takes its neighbours of the same family with it.
    Area,
    /// Everything a gather of its family yields is doubled.
    Double,
    /// Drops on the ground are drawn in from twice as far.
    Magnet,
    /// What the player builds costs a quarter less.
    Thrift,
}

/// One tool: equipment kept apart from the inventory slots.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolDef {
    pub id: String,
    pub name: String,
    pub kind: ToolKind,
    /// Level in the tool progression, `1..=MAX_TOOL_TIER`.
    pub tier: u8,
    /// What it does besides gathering faster, if anything.
    #[serde(default)]
    pub perk: Option<ToolPerk>,
    /// The next tool of its family a workshop forges out of it, if there is one.
    #[serde(default)]
    pub upgrade: Option<ToolUpgrade>,
}

/// What a workshop asks to turn a tool into the next of its family.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolUpgrade {
    /// Id of the tool it becomes.
    pub to: String,
    /// Coins it costs.
    pub coins: u32,
    /// Materials it uses up.
    pub needs: Vec<HarvestYield>,
}

impl ToolDef {
    /// Its name in the current language; the catalog's own `name` when no translation has it.
    pub fn label(&self) -> String {
        crate::i18n::tr_or(&format!("item.{}", self.id), &self.name)
    }

    /// Its perk in the current language, if it has one.
    pub fn perk_label(&self) -> Option<String> {
        self.perk
            .map(|perk| crate::i18n::tr(&format!("shop.perk.{}", perk.key())))
    }
}

impl ToolPerk {
    /// The word its translation is filed under.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Area => "area",
            Self::Double => "double",
            Self::Magnet => "magnet",
            Self::Thrift => "thrift",
        }
    }
}

/// Units of one item a harvest gives.
pub type HarvestYield = ItemAmount;

/// How an entity is gathered: the tool it needs, the work it takes and what it gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarvestRule {
    /// Tool kind required; `None` is gathered by hand.
    pub tool: Option<ToolKind>,
    /// Lowest tier of `tool` that can gather it; `0` when gathered by hand.
    pub tier: u8,
    /// Ticks of work at bare-hand speed.
    pub ticks: u32,
    pub yields: Vec<HarvestYield>,
    /// Whether the game floats a hand icon over it to teach that it can be gathered.
    pub marked: bool,
    /// Whether it only tells what the player gets back from what they built: nobody gathers it.
    pub built: bool,
}

/// The validated item content.
#[derive(Clone, Debug, PartialEq)]
pub struct ItemCatalog {
    items: HashMap<String, ItemDef>,
    tools: HashMap<String, ToolDef>,
    starting_tools: Vec<String>,
    rules: Vec<HarvestRule>,
    rule_of: HashMap<String, usize>,
}

impl ItemCatalog {
    /// The item with `id`.
    pub fn item(&self, id: &str) -> Option<&ItemDef> {
        self.items.get(id)
    }

    /// Every item's id, sorted.
    pub fn item_ids(&self) -> Vec<&str> {
        let mut ids: Vec<&str> = self.items.keys().map(String::as_str).collect();
        ids.sort_unstable();
        ids
    }

    /// The tool with `id`.
    pub fn tool(&self, id: &str) -> Option<&ToolDef> {
        self.tools.get(id)
    }

    /// Every tool's id, sorted.
    pub fn tool_ids(&self) -> Vec<&str> {
        let mut ids: Vec<&str> = self.tools.keys().map(String::as_str).collect();
        ids.sort_unstable();
        ids
    }

    /// The simplest tool of a family: the lowest tier (the first by id among equals).
    pub fn first_tool(&self, kind: ToolKind) -> Option<&ToolDef> {
        self.tool_ids()
            .into_iter()
            .filter_map(|id| self.tools.get(id))
            .filter(|tool| tool.kind == kind)
            .min_by_key(|tool| tool.tier)
    }

    /// The tools a new player lands with, in file order.
    pub fn starting_tools(&self) -> &[String] {
        &self.starting_tools
    }

    /// How entities of `blueprint` are gathered, if they can be.
    pub fn harvest_rule(&self, blueprint: &str) -> Option<&HarvestRule> {
        self.rule_of.get(blueprint).map(|index| &self.rules[*index])
    }

    /// Has the `blueprint` a player built give `yields` when they destroy it.
    pub fn dismantles(&mut self, blueprint: &str, yields: Vec<HarvestYield>) {
        self.rule_of.insert(blueprint.to_owned(), self.rules.len());
        self.rules.push(HarvestRule {
            tool: None,
            tier: 0,
            ticks: 0,
            yields,
            marked: false,
            built: true,
        });
    }
}

/// Everything the item content can declare wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemsError {
    Json(String),
    UnsupportedSchema { found: u32, expected: u32 },
    EmptyId,
    DuplicateId { id: String },
    InvalidStack { id: String },
    InvalidTier { id: String },
    UnknownTool { id: String },
    UnknownBlueprint { id: String },
    HarvestedTwice { id: String },
    HarvestsACharacter { id: String },
    UnknownItem { id: String },
    InvalidYield { id: String },
    InvalidWork { id: String },
    InvalidColor { id: String },
    InvalidUpgrade { id: String },
}

impl std::fmt::Display for ItemsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(err) => write!(f, "item content is not valid JSON: {err}"),
            Self::UnsupportedSchema { found, expected } => {
                write!(
                    f,
                    "item schema {found} is not supported, expected {expected}"
                )
            }
            Self::EmptyId => write!(f, "an item or tool has an empty id"),
            Self::DuplicateId { id } => write!(f, "id {id} is declared twice"),
            Self::InvalidStack { id } => write!(f, "item {id} must stack at least one unit"),
            Self::InvalidTier { id } => write!(f, "{id} has a tier outside the tool table"),
            Self::UnknownTool { id } => write!(f, "starting tool {id} is not declared"),
            Self::UnknownBlueprint { id } => {
                write!(f, "harvested blueprint {id} is not in the entity catalog")
            }
            Self::HarvestedTwice { id } => write!(f, "blueprint {id} is in two harvest rules"),
            Self::HarvestsACharacter { id } => {
                write!(
                    f,
                    "blueprint {id} is a character and cannot be harvested yet"
                )
            }
            Self::UnknownItem { id } => write!(f, "harvest yields undeclared item {id}"),
            Self::InvalidYield { id } => write!(f, "harvest of {id} yields nothing"),
            Self::InvalidWork { id } => write!(f, "harvest of {id} takes no work"),
            Self::InvalidColor { id } => {
                write!(f, "item {id} has a colour that is not six hex digits")
            }
            Self::InvalidUpgrade { id } => {
                write!(
                    f,
                    "tool {id} upgrades into something that is not a better tool of its family"
                )
            }
        }
    }
}

impl std::error::Error for ItemsError {}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRule {
    blueprints: Vec<String>,
    #[serde(default)]
    tool: Option<ToolKind>,
    #[serde(default)]
    tier: u8,
    ticks: u32,
    yields: Vec<HarvestYield>,
    #[serde(default)]
    marked: bool,
    #[serde(default)]
    built: bool,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RawCatalog {
    schema_version: u32,
    items: Vec<ItemDef>,
    tools: Vec<ToolDef>,
    #[serde(default)]
    starting_tools: Vec<String>,
    #[serde(default)]
    harvest: Vec<RawRule>,
}

/// Parses and validates the item content against the entity catalog its rules name.
pub fn parse_items(json: &str, entities: &EntityCatalog) -> Result<ItemCatalog, ItemsError> {
    let raw: RawCatalog =
        serde_json::from_str(json).map_err(|err| ItemsError::Json(err.to_string()))?;
    if raw.schema_version != ITEMS_SCHEMA_VERSION {
        return Err(ItemsError::UnsupportedSchema {
            found: raw.schema_version,
            expected: ITEMS_SCHEMA_VERSION,
        });
    }
    let mut seen = HashSet::new();
    let mut items = HashMap::new();
    for item in raw.items {
        check_id(&item.id, &mut seen)?;
        if item.stack == 0 {
            return Err(ItemsError::InvalidStack { id: item.id });
        }
        let hex_ok = |hex: &str| hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit());
        if item.color.as_deref().is_some_and(|hex| !hex_ok(hex)) {
            return Err(ItemsError::InvalidColor { id: item.id });
        }
        items.insert(item.id.clone(), item);
    }
    let mut tools = HashMap::new();
    for tool in raw.tools {
        check_id(&tool.id, &mut seen)?;
        if !(1..=MAX_TOOL_TIER).contains(&tool.tier) {
            return Err(ItemsError::InvalidTier { id: tool.id });
        }
        tools.insert(tool.id.clone(), tool);
    }
    for tool in tools.values() {
        let Some(upgrade) = &tool.upgrade else {
            continue;
        };
        let better = tools
            .get(&upgrade.to)
            .is_some_and(|next| next.kind == tool.kind && next.tier > tool.tier);
        let paid = upgrade.coins > 0
            && !upgrade.needs.is_empty()
            && upgrade
                .needs
                .iter()
                .all(|need| need.amount > 0 && items.contains_key(need.item.as_str()));
        if !better || !paid {
            return Err(ItemsError::InvalidUpgrade {
                id: tool.id.clone(),
            });
        }
    }
    if let Some(id) = raw
        .starting_tools
        .iter()
        .find(|id| !tools.contains_key(id.as_str()))
    {
        return Err(ItemsError::UnknownTool { id: id.clone() });
    }
    let mut rules = Vec::with_capacity(raw.harvest.len());
    let mut rule_of = HashMap::new();
    for raw_rule in raw.harvest {
        let index = rules.len();
        let name = raw_rule.blueprints.first().cloned().unwrap_or_default();
        for id in &raw_rule.blueprints {
            let blueprint = entities
                .entities
                .iter()
                .find(|blueprint| &blueprint.id == id)
                .ok_or_else(|| ItemsError::UnknownBlueprint { id: id.clone() })?;
            if blueprint.npc.is_some() {
                return Err(ItemsError::HarvestsACharacter { id: id.clone() });
            }
            if rule_of.insert(id.clone(), index).is_some() {
                return Err(ItemsError::HarvestedTwice { id: id.clone() });
            }
        }
        let tier_fits = match raw_rule.tool {
            Some(_) => (1..=MAX_TOOL_TIER).contains(&raw_rule.tier),
            None => raw_rule.tier == 0,
        };
        if !tier_fits {
            return Err(ItemsError::InvalidTier { id: name });
        }
        if raw_rule.ticks == 0 {
            return Err(ItemsError::InvalidWork { id: name });
        }
        if raw_rule.yields.is_empty() || raw_rule.yields.iter().any(|y| y.amount == 0) {
            return Err(ItemsError::InvalidYield { id: name });
        }
        if let Some(unknown) = raw_rule
            .yields
            .iter()
            .find(|y| !items.contains_key(y.item.as_str()))
        {
            return Err(ItemsError::UnknownItem {
                id: unknown.item.clone(),
            });
        }
        rules.push(HarvestRule {
            tool: raw_rule.tool,
            tier: raw_rule.tier,
            ticks: raw_rule.ticks,
            yields: raw_rule.yields,
            marked: raw_rule.marked,
            built: raw_rule.built,
        });
    }
    Ok(ItemCatalog {
        items,
        tools,
        starting_tools: raw.starting_tools,
        rules,
        rule_of,
    })
}

/// Rejects an empty id or one already declared by another item or tool.
fn check_id(id: &str, seen: &mut HashSet<String>) -> Result<(), ItemsError> {
    if id.is_empty() {
        return Err(ItemsError::EmptyId);
    }
    if !seen.insert(id.to_owned()) {
        return Err(ItemsError::DuplicateId { id: id.to_owned() });
    }
    Ok(())
}

impl StackLimits for ItemCatalog {
    fn stack_of(&self, item: &str) -> Option<u32> {
        self.item(item).map(|item| item.stack)
    }
}

#[cfg(test)]
#[path = "catalog.test.rs"]
pub(crate) mod tests;
