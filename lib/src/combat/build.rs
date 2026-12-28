use iso::combat::{CombatCatalog, STRUCTURE_KINDS, Structure, StructureKind, affords, price_of};
use iso::grid::WorldCoord;
use iso::inventory::Inventory;

/// How many rows the build list has.
pub(crate) const BUILD_ROWS: usize = STRUCTURE_KINDS.len();
/// The picture of everything about building: the smith's hammer, neither an item nor a tool of the game.
pub(crate) const BUILD_ICON: &str = "smith_hammer";
/// Columns from which the player raises a structure instead of building another.
pub(crate) const RAISE_REACH: f64 = 1.5;
/// An item a level costs and whether the player carries enough.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Price {
    pub(crate) item: String,
    pub(crate) amount: u32,
    pub(crate) covered: bool,
}

/// One row of the build list: a new structure, or the next level of the one beside the player.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BuildRow {
    pub(crate) kind: StructureKind,
    /// The sprite of what would stand.
    pub(crate) sprite: String,
    pub(crate) name: String,
    pub(crate) about: String,
    pub(crate) prices: Vec<Price>,
    /// The structure it raises, by its cell; `None` builds a new one.
    pub(crate) raises: Option<WorldCoord>,
    /// What the row says at its right: the level it gives, or that there is no more.
    pub(crate) tag: String,
    /// Whether the player can pay for it.
    pub(crate) ready: bool,
}

/// The row of `kind`: its price for what the player carries and the one beside them it would raise.
pub(crate) fn build_row(
    kind: StructureKind,
    catalog: &CombatCatalog,
    beside: Option<&Structure>,
    (inventory, cheap): (&Inventory, bool),
    sprite_of: impl Fn(&str) -> Option<String>,
) -> BuildRow {
    let level = beside.map_or(1, |one| one.level + 1);
    let next = catalog.level(kind, level);
    let shown = next.or_else(|| catalog.level(kind, level.saturating_sub(1)));
    let key = kind.key();
    let tag = match (beside, next) {
        (_, None) => iso::i18n::tr("build.top"),
        (Some(_), Some(_)) => iso::i18n::tr_with("build.raise", &[("level", &level.to_string())]),
        (None, Some(_)) => String::new(),
    };
    BuildRow {
        kind,
        sprite: shown
            .and_then(|level| sprite_of(&level.blueprint))
            .unwrap_or_default(),
        name: iso::i18n::tr(&format!("structure.{key}.name")),
        about: iso::i18n::tr(&format!("structure.{key}.about")),
        prices: next.map_or_else(Vec::new, |level| {
            price_of(&level.cost, cheap)
                .into_iter()
                .map(|cost| Price {
                    covered: inventory.count(&cost.item) >= cost.amount,
                    item: cost.item,
                    amount: cost.amount,
                })
                .collect()
        }),
        raises: beside.map(|one| one.cell),
        tag,
        ready: next.is_some_and(|level| affords(inventory, &price_of(&level.cost, cheap))),
    }
}

#[cfg(test)]
#[path = "build.test.rs"]
pub(crate) mod tests;
