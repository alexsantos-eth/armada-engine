use super::*;
use crate::combat::parse_combat;
use crate::economy::parse_economy;
use crate::items::parse_items;

const CONTENT: &str = include_str!("../../../../data/building.json");
/// What nobody builds: who walks, the player's own ship, what makes ore from nothing and the flies.
const NEVER_BUILT: [&str; 11] = [
    "crab",
    "rabbit",
    "chicken",
    "hen",
    "deer",
    "crashed_ship",
    "ore_vein",
    "ore_vein_amber",
    "fly_swarm",
    "fly_swarm_bones",
    "fly_swarm_sand",
];

pub(crate) fn world_entities() -> EntityCatalog {
    serde_json::from_str(include_str!("../../../../data/entities.json")).unwrap()
}

pub(crate) fn world_items() -> ItemCatalog {
    parse_items(
        include_str!("../../../../data/items.json"),
        &world_entities(),
    )
    .unwrap()
}

pub(crate) fn content() -> BuildingCatalog {
    parse_building(CONTENT, &world_items(), &world_entities()).unwrap()
}

fn broken(from: &str, to: &str) -> BuildingError {
    assert!(CONTENT.contains(from), "the content says {from}");
    let json = CONTENT.replacen(from, to, 1);
    parse_building(&json, &world_items(), &world_entities()).unwrap_err()
}

#[test]
fn everything_the_editor_places_can_be_built() {
    let combat = parse_combat(
        include_str!("../../../../data/combat.json"),
        &world_items(),
        &world_entities(),
    )
    .unwrap();
    let catalog = content();
    let listed: HashSet<&String> = catalog
        .groups()
        .iter()
        .flat_map(|group| &group.entries)
        .filter_map(|entry| match &entry.raises {
            Raised::Looks(looks) => Some(looks),
            Raised::Surface(_) | Raised::Tool(_) => None,
        })
        .flatten()
        .collect();
    for entity in &world_entities().entities {
        let defence = combat.of_blueprint(&entity.id).is_some();
        let never = NEVER_BUILT.contains(&entity.id.as_str());
        assert_ne!(
            listed.contains(&entity.id),
            defence || never,
            "{} is built one way or never",
            entity.id
        );
    }
}

#[test]
fn building_something_to_gather_it_never_pays() {
    let (items, entities) = (world_items(), world_entities());
    let economy = parse_economy(
        include_str!("../../../../data/economy.json"),
        &items,
        &entities,
    )
    .unwrap();
    let worth = |item: &str| economy.base_price(item).unwrap_or(0);
    for entry in content().groups().iter().flat_map(|group| &group.entries) {
        let price: u64 = entry
            .cost
            .iter()
            .map(|cost| u64::from(cost.amount) * u64::from(worth(&cost.item)))
            .sum();
        for look in (0..entry.raises.looks()).filter_map(|look| entry.raises.look(look)) {
            let given: u64 = items.harvest_rule(look).map_or(0, |rule| {
                rule.yields
                    .iter()
                    .map(|gained| 2 * u64::from(gained.amount) * u64::from(worth(&gained.item)))
                    .sum()
            });
            assert!(given <= price, "{look}: {given} against {price}");
        }
    }
}

#[test]
fn destroying_gives_most_back() {
    let mut items = world_items();
    let catalog = content();
    teach_dismantling(&catalog, &mut items);
    let rule = items.harvest_rule("smithy").unwrap();
    assert!(rule.built);
    let (_, smithy) = catalog.entry("smithy").unwrap();
    for (cost, gained) in smithy.cost.iter().zip(&rule.yields) {
        assert_eq!(cost.item, gained.item);
        assert!(gained.amount < cost.amount && gained.amount * 2 > cost.amount);
    }
    let tree = items.harvest_rule("tree").unwrap();
    assert!(!tree.built, "a tree is still chopped");
}

#[test]
fn content_that_makes_no_sense_is_turned_down() {
    assert!(matches!(
        parse_building("{", &world_items(), &world_entities()),
        Err(BuildingError::Json(_))
    ));
    assert_eq!(
        broken("\"schemaVersion\": 1", "\"schemaVersion\": 7"),
        BuildingError::Schema(7)
    );
    assert_eq!(
        broken("\"surface\": \"path\", ", ""),
        BuildingError::Shape("road".into())
    );
    assert_eq!(
        broken("\"id\": \"lawn\"", "\"id\": \"road\""),
        BuildingError::Repeated("road".into())
    );
    assert_eq!(
        broken("\"stone\", \"amount\": 2", "\"stone\", \"amount\": 0"),
        BuildingError::Price("road".into())
    );
    assert_eq!(
        broken("\"item\": \"stone\"", "\"item\": \"cheese\""),
        BuildingError::UnknownItem("cheese".into())
    );
    assert_eq!(
        broken("\"tree_12\"", "\"tree_99\""),
        BuildingError::UnknownBlueprint("tree_99".into())
    );
    assert_eq!(
        broken("\"tree_12\"", "\"tree_13\""),
        BuildingError::Repeated("tree_13".into())
    );
    assert_eq!(
        broken("\"needs\": \"smithy\"", "\"needs\": \"castle\""),
        BuildingError::UnknownBlueprint("castle".into())
    );
    let said = BuildingError::Price("road".into()).to_string();
    assert!(said.contains("road"));
}

#[test]
fn a_tool_entry_names_a_tool_of_the_game_and_nothing_else() {
    let tool = |json: &str| parse_building(json, &world_items(), &world_entities());
    let entry = |extra: &str| {
        format!(
            r#"{{"schemaVersion":1,"groups":[{{"id":"g","entries":[{{"id":"a",{extra},"cost":[{{"item":"wood","amount":1}}]}}]}}]}}"#
        )
    };
    assert!(tool(&entry(r#""tool":"compass""#)).is_ok());
    assert_eq!(
        tool(&entry(r#""tool":"nothing""#)),
        Err(BuildingError::UnknownItem("nothing".into()))
    );
    assert_eq!(
        tool(&entry(r#""tool":"compass","surface":"grass""#)),
        Err(BuildingError::Shape("a".into()))
    );
}

#[test]
fn the_compass_and_the_clock_are_built_from_the_first_shelf() {
    let catalog = content();
    for id in ["compass", "clock"] {
        let (_, entry) = catalog.entry(id).unwrap();
        assert_eq!(entry.raises, Raised::Tool(id.to_owned()));
    }
}
