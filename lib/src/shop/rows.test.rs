//! Tests for the rows of the shop and the trades behind them.

use super::*;
use iso::economy::parse_economy;

fn world() -> (ItemCatalog, EconomyCatalog) {
    let entities: iso::entities::EntityCatalog =
        serde_json::from_str(include_str!("../../data/entities.json")).unwrap();
    let items = iso::items::parse_items(include_str!("../../data/items.json"), &entities).unwrap();
    let economy =
        parse_economy(include_str!("../../data/economy.json"), &items, &entities).unwrap();
    (items, economy)
}

fn market(economy: &EconomyCatalog) -> Market {
    Market::open(economy, 11, 0)
}

#[test]
fn the_sell_tab_lists_what_is_carried_and_paid_for() {
    let (items, economy) = world();
    let market = market(&economy);
    let mut carried = iso::inventory::starting_load(6, &items);
    carried.inventory.add("wood", 70, &items);
    carried.inventory.add("stone", 4, &items);
    let wallet = Wallet::default();
    let stock = ShopStock {
        kind: MerchantKind::Market,
        focus: &[],
        shelf: economy.stock(),
        carried: &carried,
        wallet: &wallet,
        market: &market,
        economy: &economy,
        items: &items,
    };
    let sell = rows(Tab::Sell, &stock);
    let names: Vec<_> = sell.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, ["Rock", "Log"].map(str::to_owned));
    assert_eq!(sell[1].detail, "x70", "two slots of wood are one row");
    let unit = u64::from(market.sell_price(&economy, "wood").unwrap());
    assert_eq!(sell[1].coins, unit * 70);
    assert!(sell.iter().all(|row| row.enabled && row.note.is_none()));
}

#[test]
fn the_buy_tab_shows_the_shelf_and_greys_out_what_cannot_be_bought() {
    let (items, economy) = world();
    let market = market(&economy);
    let mut carried = iso::inventory::starting_load(6, &items);
    carried.belt.gain("flint_axe", &items);
    let offers: Vec<_> = market
        .offers()
        .iter()
        .filter(|offer| offer.tool != "flint_axe")
        .collect();
    let extra = offers
        .iter()
        .position(|offer| !economy.is_basic(&offer.tool))
        .unwrap();
    carried.belt.gain(&offers[extra].tool, &items);
    let wallet = Wallet::with(0);
    let stock = ShopStock {
        kind: MerchantKind::Smithy,
        focus: &[],
        shelf: economy.stock(),
        carried: &carried,
        wallet: &wallet,
        market: &market,
        economy: &economy,
        items: &items,
    };
    let buy = rows(Tab::Buy, &stock);
    // The first axe is of no more use to who has it: it leaves the shelf.
    assert_eq!(buy.len(), market.offers().len() - 1);
    // A tool already owned can be bought again, and says how many are carried.
    let again = &buy[extra];
    assert_eq!(again.note, None);
    assert!(again.detail.contains("You have 1"), "{}", again.detail);
    assert!(!again.enabled, "broke: nothing can be bought");
    let other = &buy[(extra + 1) % buy.len()];
    assert!(!other.detail.contains("You have"));
    // Too poor for it: greyed out, with no words about why.
    assert_eq!(other.note, None);
    assert!(!other.enabled);
    // Each row shows the icon of the tool it sells, by tool id.
    for (row, offer) in buy.iter().zip(&offers) {
        assert_eq!(row.icon, offer.tool);
    }
}

#[test]
fn choosing_a_row_trades_and_says_so() {
    let (items, economy) = world();
    let market = market(&economy);
    let mut carried = iso::inventory::starting_load(6, &items);
    carried.inventory.add("wood", 5, &items);
    let mut wallet = Wallet::default();
    let stock = ShopStock {
        kind: MerchantKind::Market,
        focus: &[],
        shelf: economy.stock(),
        carried: &carried,
        wallet: &wallet,
        market: &market,
        economy: &economy,
        items: &items,
    };
    let sale = rows(Tab::Sell, &stock).remove(0);
    let said = trade(&sale, &mut carried, &mut wallet, &market, &economy, &items).unwrap();
    assert_eq!(said.text, "Sold Log");
    assert!(said.earned);
    assert_eq!(said.coins, sale.coins);
    assert_eq!(carried.inventory.count("wood"), 0);
    assert_eq!(wallet.coins(), sale.coins);
    // Selling the same row again finds nothing to sell.
    assert_eq!(
        trade(&sale, &mut carried, &mut wallet, &market, &economy, &items),
        Err("Nothing to sell".to_owned())
    );
    let offer = market.offers()[0].clone();
    let mut rich = Wallet::with(10_000);
    let pick = ShopRow {
        action: RowAction::Buy {
            tool: offer.tool.clone(),
        },
        icon: String::new(),
        name: offer.tool.clone(),
        detail: String::new(),
        needs: Vec::new(),
        coins: u64::from(offer.coins),
        enabled: true,
        note: None,
    };
    let said = trade(&pick, &mut carried, &mut rich, &market, &economy, &items).unwrap();
    assert!(said.text.starts_with("Bought "), "{}", said.text);
    assert!(!said.earned);
    assert_eq!(said.coins, u64::from(offer.coins));
    assert_eq!(rich.coins(), 10_000 - u64::from(offer.coins));
    // Buying it again is fine: there are two now.
    trade(&pick, &mut carried, &mut rich, &market, &economy, &items).unwrap();
    assert_eq!(carried.belt.count(&offer.tool), 2);
}

