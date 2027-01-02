use std::collections::HashMap;

use crate::harvest::impact::{SHAKE_MS, shake_offset};

/// Real milliseconds a hit keeps a raider white, and how much of it that covers at most.
const FLASH_MS: f64 = 170.0;
const FLASH_COVER: f64 = 0.9;
/// Real milliseconds before another hit jolts a raider again, so that what hits without rest blinks.
const AGAIN_MS: f64 = 250.0;
/// How much longer a critical hit keeps it white and how much wider it shakes it.
const CRITICAL: (f64, f64) = (1.4, 1.8);

/// What the last hit on a raider still does to its picture.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Jolt {
    age_ms: f64,
    critical: bool,
}

/// The raiders that were just hit, by id.
#[derive(Debug, Default)]
pub(crate) struct Jolts {
    live: HashMap<u64, Jolt>,
}

impl Jolts {
    /// Jolts the raider `id`, unless a hit that counts as much has just done it.
    pub(crate) fn hit(&mut self, id: u64, critical: bool) {
        let fresh = self
            .live
            .get(&id)
            .is_some_and(|jolt| jolt.age_ms < AGAIN_MS && (jolt.critical || !critical));
        if !fresh {
            let age_ms = 0.0;
            self.live.insert(id, Jolt { age_ms, critical });
        }
    }

    /// Lets `elapsed_ms` of real time go by.
    pub(crate) fn advance(&mut self, elapsed_ms: f64) {
        self.live.retain(|_, jolt| {
            jolt.age_ms += elapsed_ms.max(0.0);
            jolt.age_ms < SHAKE_MS
        });
    }

    /// How much white covers the raider `id`, from 0 to 1.
    pub(crate) fn white(&self, id: u64) -> f32 {
        let Some(jolt) = self.live.get(&id) else {
            return 0.0;
        };
        let longer = if jolt.critical { CRITICAL.0 } else { 1.0 };
        let gone = (jolt.age_ms / (FLASH_MS * longer)).min(1.0);
        (FLASH_COVER * (1.0 - gone.powi(3))) as f32
    }

    /// How far to one side the raider `id` is shaken, as a share of the tile's width.
    pub(crate) fn aside(&self, id: u64) -> f64 {
        self.live.get(&id).map_or(0.0, |jolt| {
            let wider = if jolt.critical { CRITICAL.1 } else { 1.0 };
            shake_offset(SHAKE_MS - jolt.age_ms) * wider
        })
    }
}

#[cfg(test)]
#[path = "jolts.test.rs"]
mod tests;
