//! What a blow does to the view: chips burst where the hands land; a felling throws a bigger burst.

use iso::grid::WorldCoord;
use iso::harvest::HarvestTarget;

/// A burst of chips the dust is due to raise.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Burst {
    pub(crate) anchor: WorldCoord,
    pub(crate) elevation: i32,
    /// The colour of the item it yields, if it declares one.
    pub(crate) color: Option<u32>,
    /// Whether this is the last blow, the target giving way.
    pub(crate) felled: bool,
}

/// What a step's blow did, for the sound it makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Blow {
    /// A new blow landed on what is being struck.
    Strike,
    /// What was being struck gave way.
    Felled,
}

/// The bursts in flight.
#[derive(Clone, Debug, Default)]
pub(crate) struct Impacts {
    seen_strikes: u64,
    bursts: Vec<Burst>,
}

impl Impacts {
    /// Takes the harvester's count of blows landed, what is being struck, what was felled this step
    /// and the colour of what it yields; a new blow queues a burst.
    pub(crate) fn notice(
        &mut self,
        strikes: u64,
        struck: Option<&HarvestTarget>,
        felled: Option<&HarvestTarget>,
        color: Option<u32>,
    ) -> Option<Blow> {
        let landed = strikes > self.seen_strikes;
        self.seen_strikes = strikes;
        if let Some(target) = felled {
            self.bursts.push(Burst {
                anchor: target.anchor,
                elevation: target.elevation,
                color,
                felled: true,
            });
            return Some(Blow::Felled);
        }
        if let (true, Some(target)) = (landed, struck) {
            self.bursts.push(Burst {
                anchor: target.anchor,
                elevation: target.elevation,
                color,
                felled: false,
            });
            return Some(Blow::Strike);
        }
        None
    }

    /// The bursts due, emptied out.
    pub(crate) fn take_bursts(&mut self) -> Vec<Burst> {
        std::mem::take(&mut self.bursts)
    }
}

#[cfg(test)]
#[path = "impact.test.rs"]
mod tests;
