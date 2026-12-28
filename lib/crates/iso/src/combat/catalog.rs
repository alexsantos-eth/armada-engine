use serde::Deserialize;

use super::ailments::Ailment;
use super::fences::{stands_as, stood_blueprints};

use crate::entities::EntityCatalog;
use crate::inventory::Inventory;
use crate::items::{HarvestYield, ItemCatalog};

/// The version of `data/combat.json` this engine reads.
pub const COMBAT_SCHEMA_VERSION: u32 = 1;

/// The share of what was spent on a structure that taking it down gives back.
pub const REFUND: (u32, u32) = (3, 4);
/// Ticks of work that taking a structure down asks for.
pub const DISMANTLE_TICKS: u32 = 50;

/// The raiders that come at the player, all of them shaped from the player's own model.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RaiderKind {
    /// The horned one that makes the crowd.
    Grunt,
    /// The small crested one that outruns a walking player.
    Runner,
    /// The slow mossy one that takes a beating.
    Brute,
    /// The crowned one that leads every fifth raid.
    King,
}

/// Every raider, in the order of the catalogue.
pub const RAIDER_KINDS: [RaiderKind; 4] = [
    RaiderKind::Grunt,
    RaiderKind::Runner,
    RaiderKind::Brute,
    RaiderKind::King,
];

/// What the player can build to hold the ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StructureKind {
    /// Quick darts at one raider.
    DartTower,
    /// A row of stakes that holds the raiders and stings whoever strikes it.
    Barricade,
    /// A shell on the ground that blows up under whoever steps on it, and loads itself again.
    Mine,
    /// Slow boulders that burst on a group.
    BoulderTower,
    /// A bowl of coals that breathes fire over whoever comes close.
    FlameTower,
    /// A dripping totem that slows and stings everything around it.
    ResinTotem,
    /// An amber crystal whose bolts leap from raider to raider.
    AmberSpire,
    /// The hut of the helpers that go with the player, one more each level.
    Camp,
    /// The camp's light: it heals, doubles the spoils and is where a fallen player wakes.
    Beacon,
    /// A stretch of rails that joins the next ones and closes the way to the raiders.
    Fence,
    /// The same in stone, slower to break.
    Wall,
    /// The way through a fence: it opens for the player alone.
    Gate,
    /// The player's own ship, mended where it fell: a haven that ends up shooting.
    Ship,
}

/// Every structure, in the order the build list shows them.
pub const STRUCTURE_KINDS: [StructureKind; 13] = [
    StructureKind::DartTower,
    StructureKind::Barricade,
    StructureKind::Mine,
    StructureKind::BoulderTower,
    StructureKind::FlameTower,
    StructureKind::ResinTotem,
    StructureKind::AmberSpire,
    StructureKind::Camp,
    StructureKind::Beacon,
    StructureKind::Fence,
    StructureKind::Wall,
    StructureKind::Gate,
    StructureKind::Ship,
];

/// Those who live in a camp, each with its trade.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HelperKind {
    /// Throws stones at the raiders.
    Slinger,
    /// Cures the wounds and the ailments of the player.
    Healer,
    /// Repairs what the raiders crack, also in the middle of a raid.
    Mason,
}

/// Every helper, in the order a camp takes them in.
pub const HELPER_KINDS: [HelperKind; 3] =
    [HelperKind::Slinger, HelperKind::Healer, HelperKind::Mason];

