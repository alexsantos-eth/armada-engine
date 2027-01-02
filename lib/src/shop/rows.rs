use iso::economy::{
    EconomyCatalog, Market, MerchantKind, TradeError, Wallet, buy_item, buy_tool, sell_item,
    upgrade_tool,
};
use iso::i18n::{tr, tr_with};
use iso::inventory::Carried;
use iso::inventory::Tools;
use iso::items::{ItemCatalog, ToolKind};

use super::session::Tab;
use crate::combat::Price;

/// What choosing a row does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RowAction {
    /// Sell every unit the player carries of this item.
    Sell { item: String },
    /// Buy this tool off the shelf.
    Buy { tool: String },
    /// Buy one unit of this material.
    BuyItem { item: String },
    /// Turn this carried tool into the next of its family.
    Upgrade { tool: String },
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
    /// The materials the row asks for, each with how many the player carries.
    pub(crate) needs: Vec<Price>,
    /// Coins the row pays or costs.
    pub(crate) coins: u64,
    /// Whether choosing it does anything now.
    pub(crate) enabled: bool,
    /// Why it cannot be chosen, when it cannot.
    pub(crate) note: Option<String>,
}

/// Everything the rows are read from.
pub(crate) struct ShopStock<'a> {
    /// What the merchant trades: materials at a market, tools at a smithy.
    pub(crate) kind: MerchantKind,
    /// The tool families the workshop deals in; empty when it deals in all.
    pub(crate) focus: &'a [ToolKind],
    /// The materials the market sells; empty at a workshop.
    pub(crate) shelf: &'a [String],
    pub(crate) carried: &'a Carried,
    pub(crate) wallet: &'a Wallet,
    pub(crate) market: &'a Market,
    pub(crate) economy: &'a EconomyCatalog,
    pub(crate) items: &'a ItemCatalog,
}

/// The rows of `tab`: what the player can sell.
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
                    needs: Vec::new(),
                    note: None,
                })
            })
            .collect(),
        Tab::Buy if stock.kind == MerchantKind::Market => stock
            .shelf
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
                    needs: Vec::new(),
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
                if !deals_in(stock, tool.kind) && !stock.economy.is_basic(&offer.tool) {
                    return None;
                }
                let owned = stock.carried.belt.count(&offer.tool);
                if owned > 0 && stock.economy.is_basic(&offer.tool) {
                    return None;
                }
                let poor = stock.wallet.coins() < u64::from(offer.coins);
                Some(ShopRow {
                    action: RowAction::Buy {
                        tool: offer.tool.clone(),
                    },
                    icon: tool.id.clone(),
                    name: tool.label(),
                    detail: tool_detail(tool, owned),
                    coins: u64::from(offer.coins),
                    enabled: !poor,
                    needs: Vec::new(),
                    note: None,
                })
            })
            .collect(),
        Tab::Upgrade => upgrade_rows(stock),
    }
}

/// Whether the workshop deals in the tools of `kind`.
fn deals_in(stock: &ShopStock<'_>, kind: ToolKind) -> bool {
    stock.focus.is_empty() || stock.focus.contains(&kind)
}

/// One row for each carried tool this workshop can turn into the next of its family.
fn upgrade_rows(stock: &ShopStock<'_>) -> Vec<ShopRow> {
    let belt = &stock.carried.belt;
    belt.owned()
        .into_iter()
        .filter_map(|(id, _)| {
            let tool = stock.items.tool(id)?;
            let upgrade = tool.upgrade.as_ref()?;
            let next = stock.items.tool(&upgrade.to)?;
            if !deals_in(stock, tool.kind)
                || belt.best_tier(tool.kind, stock.items) >= Some(next.tier)
            {
                return None;
            }
            let short = upgrade
                .needs
                .iter()
                .any(|need| stock.carried.inventory.count(&need.item) < need.amount);
            let poor = stock.wallet.coins() < u64::from(upgrade.coins);
            let needs: Vec<Price> = upgrade
                .needs
                .iter()
                .map(|need| {
                    let have = stock.carried.inventory.count(&need.item);
                    Price {
                        item: need.item.clone(),
                        have,
                        amount: need.amount,
                        covered: have >= need.amount,
                    }
                })
                .collect();
            Some(ShopRow {
                action: RowAction::Upgrade {
                    tool: id.to_owned(),
                },
                icon: next.id.clone(),
                name: tr_with("shop.upgrade_to", &[("name", &next.label())]),
                detail: String::new(),
                needs,
                coins: u64::from(upgrade.coins),
                enabled: !short && !poor,
                note: if short {
                    Some(tr("shop.refusal.missing"))
                } else if poor {
                    Some(tr("shop.refusal.too_poor"))
                } else {
                    None
                },
            })
        })
        .collect()
}

/// What a tool's row says besides its name: its level, how many are carried and its perk.
fn tool_detail(tool: &iso::items::ToolDef, owned: u32) -> String {
    let tier = tool.tier.to_string();
    let level = if owned > 0 {
        tr_with(
            "shop.level_owned",
            &[("tier", &tier), ("count", &owned.to_string())],
        )
    } else {
        tr_with("shop.level", &[("tier", &tier)])
    };
    match tool.perk_label() {
        Some(perk) => format!("{level} - {perk}"),
        None => level,
    }
}

/// What a trade came to: the words for it and the money that moved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Traded {
    /// «Vendiste Tronco», «Compraste Pico de cobre».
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
        RowAction::Upgrade { tool } => upgrade_tool(
            &mut carried.belt,
            &mut carried.inventory,
            wallet,
            items,
            tool,
        )
        .map(|made| Traded {
            text: tr_with(
                "shop.upgraded",
                &[(
                    "name",
                    &items.tool(&made).map_or(made.clone(), |def| def.label()),
                )],
            ),
            coins: items
                .tool(tool)
                .and_then(|def| def.upgrade.as_ref())
                .map_or(0, |upgrade| u64::from(upgrade.coins)),
            earned: false,
        })
        .map_err(refusal),
        RowAction::Buy { tool } => buy_tool(&mut carried.belt, wallet, market, items, tool)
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
        TradeError::MissingMaterials => "shop.refusal.missing",
    })
}

#[cfg(test)]
#[path = "rows.test.rs"]
mod tests;
