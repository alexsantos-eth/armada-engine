use iso::combat::{CombatCatalog, STRUCTURE_KINDS, Structure, StructureKind, affords, price_of};
use iso::grid::WorldCoord;
use iso::inventory::Inventory;
use iso::projection::GridPoint;

/// How many rows the build list has.
pub(crate) const BUILD_ROWS: usize = STRUCTURE_KINDS.len();
/// The picture of everything about building: the smith's hammer, neither an item nor a tool of the game.
pub(crate) const BUILD_ICON: &str = "smith_hammer";
/// Columns from which the player raises a structure instead of building another.
pub(crate) const RAISE_REACH: f64 = 2.3;
/// The furthest cells from the player a structure goes up on, and the nearest, so it never pins the player.
const BUILD_REACH: i32 = 2;
const BUILD_GAP: f64 = 1.05;
/// Columns a cell right ahead of the player is worth against one at its side.
const AHEAD: f64 = 1.6;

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

/// The row of `kind` for what the player carries, whether it builds for less and the structure of that kind beside them, if any.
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

/// The cells around `at` a structure may go up on, the ones the player looks at first.
pub(crate) fn cells_ahead(at: GridPoint, heading: GridPoint) -> Vec<WorldCoord> {
    let (x, y) = (at.x.round() as i32, at.y.round() as i32);
    let long = heading.x.hypot(heading.y).max(1e-6);
    let mut cells: Vec<(f64, WorldCoord)> = (-BUILD_REACH..=BUILD_REACH)
        .flat_map(|dx| (-BUILD_REACH..=BUILD_REACH).map(move |dy| (dx, dy)))
        .map(|(dx, dy)| WorldCoord {
            x: x + dx,
            y: y + dy,
        })
        .filter_map(|cell| {
            let (dx, dy) = (f64::from(cell.x) - at.x, f64::from(cell.y) - at.y);
            let far = dx.hypot(dy);
            let ahead = (dx * heading.x + dy * heading.y) / (far.max(1e-6) * long);
            (far >= BUILD_GAP).then_some((far - ahead * AHEAD, cell))
        })
        .collect();
    cells.sort_by(|a, b| a.0.total_cmp(&b.0));
    cells.into_iter().map(|(_, cell)| cell).collect()
}

#[cfg(test)]
#[path = "build.test.rs"]
pub(crate) mod tests;
