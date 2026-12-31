#[test]
fn the_ship_levels_ask_for_nothing_that_cannot_be_had_today() {
    let json: serde_json::Value =
        serde_json::from_str(include_str!("../../data/combat.json")).unwrap();
    let structures = json["structures"].as_array().unwrap();
    let ship = structures.iter().find(|one| one["id"] == "ship").unwrap();
    for level in ship["levels"].as_array().unwrap() {
        for cost in level["cost"].as_array().unwrap() {
            let item = cost["item"].as_str().unwrap();
            assert!(!["aileron", "thruster"].contains(&item), "{item}");
        }
    }
}
