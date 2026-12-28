use super::*;

fn yields(item: &str, amount: u32) -> HarvestYield {
    HarvestYield {
        item: item.to_owned(),
        amount,
    }
}

#[test]
fn a_press_picks_a_card_and_one_outside_closes() {
    let layout = ShipLayout::new(390.0, 844.0);
    let middle = |rect: Rect| rect.center();
    let scrap = middle(layout.menu.cards[SCRAP]);
    assert_eq!(layout.press_at(scrap.x, scrap.y), Some(ShipPress::Scrap));
    let mend = middle(layout.menu.cards[1]);
    assert_eq!(layout.press_at(mend.x, mend.y), Some(ShipPress::Mend));
    let close = middle(layout.close);
    assert_eq!(layout.press_at(close.x, close.y), Some(ShipPress::Close));
    assert_eq!(layout.press_at(2.0, 2.0), Some(ShipPress::Close));
    let title = layout.menu.title;
    assert_eq!(layout.press_at(title.x + 4.0, title.y + 4.0), None);
}

#[test]
fn the_same_items_are_given_together() {
    let given = gathered(
        vec![yields("aileron", 2), yields("thruster", 2)],
        &[yields("aileron", 1), yields("wood", 9)],
    );
    let all = [
        yields("aileron", 3),
        yields("thruster", 2),
        yields("wood", 9),
    ];
    assert_eq!(given, all);
}

#[test]
fn the_card_that_scraps_asks_to_be_sure() {
    let first = scrap_card(&[yields("aileron", 2)], false);
    let second = scrap_card(&[yields("aileron", 2)], true);
    assert_ne!(first.name, second.name);
    assert!(first.ready && first.prices[0].covered);
}

#[test]
fn the_card_that_mends_is_ready_only_when_paid_for() {
    let price = |covered| Price {
        item: "aileron".to_owned(),
        amount: 1,
        covered,
    };
    assert!(mend_card(0, Some(vec![price(true)])).ready);
    assert!(!mend_card(1, Some(vec![price(true), price(false)])).ready);
    let top = mend_card(3, None);
    assert!(!top.ready && top.prices.is_empty());
}

#[test]
fn every_level_of_the_ship_has_its_words_and_its_face() {
    let catalog = crate::combat::catalog_of_the_game();
    for level in 1..=SHIP_FACES.len() as u8 {
        let blueprint = &catalog.level(StructureKind::Ship, level).unwrap().blueprint;
        assert!(SHIP_FACES[usize::from(level) - 1].contains(blueprint.as_str()));
        let key = format!("ship.mend_{level}");
        assert_ne!(iso::i18n::tr(&key), key);
    }
    assert!(catalog.level(StructureKind::Ship, 4).is_none());
}

#[test]
fn the_keyboard_opens_on_the_card_that_breaks_nothing() {
    assert_eq!(press_of(ShipMenu::opened().keys.cursor), ShipPress::Mend);
}
