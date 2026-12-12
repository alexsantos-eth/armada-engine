//! The rows of each tab, and carrying out the trade a row stands for.

use iso::economy::{
    EconomyCatalog, Market, MerchantKind, TradeError, Wallet, buy_item, buy_tool, sell_item,
};
use iso::i18n::{tr, tr_with};
use iso::inventory::Carried;
use iso::items::ItemCatalog;

use super::session::Tab;

/// What choosing a row does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RowAction {
    /// Sell every unit the player carries of this item.
    Sell { item: String },
    /// Buy this tool off the shelf.
    Buy { tool: String },
    /// Buy one unit of this material.
    BuyItem { item: String },
}

/// One line of the shop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ShopRow {
    pub(crate) action: RowAction,
    /// The id of the item sold or the tool bought: its icon.
    pub(crate) icon: String,
    pub(crate) name: String,
    /// What is on the row besides its name: the units carried or the tool's level.
    pub(crate) detail: String,
    /// Coins the row pays or costs.
    pub(crate) coins: u64,
    /// Whether choosing it does anything now.
    pub(crate) enabled: bool,
    /// Why it cannot be chosen, when it cannot.
    pub(crate) note: Option<&'static str>,
}

/// Everything the rows are read from.
pub(crate) struct ShopStock<'a> {
    /// What the merchant trades: materials at a market, tools at a smithy.
    pub(crate) kind: MerchantKind,
    pub(crate) carried: &'a Carried,
    pub(crate) wallet: &'a Wallet,
    pub(crate) market: &'a Market,
    pub(crate) economy: &'a EconomyCatalog,
    pub(crate) items: &'a ItemCatalog,
}

/// The rows of `tab`: what the player can sell (items villages pay for, summed over the slots, in
/// the catalog's id order) or what is on today's shelf (cheapest first).
pub(crate) fn rows(tab: Tab, stock: &ShopStock<'_>) -> Vec<ShopRow> {
    match tab {
        Tab::Sell => stock
            .items
            .item_ids()
            .into_iter()
            .filter_map(|id| {
                let count = stock.carried.inventory.count(id);
                let unit = stock.market.sell_price(stock.economy, id)?;
                let def = stock.items.item(id)?;
                (count > 0).then(|| ShopRow {
                    action: RowAction::Sell {
                        item: id.to_owned(),
                    },
                    icon: id.to_owned(),
                    name: def.label(),
                    detail: format!("x{count}"),
                    coins: u64::from(unit) * u64::from(count),
                    enabled: true,
                    note: None,
                })
            })
            .collect(),
        Tab::Buy if stock.kind == MerchantKind::Market => stock
            .economy
            .stock()
            .iter()
            .filter_map(|id| {
                let unit = stock.market.buy_price(stock.economy, id)?;
                let def = stock.items.item(id)?;
                let owned = stock.carried.inventory.count(id);
                Some(ShopRow {
                    action: RowAction::BuyItem { item: id.clone() },
                    icon: id.clone(),
                    name: def.label(),
                    detail: if owned > 0 {
                        tr_with("shop.owned", &[("count", &owned.to_string())])
                    } else {
                        String::new()
                    },
                    coins: u64::from(unit),
                    enabled: stock.wallet.coins() >= u64::from(unit),
                    note: None,
                })
            })
            .collect(),
        Tab::Buy => stock
            .market
            .offers()
            .iter()
            .filter_map(|offer| {
                let tool = stock.items.tool(&offer.tool)?;
                let owned = stock.carried.toolbelt.count(&offer.tool);
                let poor = stock.wallet.coins() < u64::from(offer.coins);
                Some(ShopRow {
                    action: RowAction::Buy {
                        tool: offer.tool.clone(),
                    },
                    icon: tool.id.clone(),
                    name: tool.label(),
                    detail: if owned > 0 {
                        tr_with(
                            "shop.level_owned",
                            &[
                                ("tier", &tool.tier.to_string()),
                                ("count", &owned.to_string()),
                            ],
                        )
                    } else {
                        tr_with("shop.level", &[("tier", &tool.tier.to_string())])
                    },
                    coins: u64::from(offer.coins),
                    // A tool that costs too much is only greyed out: no text says why.
                    enabled: !poor,
                    note: None,
                })
            })
            .collect(),
    }
}

/// What a trade came to: the words for it and the money that moved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Traded {
    /// «Vendiste Madera», «Compraste Pico de cobre».
    pub(crate) text: String,
    pub(crate) coins: u64,
    /// Whether the player got the coins (a sale) or paid them (a purchase).
    pub(crate) earned: bool,
}

/// Carries out what `row` stands for and says what happened.
pub(crate) fn trade(
    row: &ShopRow,
    carried: &mut Carried,
    wallet: &mut Wallet,
    market: &Market,
    economy: &EconomyCatalog,
    items: &ItemCatalog,
) -> Result<Traded, String> {
    match &row.action {
        RowAction::Sell { item } => {
            let count = carried.inventory.count(item);
            sell_item(&mut carried.inventory, wallet, market, economy, item, count)
                .map(|coins| Traded {
                    text: tr_with("shop.sold", &[("name", &row.name)]),
                    coins,
                    earned: true,
                })
                .map_err(refusal)
        }
        RowAction::BuyItem { item } => {
            buy_item(&mut carried.inventory, wallet, market, economy, items, item)
                .map(|coins| Traded {
                    text: tr_with("shop.bought", &[("name", &row.name)]),
                    coins: u64::from(coins),
                    earned: false,
                })
                .map_err(refusal)
        }
        RowAction::Buy { tool } => buy_tool(&mut carried.toolbelt, wallet, market, items, tool)
            .map(|coins| Traded {
                text: tr_with("shop.bought", &[("name", &row.name)]),
                coins: u64::from(coins),
                earned: false,
            })
            .map_err(refusal),
    }
}

fn refusal(error: TradeError) -> String {
    tr(match error {
        TradeError::NothingToSell => "shop.refusal.nothing_to_sell",
        TradeError::NotOffered | TradeError::NotForSale => "shop.refusal.not_for_sale",
        TradeError::TooPoor => "shop.refusal.too_poor",
        TradeError::NoRoom => "shop.refusal.no_room",
    })
}

#[cfg(test)]
#[path = "rows.test.rs"]
mod tests;
