//! Finding a blueprint among the catalog's hundred and more: the categories the menu groups them
//! in, how a search matches, and which entries a browser lists.

use super::brush::turned_blueprint;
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
        folders: &["house", "building"],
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

/// The category a blueprint belongs to, from the folder of its sprite; the last one ("Animados")
/// takes anything that no folder claims.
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

/// An id written to be read: `hut_moss` as `Hut moss`.
pub fn display_name(id: &str) -> String {
    let spaced = id.replace('_', " ");
    let mut letters = spaced.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// Whether `id` is the second axis of a pair the player turns between (`mead_hall_y` next to
/// `mead_hall_x`): the menu lists the pair once, since a turn picks the other.
fn is_turned_twin(catalog: &EntityCatalog, id: &str) -> bool {
    let Some(twin) = turned_blueprint(id) else {
        return false;
    };
    let second = id
        .split('_')
        .find(|segment| *segment == "x" || *segment == "y")
        == Some("y");
    second
        && catalog
            .entities
            .iter()
            .any(|blueprint| blueprint.id == twin)
}

/// The entry of the browser list that stands for `index`: the blueprint itself, or the first axis
/// of its pair, so the choice in hand lights up whichever way it is turned.
pub fn listed_index(catalog: &EntityCatalog, index: usize) -> usize {
    let Some(blueprint) = catalog.entities.get(index) else {
        return index;
    };
    if !is_turned_twin(catalog, &blueprint.id) {
        return index;
    }
    turned_blueprint(&blueprint.id)
        .and_then(|twin| catalog.entities.iter().position(|other| other.id == twin))
        .unwrap_or(index)
}

/// The blueprints a browser lists for `query` inside `category` (every one when `None`), as catalog
/// indices in catalog order.
pub fn browse_entities(
    catalog: &EntityCatalog,
    query: &str,
    category: Option<usize>,
) -> Vec<usize> {
    let words: Vec<String> = query
        .split(|letter: char| letter.is_whitespace() || letter == '_')
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect();
    catalog
        .entities
        .iter()
        .enumerate()
        .filter(|(_, blueprint)| {
            let own = category_of(blueprint);
            if category.is_some_and(|wanted| wanted != own) {
                return false;
            }
            if is_turned_twin(catalog, &blueprint.id) {
                return false;
            }
            let id = blueprint.id.to_lowercase();
            let label = ENTITY_CATEGORIES[own].label().to_lowercase();
            words
                .iter()
                .all(|word| id.contains(word.as_str()) || label.contains(word.as_str()))
        })
        .map(|(index, _)| index)
        .collect()
}

#[cfg(test)]
#[path = "browse.test.rs"]
mod tests;
