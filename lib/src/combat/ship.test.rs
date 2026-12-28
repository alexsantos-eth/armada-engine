use super::*;

fn yields(item: &str, amount: u32) -> HarvestYield {
    HarvestYield {
        item: item.to_owned(),
        amount,
    }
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
