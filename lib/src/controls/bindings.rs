use std::collections::BTreeMap;

use super::action::{Action, LISTED};
use super::button::Button;

/// The version of the file the bindings are saved in.
const SCHEMA_VERSION: u32 = 1;

/// The bindings as they are saved: for each device, the buttons of each action.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Saved {
    schema_version: u32,
    #[serde(default)]
    keyboard: BTreeMap<String, [Option<String>; 2]>,
}

/// Which buttons ask for which action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Bindings {
    /// The main button and the other one of each action, in the order of `LISTED`.
    slots: [[Option<Button>; 2]; LISTED.len()],
}

impl Default for Bindings {
    fn default() -> Self {
        Self {
            slots: LISTED.map(Action::defaults),
        }
    }
}

/// Where `action` is among the ones the player maps.
fn place_of(action: Action) -> Option<usize> {
    LISTED.iter().position(|listed| *listed == action)
}

impl Bindings {
    /// Whether some action the player maps has `button`.
    pub(crate) fn holds(&self, button: Button) -> bool {
        self.slots.iter().flatten().flatten().any(|b| *b == button)
    }

    /// The buttons of `action`; a fixed one keeps its own while no listed one takes them.
    pub(crate) fn buttons(&self, action: Action) -> [Option<Button>; 2] {
        match place_of(action) {
            Some(place) => self.slots[place],
            None => action
                .defaults()
                .map(|button| button.filter(|button| !self.holds(*button))),
        }
    }

    /// Whether any button of `action` is what `is` tells: down, or just pressed.
    pub(crate) fn any(&self, action: Action, is: impl Fn(Button) -> bool) -> bool {
        self.buttons(action).into_iter().flatten().any(is)
    }

    /// Gives `button` to the `slot` of `action`; whoever had it takes the one that leaves.
    pub(crate) fn bind(&mut self, action: Action, slot: usize, button: Button) {
        let Some(place) = place_of(action) else {
            return;
        };
        let old = self.slots[place][slot];
        for held in self.slots.iter_mut().flatten() {
            if *held == Some(button) {
                *held = old;
            }
        }
        self.slots[place][slot] = Some(button);
    }

    /// Leaves the `slot` of `action` with no button.
    pub(crate) fn clear(&mut self, action: Action, slot: usize) {
        if let Some(place) = place_of(action) {
            self.slots[place][slot] = None;
        }
    }

    /// The bindings as the text that is saved.
    pub(crate) fn to_json(&self) -> String {
        let keyboard = LISTED
            .into_iter()
            .zip(self.slots)
            .filter_map(|(action, slots)| {
                let ids = slots.map(|button| button.map(Button::id));
                Some((action.id()?.to_owned(), ids))
            })
            .collect();
        let saved = Saved {
            schema_version: SCHEMA_VERSION,
            keyboard,
        };
        serde_json::to_string(&saved).unwrap_or_default()
    }

    /// The bindings saved as `text`; what it lacks opens as by default, if nobody took its buttons.
    pub(crate) fn from_json(text: &str) -> Option<Self> {
        let saved: Saved = serde_json::from_str(text).ok()?;
        if saved.schema_version != SCHEMA_VERSION {
            return None;
        }
        let mut read = Self {
            slots: [[None; 2]; LISTED.len()],
        };
        let mut lacking = Vec::new();
        for (place, action) in LISTED.into_iter().enumerate() {
            let Some(ids) = action.id().and_then(|id| saved.keyboard.get(id)) else {
                lacking.push(place);
                continue;
            };
            for (slot, id) in ids.iter().enumerate() {
                let button = id.as_deref().and_then(Button::from_id);
                read.slots[place][slot] = button.filter(|button| !read.holds(*button));
            }
        }
        for place in lacking {
            let free = LISTED[place]
                .defaults()
                .map(|button| button.filter(|button| !read.holds(*button)));
            read.slots[place] = free;
        }
        Some(read)
    }
}

#[cfg(test)]
#[path = "bindings.test.rs"]
mod tests;
