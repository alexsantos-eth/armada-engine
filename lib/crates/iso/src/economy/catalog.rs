use std::collections::{BTreeMap, HashSet};

use crate::entities::EntityCatalog;
use crate::items::{ItemCatalog, ToolKind};
use crate::terrain::derive_seed;

/// The schema of `economy.json` this parser accepts.
pub const ECONOMY_SCHEMA_VERSION: u32 = 1;

/// Widest share, in percent, a planet may move its prices away from the base ones.
pub const MAX_PLANET_SPREAD: u32 = 90;

/// A tool a merchant may stock, with its base price in coins.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct Good {
    pub tool: String,
    pub coins: u32,
    /// The family of the tool, filled in when the economy is validated.
    #[serde(skip)]
    pub kind: Option<ToolKind>,
}

#[derive(serde::Deserialize)]
struct RawPrice {
    item: String,
    coins: u32,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RawEconomy {
    schema_version: u32,
    currency: String,
    merchants: Vec<String>,
    smiths: Vec<String>,
    stock: Vec<String>,
    buy_markup: u32,
    planet_spread: u32,
    catalog_size: usize,
    prices: Vec<RawPrice>,
    #[serde(default)]
    basics: Vec<String>,
    #[serde(default)]
    focus: BTreeMap<String, Vec<ToolKind>>,
    #[serde(default)]
    shelves: BTreeMap<String, Vec<String>>,
    goods: Vec<Good>,
}

/// Everything the content can declare wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EconomyError {
    Json(String),
    UnsupportedSchema {
        found: u32,
        expected: u32,
    },
    EmptyCurrency,
    /// A merchant blueprint the entity catalog does not have, or that is a character.
    UnknownMerchant {
        id: String,
    },
    NoMerchants,
    /// No smithy to sell tools in.
    NoSmiths,
    /// A workshop focus that names a blueprint that is not a workshop.
    FocusOutsideWorkshops {
        id: String,
    },
    /// A shelf that names a blueprint that is not a market.
    ShelfOutsideMarkets {
        id: String,
    },
    /// A market with a shelf of its own and nothing on it.
    EmptyShelf {
        id: String,
    },
    /// A blueprint listed both as a market and as a smithy.
    BothKinds {
        id: String,
    },
    /// A markup under 100 %, which would sell for less than the market pays.
    CheapMarkup {
        found: u32,
    },
    /// A price or good that names an item or tool the item catalog does not declare.
    UnknownItem {
        id: String,
    },
    UnknownTool {
        id: String,
    },
    /// An item priced twice, or a tool offered twice.
    Duplicate {
        id: String,
    },
    /// A price of zero coins.
    FreePrice {
        id: String,
    },
    /// A spread over [`MAX_PLANET_SPREAD`], which could take a price to zero.
    SpreadTooWide {
        found: u32,
    },
    /// A catalog that offers nothing, or no goods to stock it with.
    EmptyCatalog,
}

/// What a merchant trades.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MerchantKind {
    /// Buys what is gathered and sells materials.
    Market,
    /// Sells tools.
    Smithy,
}

/// The validated economy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EconomyCatalog {
    currency: String,
    merchants: Vec<String>,
    smiths: Vec<String>,
    stock: Vec<String>,
    buy_markup: u32,
    planet_spread: u32,
    catalog_size: usize,
    prices: BTreeMap<String, u32>,
    basics: Vec<String>,
    focus: BTreeMap<String, Vec<ToolKind>>,
    shelves: BTreeMap<String, Vec<String>>,
    goods: Vec<Good>,
}

impl EconomyCatalog {
    /// What the money is called, plural, as the shop writes it.
    pub fn currency(&self) -> &str {
        &self.currency
    }

    /// Whether an entity of this blueprint trades.
    pub fn is_merchant(&self, blueprint: &str) -> bool {
        self.merchant_kind(blueprint).is_some()
    }

    /// What an entity of this blueprint trades, if it trades: materials at a market, tools at a smithy.
    pub fn merchant_kind(&self, blueprint: &str) -> Option<MerchantKind> {
        if self.merchants.iter().any(|id| id == blueprint) {
            Some(MerchantKind::Market)
        } else if self.smiths.iter().any(|id| id == blueprint) {
            Some(MerchantKind::Smithy)
        } else {
            None
        }
    }

    /// The tool families a workshop deals in; empty when it deals in all of them.
    pub fn workshop_focus(&self, blueprint: &str) -> &[ToolKind] {
        self.focus.get(blueprint).map_or(&[], Vec::as_slice)
    }

