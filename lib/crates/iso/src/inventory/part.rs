use super::{Carried, CarriedFormat, Inventory, RestoredCarried, starting_tools};
use crate::items::ItemCatalog;

/// Slots a player lands with, before any suit adds pockets.
pub const STARTING_SLOTS: usize = 12;
/// Where a save keeps what the player carries.
pub const INVENTORY_FORMAT: CarriedFormat = CarriedFormat {
    part: "inventory",
    version: 1,
};

/// What a new player lands with: `capacity` empty slots and the starting tools.
pub fn starting_load(capacity: usize, items: &ItemCatalog) -> Carried {
    Carried {
        inventory: Inventory::new(capacity),
        belt: starting_tools(items),
    }
}

/// The load a save's `systems` records, in an inventory of `capacity` slots.
pub fn saved_load(
    systems: &serde_json::Value,
    capacity: usize,
    items: &ItemCatalog,
) -> Option<RestoredCarried> {
    INVENTORY_FORMAT.read(systems, capacity, items, |id| items.tool(id).is_some())
}

#[cfg(test)]
#[path = "part.test.rs"]
mod tests;
