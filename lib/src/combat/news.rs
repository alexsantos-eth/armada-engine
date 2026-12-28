use std::collections::HashSet;

/// Milliseconds between two looks at what the player can build.
const LOOKS_EVERY_MS: f64 = 400.0;
/// Milliseconds the backpack shakes for, and those that have to pass before it shakes again.
pub(crate) const SHAKE_MS: f64 = 900.0;
const SHAKE_REST_MS: f64 = 5000.0;

/// What the player can build now and which of it they have not been told of.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct BuildNews {
    /// The shelf and the name of each thing they can build; nothing before the first look.
    able: Option<HashSet<(usize, String)>>,
    fresh: HashSet<(usize, String)>,
    due_ms: f64,
    /// How long ago the backpack last started to shake.
    shaken_ms: Option<f64>,
}

impl BuildNews {
    /// Ages it by a frame; tells whether it is time to look again.
    pub(crate) fn advance(&mut self, elapsed_ms: f64) -> bool {
        self.due_ms -= elapsed_ms;
        self.shaken_ms = self
            .shaken_ms
            .map(|age| age + elapsed_ms)
            .filter(|age| *age < SHAKE_REST_MS);
        self.due_ms <= 0.0
    }

    /// Takes what can be built now: what could not before is news, and what no longer can stops being so.
    pub(crate) fn look(&mut self, able: HashSet<(usize, String)>) {
        self.due_ms = LOOKS_EVERY_MS;
        let before = self.able.take();
        self.fresh.retain(|one| able.contains(one));
        let new: Vec<_> = before.map_or_else(Vec::new, |before| {
            able.difference(&before).cloned().collect()
        });
        if !new.is_empty() && self.shaken_ms.is_none() {
            self.shaken_ms = Some(0.0);
        }
        self.fresh.extend(new);
        self.able = Some(able);
    }

    /// The player has seen the list: nothing in it is news any more.
    pub(crate) fn seen(&mut self) {
        self.fresh.clear();
    }

    /// How many things they can build that they have not seen.
    pub(crate) fn fresh(&self) -> usize {
        self.fresh.len()
    }

    /// How many things of the shelf `index` can be built.
    pub(crate) fn able_in(&self, index: usize) -> u32 {
        let able = self.able.iter().flatten();
        able.filter(|(shelf, _)| *shelf == index).count() as u32
    }

    /// How long the backpack has been shaking, while it does.
    pub(crate) fn shaking(&self) -> Option<f64> {
        self.shaken_ms.filter(|age| *age < SHAKE_MS)
    }
}

#[cfg(test)]
#[path = "news.test.rs"]
mod tests;