impl StructureKind {
    /// The key of its texts: `structure.<key>` and `structure.<key>.about`.
    pub const fn key(self) -> &'static str {
        match self {
            Self::DartTower => "dart_tower",
            Self::Barricade => "barricade",
            Self::Mine => "mine",
            Self::BoulderTower => "boulder_tower",
            Self::FlameTower => "flame_tower",
            Self::ResinTotem => "resin_totem",
            Self::AmberSpire => "amber_spire",
            Self::Camp => "camp",
            Self::Beacon => "beacon",
            Self::Fence => "fence",
            Self::Wall => "wall",
            Self::Gate => "gate",
            Self::Ship => "ship",
        }
    }

    /// Whether the raiders go for it; they walk over a mine without seeing it.
    pub const fn tempts(self) -> bool {
        !matches!(self, Self::Mine)
    }

    /// Whether the player heals by it, wakes at it after a fall and earns double near it.
    pub const fn shelters(self) -> bool {
        matches!(self, Self::Beacon | Self::Ship)
    }

    /// Whether the player builds it wherever they like; the ship only stands where it fell.
    pub const fn goes_anywhere(self) -> bool {
        !matches!(self, Self::Ship)
    }

    /// The columns a side of its ground takes.
    pub const fn side(self) -> u8 {
        if matches!(self, Self::Ship) { 2 } else { 1 }
    }
}

/// What a raider may leave on the ground when it falls.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Loot {
    pub item: String,
    pub amount: u32,
    /// How likely it is, from 0 to 1.
    pub chance: f64,
}

/// The ailment a raider's blow may leave on the player.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Affliction {
    pub kind: Ailment,
    /// How likely a blow leaves it, from 0 to 1.
    pub chance: f64,
    /// Health each bite takes.
    #[serde(default)]
    pub bite: f64,
    pub ticks: u32,
}

/// One kind of raider: what it takes, what it does and what it leaves.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RaiderDef {
    pub id: RaiderKind,
    /// Health in the first raid; later raids multiply it.
    pub health: f64,
    pub damage: f64,
    /// Columns a second.
    pub speed: f64,
    /// Experience its spark is worth.
    pub xp: u32,
    /// Coins it drops when it falls.
    pub coins: u32,
    /// Its size against the player's.
    pub size: f64,
    /// The first raid it joins.
    pub from_wave: u32,
    /// How often it is picked against the others; `0` never is.
    pub weight: u32,
    /// The items it may leave, each rolled on its own.
    #[serde(default)]
    pub loot: Vec<Loot>,
    /// How likely it is to leave a boon, from 0 to 1.
    #[serde(default)]
    pub boon: f64,
    /// What its blow may leave on the player.
    #[serde(default)]
    pub ail: Option<Affliction>,
}

/// Units of an item a level of a structure costs.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cost {
    pub item: String,
    pub amount: u32,
}

/// One level of a structure.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StructureLevel {
    /// The entity that stands in the world for it.
    pub blueprint: String,
    pub cost: Vec<Cost>,
    pub health: f64,
    /// Columns it reaches.
    pub range: f64,
    pub damage: f64,
    /// Ticks between two of its blows.
    pub cooldown: u32,
    /// Columns its blow bursts over; `0` hits one raider.
    #[serde(default)]
    pub splash: f64,
    /// The share of their speed raiders in range lose.
    #[serde(default)]
    pub slow: f64,
    /// Raiders its bolt leaps to after the first.
    #[serde(default)]
    pub chain: u32,
    /// Damage of each beat of the fire it sets.
    #[serde(default)]
    pub burn: f64,
    /// Damage of each beat of the venom its darts carry.
    #[serde(default)]
    pub venom: f64,
    /// Ticks its bolt leaves a raider dazed.
    #[serde(default)]
    pub daze: u32,
    /// Health each cure of its healer gives the player.
    #[serde(default)]
    pub mend: f64,
    /// Damage to whoever strikes it.
    #[serde(default)]
    pub thorns: f64,
}

/// A structure and its levels, the first one built and the rest raised over it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StructureDef {
    pub id: StructureKind,
    pub levels: Vec<StructureLevel>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RawCombat {
    schema_version: u32,
    raiders: Vec<RaiderDef>,
    structures: Vec<StructureDef>,
}

/// The validated content of `data/combat.json`.
#[derive(Clone, Debug, PartialEq)]
pub struct CombatCatalog {
    raiders: Vec<RaiderDef>,
    structures: Vec<StructureDef>,
}

/// What the content can declare wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CombatError {
    Json(String),
    Schema(u32),
    /// A raider or structure the engine knows is not declared exactly once, in its order.
    Roster,
    /// A number that has to be positive is not; the text names who declares it.
    Number(String),
    UnknownItem(String),
    UnknownBlueprint(String),
}

