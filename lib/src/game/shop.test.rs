//! Tests for how scripted trade steps become shop commands.

use super::*;

#[test]
fn every_scripted_step_maps_to_its_command() {
    assert!(matches!(scripted(SceneTrade::Open), Command::Open));
    assert!(matches!(
        scripted(SceneTrade::Close),
        Command::Key(ShopKey::Close)
    ));
    assert!(matches!(
        scripted(SceneTrade::Up),
        Command::Key(ShopKey::Up)
    ));
    assert!(matches!(
        scripted(SceneTrade::Down),
        Command::Key(ShopKey::Down)
    ));
    assert!(matches!(
        scripted(SceneTrade::Confirm),
        Command::Key(ShopKey::Confirm)
    ));
    assert!(matches!(
        scripted(SceneTrade::Sell),
        Command::Key(ShopKey::Tab(Tab::Sell))
    ));
    assert!(matches!(
        scripted(SceneTrade::Buy),
        Command::Key(ShopKey::Tab(Tab::Buy))
    ));
}

#[test]
fn a_closed_shop_ignores_the_keyboard() {
    assert!(keyboard(false).is_empty());
}

fn world() -> (ItemCatalog, EconomyCatalog) {
    let entities: iso::entities::EntityCatalog =
        serde_json::from_str(include_str!("../../data/entities.json")).unwrap();
    let items = iso::items::parse_items(include_str!("../../data/items.json"), &entities).unwrap();
    let economy =
        iso::economy::parse_economy(include_str!("../../data/economy.json"), &items, &entities)
            .unwrap();
    (items, economy)
}

fn row(enabled: bool, note: Option<&'static str>) -> ShopRow {
    ShopRow {
        action: RowAction::Sell {
            item: "wood".to_owned(),
        },
        icon: "wood".to_owned(),
        name: "Log".to_owned(),
        detail: String::new(),
        coins: 3,
        enabled,
        note: note.map(str::to_owned),
    }
}

#[test]
fn a_press_on_a_tab_switches_and_a_second_press_on_a_row_trades_it() {
    assert_eq!(click_for(Hit::Tab(Tab::Sell), 0), Click::Switch(Tab::Sell));
    assert_eq!(click_for(Hit::Row(2), 2), Click::Trade(2));
    assert_eq!(click_for(Hit::Row(3), 2), Click::Pick(3));
    assert_eq!(click_for(Hit::Close, 0), Click::Close);
    assert_eq!(click_for(Hit::Outside, 0), Click::Close);
    assert_eq!(click_for(Hit::Panel, 0), Click::Nothing);
}

#[test]
fn a_market_opens_on_sell_only_when_something_carried_sells() {
    let (items, economy) = world();
    let market = Market::open(&economy, 11, 0);
    let mut carried = Carried::starting(6, &items);
    fn parts<'a>(
        c: &'a Carried,
        m: &'a Market,
        e: &'a EconomyCatalog,
        i: &'a ItemCatalog,
    ) -> (&'a Carried, &'a Market, &'a EconomyCatalog, &'a ItemCatalog) {
        (c, m, e, i)
    }
    assert_eq!(
        opening_tab(
            MerchantKind::Market,
            parts(&carried, &market, &economy, &items)
        ),
        Tab::Buy
    );
    carried.inventory.add("wood", 2, &items);
    assert_eq!(
        opening_tab(
            MerchantKind::Market,
            parts(&carried, &market, &economy, &items)
        ),
        Tab::Sell
    );
    assert_eq!(
        opening_tab(
            MerchantKind::Smithy,
            parts(&carried, &market, &economy, &items)
        ),
        Tab::Buy,
        "a smithy opens on its shelf whatever is carried"
    );
}

#[test]
fn a_trade_says_what_it_did_and_a_refusal_warns() {
    let icon = || ToastIcon::Item("wood".to_owned());
    let sold = trade_toast(
        &row(true, None),
        Ok(Traded {
            text: "Sold Log".to_owned(),
            coins: 3,
            earned: true,
        }),
    );
    assert_eq!(sold, Toast::new(icon(), "Sold Log").with_coins(3, true));
    let refused = trade_toast(&row(true, None), Err("Nothing to sell".to_owned()));
    assert_eq!(refused, Toast::new(icon(), "Nothing to sell").warning());
}

#[test]
fn a_greyed_row_only_speaks_when_it_has_a_note() {
    assert!(greyed_toast(&row(false, None)).is_none());
    let icon = ToastIcon::Item("wood".to_owned());
    assert_eq!(
        greyed_toast(&row(false, Some("Too expensive"))),
        Some(Toast::new(icon, "Too expensive").warning())
    );
}

#[test]
fn the_wallet_hides_under_the_backpack_and_the_shop() {
    assert!(shows_wallet(6, false, false));
    assert!(!shows_wallet(6, false, true));
    assert!(!shows_wallet(0, false, false));
    assert!(!shows_wallet(6, true, false));
}
