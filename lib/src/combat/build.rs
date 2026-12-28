use iso::building::{BuildEntry, BuildGroup, BuildingCatalog};
use iso::combat::{
    CombatCatalog, Cost, STRUCTURE_KINDS, Structure, StructureKind, affords, price_of,
    times_affordable,
};
use iso::grid::WorldCoord;
use iso::inventory::Inventory;

use super::plan::Plan;

/// How many rows a page of the build list has.
pub(crate) const BUILD_ROWS: usize = 6;
/// The picture of everything about building: the smith's hammer, neither an item nor a tool of the game.
pub(crate) const BUILD_ICON: &str = "smith_hammer";
/// Columns from which the player raises a structure instead of building another.
pub(crate) const RAISE_REACH: f64 = 1.5;
/// The blueprint whose sprite stands for the shelf of the defences.
const DEFENCES_FACE: &str = "dart_tower_1";
/// The sprites that stand for each kind of ground.
const GROUND_FACES: [(&str, &str); 4] = [
    ("road", "/assets/path/block_5.png"),
    ("lawn", "/assets/grass/block.png"),
    ("soil", "/assets/ground/block.png"),
    ("beach", "/assets/sand/block.png"),
];

/// An item a level costs and whether the player carries enough.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Price {
    pub(crate) item: String,
    pub(crate) amount: u32,
    pub(crate) covered: bool,
}

/// What taking a row does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RowTake {
    /// Opens a shelf: 0 the defences, then the groups of the building list.
    Open(usize),
    /// Raises the structure of this kind on a cell to its next level.
    Raise(StructureKind, WorldCoord),
    /// Starts choosing a place for it.
    Place(Plan),
}

/// One row of the build list.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BuildRow {
    pub(crate) take: RowTake,
    /// The sprite of what would stand.
    pub(crate) sprite: String,
    pub(crate) name: String,
    pub(crate) about: String,
    pub(crate) prices: Vec<Price>,
    /// What the row says at its right: the level it gives, that there is no more, or how many looks it has.
    pub(crate) tag: String,
    /// Whether the player can take it.
    pub(crate) ready: bool,
    /// How many of it they can build now; of a shelf, how many of its things.
    pub(crate) count: u32,
}

/// A press on the build list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BuildPress {
    /// The row of this number on the page.
    Row(usize),
    /// Back to the shelves.
    Back,
    /// The page before, and the one after.
    Less,
    More,
}

/// What the foot of the build list shows: whether there is a way back, and the page it is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct BuildFoot {
    pub(crate) back: bool,
    pub(crate) page: usize,
    pub(crate) pages: usize,
}

/// What the build list shows: a shelf, or all of them, and which page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Shelf {
    pub(crate) open: Option<usize>,
    pub(crate) page: usize,
}

impl Shelf {
    /// The pages `count` rows take.
    pub(crate) const fn pages(count: usize) -> usize {
        let pages = count.div_ceil(BUILD_ROWS);
        if pages == 0 { 1 } else { pages }
    }

    /// Goes `press`'s way over `count` rows; a press on a row changes nothing.
    pub(crate) fn turn(&mut self, press: BuildPress, count: usize) {
        let pages = Self::pages(count);
        match press {
            BuildPress::Row(_) => {}
            BuildPress::Back => *self = Self::default(),
            BuildPress::Less => self.page = (self.page + pages - 1) % pages,
            BuildPress::More => self.page = (self.page + 1) % pages,
        }
    }

    /// The rows of `all` on this page.
    pub(crate) fn page_of<T: Clone>(&self, all: &[T]) -> Vec<T> {
        let first = self.page.min(Self::pages(all.len()) - 1) * BUILD_ROWS;
        all.iter().skip(first).take(BUILD_ROWS).cloned().collect()
    }
}