impl std::fmt::Display for CombatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(reason) => write!(f, "combat content is not valid JSON: {reason}"),
            Self::Schema(found) => write!(f, "combat content has schema version {found}"),
            Self::Roster => write!(
                f,
                "combat content does not list every raider and structure once"
            ),
            Self::Number(who) => write!(f, "{who} declares a number out of range"),
            Self::UnknownItem(item) => {
                write!(f, "the combat content names the unknown item {item}")
            }
            Self::UnknownBlueprint(id) => {
                write!(f, "a structure stands as the unknown entity {id}")
            }
        }
    }
}

impl std::error::Error for CombatError {}

/// Whether every number of a level makes sense.
fn level_is_sound(level: &StructureLevel) -> bool {
    level.health > 0.0
        && level.range > 0.0
        && level.damage >= 0.0
        && level.cooldown > 0
        && level.splash >= 0.0
        && (0.0..1.0).contains(&level.slow)
        && level.burn >= 0.0
        && level.venom >= 0.0
        && level.thorns >= 0.0
        && level.mend >= 0.0
        && !level.cost.is_empty()
        && level.cost.iter().all(|cost| cost.amount > 0)
}

/// Parses `json` and checks it against the items and the entities it names.
pub fn parse_combat(
    json: &str,
    items: &ItemCatalog,
    entities: &EntityCatalog,
) -> Result<CombatCatalog, CombatError> {
    let raw: RawCombat =
        serde_json::from_str(json).map_err(|error| CombatError::Json(error.to_string()))?;
    if raw.schema_version != COMBAT_SCHEMA_VERSION {
        return Err(CombatError::Schema(raw.schema_version));
    }
    let raiders: Vec<RaiderKind> = raw.raiders.iter().map(|def| def.id).collect();
    let structures: Vec<StructureKind> = raw.structures.iter().map(|def| def.id).collect();
    if raiders != RAIDER_KINDS || structures != STRUCTURE_KINDS {
        return Err(CombatError::Roster);
    }
    for raider in &raw.raiders {
        let sound = raider.health > 0.0
            && raider.damage > 0.0
            && raider.speed > 0.0
            && raider.size > 0.0
            && raider.xp > 0
            && raider.from_wave > 0
            && (0.0..=1.0).contains(&raider.boon)
            && raider.ail.is_none_or(|ail| {
                (0.0..=1.0).contains(&ail.chance) && ail.bite >= 0.0 && ail.ticks > 0
            })
            && raider
                .loot
                .iter()
                .all(|loot| loot.amount > 0 && (0.0..=1.0).contains(&loot.chance));
        if !sound {
            return Err(CombatError::Number(format!("{:?}", raider.id)));
        }
        if let Some(loot) = raider
            .loot
            .iter()
            .find(|loot| items.item(&loot.item).is_none())
        {
            return Err(CombatError::UnknownItem(loot.item.clone()));
        }
    }
    for structure in &raw.structures {
        if structure.levels.is_empty() || !structure.levels.iter().all(level_is_sound) {
            return Err(CombatError::Number(structure.id.key().to_owned()));
        }
        for level in &structure.levels {
            if let Some(cost) = level
                .cost
                .iter()
                .find(|cost| items.item(&cost.item).is_none())
            {
                return Err(CombatError::UnknownItem(cost.item.clone()));
            }
            let known = |id: &String| entities.entities.iter().any(|entity| entity.id == *id);
            let stood = stood_blueprints(structure.id, &level.blueprint);
            if let Some(unknown) = stood.into_iter().find(|id| !known(id)) {
                return Err(CombatError::UnknownBlueprint(unknown));
            }
        }
    }
    Ok(CombatCatalog {
        raiders: raw.raiders,
        structures: raw.structures,
    })
}

impl CombatCatalog {
    /// What `kind` is.
    pub fn raider(&self, kind: RaiderKind) -> &RaiderDef {
        &self.raiders[kind as usize]
    }

