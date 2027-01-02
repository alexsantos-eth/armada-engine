use iso_engine_core::maker::{self as engine, BrowseEntry};

use crate::entities::{EntityBlueprint, EntityCatalog};

/// A group of blueprints the menu offers as one filter chip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntityCategory {
    /// The key of the chip's text; a search also matches the text, so `houses` lists the houses.
    pub key: &'static str,
    /// The art folders (`/assets/<folder>/…`) whose sprites belong to the category.
    folders: &'static [&'static str],
}

impl EntityCategory {
    /// What the chip says, in the current language.
    pub fn label(&self) -> String {
        crate::i18n::tr(&format!("maker.category.{}", self.key))
    }
}

/// The categories, in the order the chips are listed. Every art folder of the catalog is in one.
pub const ENTITY_CATEGORIES: [EntityCategory; 6] = [
    EntityCategory {
        key: "houses",
        folders: &["house", "building", "defence"],
    },
    EntityCategory {
        key: "trees",
        folders: &["tree", "bush"],
    },
    EntityCategory {
        key: "beach",
        folders: &["beach"],
    },
    EntityCategory {
        key: "field",
        folders: &["field", "rock"],
    },
    EntityCategory {
        key: "barren",
        folders: &["barren"],
    },
    EntityCategory {
        key: "animated",
        folders: &["animated", "crab", "rabbit", "chicken", "hen"],
    },
];

/// The category a blueprint belongs to, from the folder of its sprite; the last takes the rest.
pub fn category_of(blueprint: &EntityBlueprint) -> usize {
    let folder = blueprint
        .asset
        .sprite
        .trim_start_matches('/')
        .split('/')
        .nth(1)
        .unwrap_or_default();
    ENTITY_CATEGORIES
        .iter()
        .position(|category| category.folders.contains(&folder))
        .unwrap_or(ENTITY_CATEGORIES.len() - 1)
}

/// The labels of the categories, in the current language.
fn labels() -> Vec<String> {
    ENTITY_CATEGORIES
        .iter()
        .map(EntityCategory::label)
        .collect()
}

/// The catalog as a list to search, where a category finds all that is in it.
fn entries<'a>(catalog: &'a EntityCatalog, labels: &'a [String]) -> Vec<BrowseEntry<'a>> {
    let blueprints = catalog.entities.iter();
    blueprints
        .map(|blueprint| BrowseEntry {
            id: &blueprint.id,
            label: labels
                .get(category_of(blueprint))
                .map_or("", String::as_str),
        })
        .collect()
}

/// The entry of the browser list that stands for `index`: the blueprint itself, or the first axis of its pair.
pub fn listed_index(catalog: &EntityCatalog, index: usize) -> usize {
    engine::listed_index(&entries(catalog, &[]), index)
}

/// The blueprints a browser lists for `query` inside `category` (every one when `None`), as catalog indices.
pub fn browse_entities(
    catalog: &EntityCatalog,
    query: &str,
    category: Option<usize>,
) -> Vec<usize> {
    let mut found = engine::browse(&entries(catalog, &labels()), query);
    if let Some(wanted) = category {
        found.retain(|index| category_of(&catalog.entities[*index]) == wanted);
    }
    found
}

#[cfg(test)]
#[path = "browse.test.rs"]
mod tests;
