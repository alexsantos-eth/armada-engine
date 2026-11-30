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