    /// Every raider, in the order of the catalogue.
    pub fn raiders(&self) -> &[RaiderDef] {
        &self.raiders
    }

    /// What `kind` is, with its levels.
    pub fn structure(&self, kind: StructureKind) -> &StructureDef {
        &self.structures[kind as usize]
    }

    /// Level `level` (from 1) of `kind`, if it goes that far.
    pub fn level(&self, kind: StructureKind, level: u8) -> Option<&StructureLevel> {
        self.structure(kind)
            .levels
            .get(usize::from(level).checked_sub(1)?)
    }

    /// What taking down `kind` at `level` gives back: most of all that was spent on it, never all.
    pub fn refund(&self, kind: StructureKind, level: u8) -> Vec<Cost> {
        let mut spent: Vec<Cost> = Vec::new();
        let levels = &self.structure(kind).levels;
        for cost in levels
            .iter()
            .take(usize::from(level))
            .flat_map(|one| &one.cost)
        {
            match spent.iter_mut().find(|one| one.item == cost.item) {
                Some(one) => one.amount += cost.amount,
                None => spent.push(cost.clone()),
            }
        }
        refund_of(&spent)
    }

    /// Has the items know what each level of each structure gives back when the player takes it down.
    pub fn teach_dismantling(&self, items: &mut ItemCatalog) {
        for def in &self.structures {
            for (index, level) in def.levels.iter().enumerate() {
                let tier = index as u8 + 1;
                let yields: Vec<HarvestYield> = self
                    .refund(def.id, tier)
                    .into_iter()
                    .map(|cost| HarvestYield {
                        item: cost.item,
                        amount: cost.amount,
                    })
                    .collect();
                for blueprint in stood_blueprints(def.id, &level.blueprint) {
                    items.dismantles(&blueprint, DISMANTLE_TICKS, yields.clone(), false);
                }
            }
        }
    }

    /// The structure and level (from 1) an entity of `blueprint` stands for, if any.
    pub fn of_blueprint(&self, blueprint: &str) -> Option<(StructureKind, u8)> {
        self.structures.iter().find_map(|def| {
            let at = def
                .levels
                .iter()
                .position(|level| stands_as(def.id, &level.blueprint, blueprint))?;
            Some((def.id, u8::try_from(at + 1).ok()?))
        })
    }
}

/// What taking something down gives back of the `spent` on it: most of it, never all.
pub fn refund_of(spent: &[Cost]) -> Vec<Cost> {
    spent
        .iter()
        .map(|cost| Cost {
            item: cost.item.clone(),
            amount: (cost.amount * REFUND.0 / REFUND.1).max(1),
        })
        .collect()
}

/// What `cost` comes to for a builder, a quarter less with a `thrifty` tool.
pub fn price_of(cost: &[Cost], thrifty: bool) -> Vec<Cost> {
    cost.iter()
        .map(|part| Cost {
            item: part.item.clone(),
            amount: if thrifty {
                (part.amount * 3).div_ceil(4)
            } else {
                part.amount
            },
        })
        .collect()
}

/// Whether `inventory` holds everything `cost` asks for.
pub fn affords(inventory: &Inventory, cost: &[Cost]) -> bool {
    cost.iter()
        .all(|part| inventory.count(&part.item) >= part.amount)
}

/// How many times `inventory` holds what `cost` asks for.
pub fn times_affordable(inventory: &Inventory, cost: &[Cost]) -> u32 {
    cost.iter()
        .filter(|part| part.amount > 0)
        .map(|part| inventory.count(&part.item) / part.amount)
        .min()
        .unwrap_or(u32::MAX)
}

/// Takes `cost` out of `inventory`, all of it or nothing.
pub fn pay(inventory: &mut Inventory, cost: &[Cost]) -> bool {
    affords(inventory, cost)
        && cost
            .iter()
            .all(|part| inventory.take(&part.item, part.amount))
}

#[cfg(test)]
#[path = "catalog.test.rs"]
pub(crate) mod tests;