/// `cost` against what the player carries.
pub(super) fn prices(cost: Vec<Cost>, inventory: &Inventory) -> Vec<Price> {
    cost.into_iter()
        .map(|cost| Price {
            covered: inventory.count(&cost.item) >= cost.amount,
            item: cost.item,
            amount: cost.amount,
        })
        .collect()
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
        take: beside.map_or(RowTake::Place(Plan::Defence(kind)), |one| {
            RowTake::Raise(kind, one.cell)
        }),
        sprite: shown
            .and_then(|level| sprite_of(&level.blueprint))
            .unwrap_or_default(),
        name: iso::i18n::tr(&format!("structure.{key}.name")),
        about: iso::i18n::tr(&format!("structure.{key}.about")),
        prices: next.map_or_else(Vec::new, |level| {
            prices(price_of(&level.cost, cheap), inventory)
        }),
        tag,
        ready: next.is_some_and(|level| affords(inventory, &price_of(&level.cost, cheap))),
        count: next.map_or(0, |level| {
            let times = times_affordable(inventory, &price_of(&level.cost, cheap));
            times.min(if beside.is_some() { 1 } else { u32::MAX })
        }),
    }
}

/// The sprite that stands for `entry`.
fn face_of(entry: &BuildEntry, sprite_of: impl Fn(&str) -> Option<String>) -> String {
    let ground = GROUND_FACES.iter().find(|(id, _)| *id == entry.id);
    ground
        .map(|(_, sprite)| (*sprite).to_owned())
        .or_else(|| sprite_of(entry.look(0)?))
        .unwrap_or_default()
}

/// What the player lacks nearby to build from `group`, in words; empty when it has it.
fn lack_of(group: &BuildGroup, allowed: bool) -> String {
    group
        .needs
        .as_ref()
        .filter(|_| !allowed)
        .map(|needs| iso::i18n::tr(&format!("build.needs.{needs}")))
        .unwrap_or_default()
}

/// The row of an entry of `group`; `allowed` tells whether what the group needs stands nearby.
pub(crate) fn entry_row(
    (group, allowed): (&BuildGroup, bool),
    entry: &BuildEntry,
    (inventory, cheap): (&Inventory, bool),
    sprite_of: impl Fn(&str) -> Option<String>,
) -> BuildRow {
    let cost = price_of(&entry.cost, cheap);
    let looks = entry.looks();
    let tag = if looks > 1 {
        iso::i18n::tr_with("build.looks", &[("count", &looks.to_string())])
    } else {
        String::new()
    };
    BuildRow {
        take: RowTake::Place(Plan::entry(&entry.id)),
        sprite: face_of(entry, sprite_of),
        name: iso::i18n::tr(&format!("building.{}", entry.id)),
        about: lack_of(group, allowed),
        ready: allowed && affords(inventory, &cost),
        count: if allowed {
            times_affordable(inventory, &cost)
        } else {
            0
        },
        prices: prices(cost, inventory),
        tag,
    }
}

/// The rows of the shelves; `allowed` tells of what each group needs, `able` what can be built of each shelf.
pub(crate) fn shelf_rows(
    catalog: &BuildingCatalog,
    (allowed, able): (impl Fn(&BuildGroup) -> bool, impl Fn(usize) -> u32),
    sprite_of: impl Fn(&str) -> Option<String>,
) -> Vec<BuildRow> {
    let shelf = |index: usize, id: &str, sprite: String, lack: String, count: usize| BuildRow {
        take: RowTake::Open(index),
        sprite,
        name: iso::i18n::tr(&format!("building.group.{id}.name")),
        about: if lack.is_empty() {
            iso::i18n::tr(&format!("building.group.{id}.about"))
        } else {
            lack
        },
        prices: Vec::new(),
        tag: count.to_string(),
        ready: true,
        count: able(index),
    };
    let defences = sprite_of(DEFENCES_FACE).unwrap_or_default();
    let first = shelf(
        0,
        "defences",
        defences,
        String::new(),
        STRUCTURE_KINDS
            .iter()
            .filter(|kind| kind.goes_anywhere())
            .count(),
    );
    std::iter::once(first)
        .chain(catalog.groups().iter().enumerate().map(|(index, group)| {
            let face = group
                .entries
                .first()
                .map(|entry| face_of(entry, &sprite_of));
            shelf(
                index + 1,
                &group.id,
                face.unwrap_or_default(),
                lack_of(group, allowed(group)),
                group.entries.len(),
            )
        }))
        .collect()
}

#[cfg(test)]
#[path = "build.test.rs"]
pub(crate) mod tests;