#[test]
fn a_market_sells_materials_and_a_smithy_sells_tools() {
    let (items, economy) = world();
    let market = market(&economy);
    let mut carried = iso::inventory::starting_load(6, &items);
    let mut wallet = Wallet::with(1000);
    let stock = |kind, carried, wallet| ShopStock {
        kind,
        focus: &[],
        shelf: economy.stock(),
        carried,
        wallet,
        market: &market,
        economy: &economy,
        items: &items,
    };
    let goods = rows(Tab::Buy, &stock(MerchantKind::Market, &carried, &wallet));
    assert_eq!(goods.len(), economy.stock().len());
    assert!(
        goods
            .iter()
            .all(|row| matches!(row.action, RowAction::BuyItem { .. }))
    );
    assert!(goods.iter().all(|row| items.item(&row.icon).is_some()));
    let tools = rows(Tab::Buy, &stock(MerchantKind::Smithy, &carried, &wallet));
    assert!(
        tools
            .iter()
            .all(|row| matches!(row.action, RowAction::Buy { .. }))
    );
    let wood = goods.iter().find(|row| row.icon == "wood").unwrap().clone();
    let said = trade(&wood, &mut carried, &mut wallet, &market, &economy, &items).unwrap();
    assert_eq!(said.text, "Bought Log");
    assert_eq!(carried.inventory.count("wood"), 1);
    assert_eq!(wallet.coins(), 1000 - wood.coins);
}

#[test]
fn a_tool_row_names_its_level_and_its_perk() {
    let (items, _) = world();
    let axe = items.tool("bone_axe").unwrap();
    assert_eq!(tool_detail(axe, 0), "Level 2 - Area strike");
    assert_eq!(tool_detail(axe, 2), "Level 2 - You have 2 - Area strike");
    let plain = items.tool("flint_axe").unwrap();
    assert_eq!(tool_detail(plain, 0), "Level 1");
}

#[test]
fn a_workshop_shelves_its_families_and_the_basics_and_upgrades_what_is_carried() {
    let (items, economy) = world();
    let market = market(&economy);
    let mut carried = iso::inventory::starting_load(6, &items);
    carried.belt.gain("flint_axe", &items);
    carried.belt.gain("fiber_net", &items);
    carried.inventory.add("bone", 3, &items);
    carried.inventory.add("wood", 4, &items);
    let wallet = Wallet::with(500);
    let sawmill = [iso::items::ToolKind::Axe];
    let stock = ShopStock {
        kind: MerchantKind::Smithy,
        focus: &sawmill,
        shelf: economy.stock(),
        carried: &carried,
        wallet: &wallet,
        market: &market,
        economy: &economy,
        items: &items,
    };
    for row in rows(Tab::Buy, &stock) {
        let tool = items.tool(&row.icon).unwrap();
        assert!(
            tool.kind == iso::items::ToolKind::Axe || economy.is_basic(&tool.id),
            "{}",
            tool.id
        );
    }
    let upgrades = rows(Tab::Upgrade, &stock);
    assert_eq!(upgrades.len(), 1, "the net is for the net loft");
    assert_eq!(upgrades[0].icon, "bone_axe");
    assert!(upgrades[0].enabled);
    let tally: Vec<String> = upgrades[0].needs.iter().map(Price::tally).collect();
    assert_eq!(tally, ["3/3", "4/4"]);
}

#[test]
fn choosing_an_upgrade_swaps_the_tool_and_says_so() {
    let (items, economy) = world();
    let market = market(&economy);
    let mut carried = iso::inventory::starting_load(6, &items);
    carried.belt.gain("flint_axe", &items);
    carried.inventory.add("bone", 3, &items);
    carried.inventory.add("wood", 4, &items);
    let mut wallet = Wallet::with(500);
    let row = ShopRow {
        action: RowAction::Upgrade {
            tool: "flint_axe".to_owned(),
        },
        icon: "bone_axe".to_owned(),
        name: String::new(),
        detail: String::new(),
        needs: Vec::new(),
        coins: 20,
        enabled: true,
        note: None,
    };
    let said = trade(&row, &mut carried, &mut wallet, &market, &economy, &items).unwrap();
    assert_eq!(said.text, "Upgraded to Bone axe");
    assert_eq!(said.coins, 20);
    assert_eq!(carried.belt.carried(), ["bone_axe"]);
    assert_eq!(
        trade(&row, &mut carried, &mut wallet, &market, &economy, &items),
        Err("No longer for sale".to_owned())
    );
}

#[test]
fn a_market_shows_only_its_own_shelf_and_still_buys_everything() {
    let (items, economy) = world();
    let market = market(&economy);
    let mut carried = iso::inventory::starting_load(6, &items);
    carried.inventory.add("stone", 4, &items);
    let wallet = Wallet::with(500);
    let shelf = economy.shelf("lumber_yard");
    let stock = ShopStock {
        kind: MerchantKind::Market,
        focus: &[],
        shelf,
        carried: &carried,
        wallet: &wallet,
        market: &market,
        economy: &economy,
        items: &items,
    };
    let sold: Vec<String> = rows(Tab::Buy, &stock)
        .into_iter()
        .map(|row| row.icon)
        .collect();
    assert_eq!(sold, shelf);
    assert!(sold.iter().any(|id| id == "plank"));
    assert_eq!(
        rows(Tab::Sell, &stock).len(),
        1,
        "stone sells at any market"
    );
}