    /// The materials the market of this blueprint sells: its own shelf, or the common stock without one.
    pub fn shelf(&self, blueprint: &str) -> &[String] {
        self.shelves.get(blueprint).unwrap_or(&self.stock)
    }

    /// Whether some market sells `item`.
    pub fn is_stocked(&self, item: &str) -> bool {
        self.stock
            .iter()
            .chain(self.shelves.values().flatten())
            .any(|id| id == item)
    }

    /// The materials a market without a shelf of its own sells, in file order.
    pub fn stock(&self) -> &[String] {
        &self.stock
    }

    /// The base coins one unit of `item` fetches, if villages buy it.
    pub fn base_price(&self, item: &str) -> Option<u32> {
        self.prices.get(item).copied()
    }

    /// The tools merchants may stock, in file order.
    pub fn goods(&self) -> &[Good] {
        &self.goods
    }

    /// Whether every smithy has `tool` on its shelf every day.
    pub fn is_basic(&self, tool: &str) -> bool {
        self.basics.iter().any(|id| id == tool)
    }

    /// How many tools a merchant has on offer at once, besides the basic ones.
    pub const fn catalog_size(&self) -> usize {
        self.catalog_size
    }
}

/// Parses and validates the economy against the item and entity content it names.
pub fn parse_economy(
    json: &str,
    items: &ItemCatalog,
    entities: &EntityCatalog,
) -> Result<EconomyCatalog, EconomyError> {
    let raw: RawEconomy =
        serde_json::from_str(json).map_err(|err| EconomyError::Json(err.to_string()))?;
    if raw.schema_version != ECONOMY_SCHEMA_VERSION {
        return Err(EconomyError::UnsupportedSchema {
            found: raw.schema_version,
            expected: ECONOMY_SCHEMA_VERSION,
        });
    }
    if raw.currency.trim().is_empty() {
        return Err(EconomyError::EmptyCurrency);
    }
    if raw.merchants.is_empty() {
        return Err(EconomyError::NoMerchants);
    }
    if raw.smiths.is_empty() {
        return Err(EconomyError::NoSmiths);
    }
    for id in raw.merchants.iter().chain(&raw.smiths) {
        let known = entities
            .entities
            .iter()
            .any(|blueprint| &blueprint.id == id && blueprint.npc.is_none());
        if !known {
            return Err(EconomyError::UnknownMerchant { id: id.clone() });
        }
    }
    if let Some(id) = raw.smiths.iter().find(|id| raw.merchants.contains(id)) {
        return Err(EconomyError::BothKinds { id: id.clone() });
    }
    if let Some(id) = raw.focus.keys().find(|id| !raw.smiths.contains(id)) {
        return Err(EconomyError::FocusOutsideWorkshops { id: id.clone() });
    }
    if let Some(id) = raw.shelves.keys().find(|id| !raw.merchants.contains(id)) {
        return Err(EconomyError::ShelfOutsideMarkets { id: id.clone() });
    }
    if let Some((id, _)) = raw.shelves.iter().find(|(_, shelf)| shelf.is_empty()) {
        return Err(EconomyError::EmptyShelf { id: id.clone() });
    }
    if raw.buy_markup < 100 {
        return Err(EconomyError::CheapMarkup {
            found: raw.buy_markup,
        });
    }
    if raw.planet_spread > MAX_PLANET_SPREAD {
        return Err(EconomyError::SpreadTooWide {
            found: raw.planet_spread,
        });
    }
    if raw.catalog_size == 0 || raw.goods.is_empty() {
        return Err(EconomyError::EmptyCatalog);
    }
    let mut prices = BTreeMap::new();
    for price in raw.prices {
        if items.item(&price.item).is_none() {
            return Err(EconomyError::UnknownItem { id: price.item });
        }
        if price.coins == 0 {
            return Err(EconomyError::FreePrice { id: price.item });
        }
        if prices.insert(price.item.clone(), price.coins).is_some() {
            return Err(EconomyError::Duplicate { id: price.item });
        }
    }
    for id in raw.stock.iter().chain(raw.shelves.values().flatten()) {
        if !prices.contains_key(id) {
            return Err(EconomyError::UnknownItem { id: id.clone() });
        }
    }
    let mut stocked = HashSet::new();
    let mut goods = raw.goods;
    for good in &mut goods {
        let Some(tool) = items.tool(&good.tool) else {
            return Err(EconomyError::UnknownTool {
                id: good.tool.clone(),
            });
        };
        good.kind = Some(tool.kind);
        if good.coins == 0 {
            return Err(EconomyError::FreePrice {
                id: good.tool.clone(),
            });
        }
        if !stocked.insert(good.tool.clone()) {
            return Err(EconomyError::Duplicate {
                id: good.tool.clone(),
            });
        }
    }
    if let Some(id) = raw.basics.iter().find(|id| !stocked.contains(*id)) {
        return Err(EconomyError::UnknownTool { id: id.clone() });
    }
    Ok(EconomyCatalog {
        currency: raw.currency,
        merchants: raw.merchants,
        smiths: raw.smiths,
        stock: raw.stock,
        buy_markup: raw.buy_markup,
        planet_spread: raw.planet_spread,
        catalog_size: raw.catalog_size,
        prices,
        basics: raw.basics,
        focus: raw.focus,
        shelves: raw.shelves,
        goods,
    })
}

