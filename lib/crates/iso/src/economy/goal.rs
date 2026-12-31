use crate::economy::{EconomyCatalog, Market};
use crate::inventory::{Carried, Inventory};

/// The next upgrade worth saving for: a tool the player lacks, with what it costs on this planet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Goal {
    pub tool: String,
    pub coins: u32,
}

impl Goal {
    /// The share of the price `coins` cover, from `0.0` to `1.0`.
    pub fn share(&self, coins: u64) -> f32 {
        (coins as f64 / f64::from(self.coins.max(1))).min(1.0) as f32
    }
}

/// The cheapest smithy tool the player does not carry yet, on `market`'s planet; `None` once all are owned.
pub fn next_goal(economy: &EconomyCatalog, market: &Market, carried: &Carried) -> Option<Goal> {
    economy
        .goods()
        .iter()
        .filter(|good| carried.toolbelt.count(&good.tool) == 0)
        .filter_map(|good| {
            market.good_price(economy, &good.tool).map(|coins| Goal {
                tool: good.tool.clone(),
                coins,
            })
        })
        .min_by(|a, b| a.coins.cmp(&b.coins).then_with(|| a.tool.cmp(&b.tool)))
}

/// The coins the whole backpack would fetch at `market`.
pub fn sale_worth(economy: &EconomyCatalog, market: &Market, inventory: &Inventory) -> u64 {
    inventory
        .slots()
        .iter()
        .flatten()
        .filter_map(|stack| {
            let price = market.sell_price(economy, &stack.item)?;
            Some(u64::from(price) * u64::from(stack.count))
        })
        .sum()
}

#[cfg(test)]
#[path = "goal.test.rs"]
mod tests;
