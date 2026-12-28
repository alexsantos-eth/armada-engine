//! Tests for the next goal: the cheapest tool still missing, priced on the planet.

use super::*;
use crate::economy::catalog::tests::{economy, items};

#[test]
fn the_goal_is_the_cheapest_tool_not_carried_yet() {
    let (economy, items) = (economy(), items());
    let market = Market::open(&economy, 7, 0);
    let mut carried = Carried::starting(4, &items);
    let goal = next_goal(&economy, &market, &carried).unwrap();
    assert_eq!(goal.tool, "copper_pickaxe");
    assert_eq!(
        Some(goal.coins),
        market.good_price(&economy, "copper_pickaxe")
    );
    assert!(carried.toolbelt.give("copper_pickaxe", &items));
    assert_eq!(next_goal(&economy, &market, &carried), None);
}

#[test]
fn the_share_fills_up_to_one_and_stops() {
    let goal = Goal {
        tool: "copper_pickaxe".into(),
        coins: 100,
    };
    assert_eq!(goal.share(0), 0.0);
    assert_eq!(goal.share(25), 0.25);
    assert_eq!(goal.share(500), 1.0);
}