/// One tool on offer, at its price on this planet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub tool: String,
    pub coins: u32,
    /// The family of the tool.
    pub kind: Option<ToolKind>,
}

/// What a merchant pays and charges on one planet on one day: the planet moves every price by one share.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Market {
    percent: u32,
    day: u64,
    offers: Vec<Offer>,
}

/// `base` coins scaled by `percent`, rounded to the nearest coin and never below one.
fn scaled(base: u32, percent: u32) -> u32 {
    let coins = (u64::from(base) * u64::from(percent) + 50) / 100;
    u32::try_from(coins.max(1)).unwrap_or(u32::MAX)
}

impl Market {
    /// The market of the planet grown from `seed` on `day` (the world clock's day count).
    pub fn open(economy: &EconomyCatalog, seed: u64, day: u64) -> Self {
        let spread = economy.planet_spread;
        let draw = derive_seed(seed, "economy.prices") % u64::from(2 * spread + 1);
        let percent = 100 - spread + u32::try_from(draw).unwrap_or(0);
        let shelf = derive_seed(derive_seed(seed, "economy.stock"), &day.to_string());
        let (basics, ranked): (Vec<&Good>, Vec<&Good>) = economy
            .goods
            .iter()
            .partition(|good| economy.is_basic(&good.tool));
        let mut kinds: Vec<Option<ToolKind>> = ranked.iter().map(|good| good.kind).collect();
        kinds.sort();
        kinds.dedup();
        let mut shelved: Vec<&Good> = Vec::new();
        for kind in kinds {
            let mut family: Vec<&Good> = ranked
                .iter()
                .copied()
                .filter(|good| good.kind == kind)
                .collect();
            family.sort_by_key(|good| (derive_seed(shelf, &good.tool), good.tool.clone()));
            shelved.extend(family.into_iter().take(economy.catalog_size));
        }
        let mut offers: Vec<Offer> = shelved
            .into_iter()
            .chain(basics)
            .map(|good| Offer {
                tool: good.tool.clone(),
                coins: scaled(good.coins, percent),
                kind: good.kind,
            })
            .collect();
        offers.sort_by_key(|offer| (offer.coins, offer.tool.clone()));
        Self {
            percent,
            day,
            offers,
        }
    }

    /// The share of the base prices this planet charges, in percent.
    pub const fn percent(&self) -> u32 {
        self.percent
    }

    /// The day this shelf was stocked for.
    pub const fn day(&self) -> u64 {
        self.day
    }

    /// The tools on the shelf, cheapest first.
    pub fn offers(&self) -> &[Offer] {
        &self.offers
    }

    /// The coins `tool` costs on this planet whether or not it is on today's shelf, if a smithy ever sells it.
    pub fn good_price(&self, economy: &EconomyCatalog, tool: &str) -> Option<u32> {
        economy
            .goods
            .iter()
            .find(|good| good.tool == tool)
            .map(|good| scaled(good.coins, self.percent))
    }

    /// The offer for `tool`, if it is on the shelf today.
    pub fn offer(&self, tool: &str) -> Option<&Offer> {
        self.offers.iter().find(|offer| offer.tool == tool)
    }

    /// The coins one unit of `item` costs at a market, if any stocks it: the price villages pay, marked up.
    pub fn buy_price(&self, economy: &EconomyCatalog, item: &str) -> Option<u32> {
        economy
            .is_stocked(item)
            .then(|| self.sell_price(economy, item))
            .flatten()
            .map(|sell| scaled(sell, economy.buy_markup))
    }

    /// The coins one unit of `item` fetches here, if villages buy it.
    pub fn sell_price(&self, economy: &EconomyCatalog, item: &str) -> Option<u32> {
        economy
            .base_price(item)
            .map(|base| scaled(base, self.percent))
    }
}

#[cfg(test)]
#[path = "catalog.test.rs"]
pub(crate) mod tests;
