use crate::economy::{EconomyCatalog, Market};
use crate::inventory::Tools;
use crate::inventory::{Belt, Inventory};
use crate::items::ItemCatalog;

/// The coins a player has. Money is carried by the player, not by a planet: it survives travel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Wallet {
    coins: u64,
}

impl Wallet {
    /// A wallet holding `coins`.
    pub const fn with(coins: u64) -> Self {
        Self { coins }
    }

    /// The coins in it.
    pub const fn coins(&self) -> u64 {
        self.coins
    }

    /// Adds coins, stopping at the largest count there is.
    pub fn earn(&mut self, coins: u64) {
        self.coins = self.coins.saturating_add(coins);
    }

    /// Takes `coins` out if there are that many.
    pub fn spend(&mut self, coins: u64) -> bool {
        match self.coins.checked_sub(coins) {
            Some(left) => {
                self.coins = left;
                true
            }
            None => false,
        }
    }
}

/// Why a trade did not happen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TradeError {
    /// Villages do not buy that, or the player does not carry that many.
    NothingToSell,
    /// The tool is not on today's shelf.
    NotOffered,
    /// The wallet holds fewer coins than the price.
    TooPoor,
    /// The market does not sell that material.
    NotForSale,
    /// The backpack has no room for it.
    NoRoom,
    /// The materials an upgrade asks for are not all carried.
    MissingMaterials,
}

/// Sells up to `amount` units of `item` at this market and returns the coins earned.
pub fn sell_item(
    inventory: &mut Inventory,
    wallet: &mut Wallet,
    market: &Market,
    economy: &EconomyCatalog,
    item: &str,
    amount: u32,
) -> Result<u64, TradeError> {
    let price = market
        .sell_price(economy, item)
        .ok_or(TradeError::NothingToSell)?;
    let units = amount.min(inventory.count(item));
    if units == 0 || !inventory.take(item, units) {
        return Err(TradeError::NothingToSell);
    }
    let coins = u64::from(price) * u64::from(units);
    wallet.earn(coins);
    Ok(coins)
}

/// Buys one unit of the material `item` at a market and returns its price.
pub fn buy_item(
    inventory: &mut Inventory,
    wallet: &mut Wallet,
    market: &Market,
    economy: &EconomyCatalog,
    items: &ItemCatalog,
    item: &str,
) -> Result<u32, TradeError> {
    let price = market
        .buy_price(economy, item)
        .ok_or(TradeError::NotForSale)?;
    if wallet.coins() < u64::from(price) {
        return Err(TradeError::TooPoor);
    }
    if inventory.add(item, 1, items) > 0 {
        return Err(TradeError::NoRoom);
    }
    wallet.spend(u64::from(price));
    Ok(price)
}

/// Buys one `tool` off today's shelf into the belt and returns its price.
pub fn buy_tool(
    toolbelt: &mut Belt,
    wallet: &mut Wallet,
    market: &Market,
    items: &ItemCatalog,
    tool: &str,
) -> Result<u32, TradeError> {
    let offer = market.offer(tool).ok_or(TradeError::NotOffered)?;
    if wallet.coins() < u64::from(offer.coins) {
        return Err(TradeError::TooPoor);
    }
    if !toolbelt.gain(tool, items) {
        return Err(TradeError::NotOffered);
    }
    wallet.spend(u64::from(offer.coins));
    Ok(offer.coins)
}

/// Turns one carried `tool` into the next of its family for the coins and materials it asks, and returns its id.
pub fn upgrade_tool(
    toolbelt: &mut Belt,
    inventory: &mut Inventory,
    wallet: &mut Wallet,
    items: &ItemCatalog,
    tool: &str,
) -> Result<String, TradeError> {
    let upgrade = items
        .tool(tool)
        .and_then(|def| def.upgrade.as_ref())
        .ok_or(TradeError::NotOffered)?;
    if toolbelt.count(tool) == 0 {
        return Err(TradeError::NotOffered);
    }
    if wallet.coins() < u64::from(upgrade.coins) {
        return Err(TradeError::TooPoor);
    }
    if upgrade
        .needs
        .iter()
        .any(|need| inventory.count(&need.item) < need.amount)
    {
        return Err(TradeError::MissingMaterials);
    }
    for need in &upgrade.needs {
        inventory.take(&need.item, need.amount);
    }
    wallet.spend(u64::from(upgrade.coins));
    toolbelt.take(tool);
    toolbelt.gain(&upgrade.to, items);
    Ok(upgrade.to.clone())
}

#[cfg(test)]
#[path = "trade.test.rs"]
mod tests;
