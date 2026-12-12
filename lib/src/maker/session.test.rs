use super::*;

#[test]
fn each_number_key_takes_its_tool_in_hand() {
    let keys = [
        (KeyCode::Key1, MakerTool::Raise),
        (KeyCode::Key2, MakerTool::Lower),
        (KeyCode::Key3, MakerTool::Surface),
        (KeyCode::Key4, MakerTool::Tint),
        (KeyCode::Key5, MakerTool::Top),
        (KeyCode::Key6, MakerTool::Place),
        (KeyCode::Key7, MakerTool::Erase),
    ];
    for (key, tool) in keys {
        assert_eq!(tool_for_key(|pressed| pressed == key), Some(tool));
    }
}

#[test]
fn a_key_that_is_not_a_tool_changes_nothing() {
    assert_eq!(tool_for_key(|pressed| pressed == KeyCode::Key8), None);
    assert_eq!(tool_for_key(|_| false), None);
}

#[test]
fn cycling_an_index_wraps_around_both_ways() {
    assert_eq!(cycled(0, 3, true), 1);
    assert_eq!(cycled(2, 3, true), 0);
    assert_eq!(cycled(0, 3, false), 2);
    assert_eq!(cycled(1, 3, false), 0);
}

#[test]
fn cycling_an_empty_choice_stays_where_it_is() {
    assert_eq!(cycled(0, 0, true), 0);
    assert_eq!(cycled(4, 0, false), 4);
}

#[test]
fn cycling_the_grass_top_walks_through_the_plain_block() {
    assert_eq!(cycled_top(None, 2, true), Some(0));
    assert_eq!(cycled_top(Some(0), 2, true), Some(1));
    assert_eq!(cycled_top(Some(1), 2, true), None);
    assert_eq!(cycled_top(None, 2, false), Some(1));
    assert_eq!(cycled_top(Some(0), 2, false), None);
}

#[test]
fn with_no_tops_the_grass_stays_plain() {
    assert_eq!(cycled_top(None, 0, true), None);
    assert_eq!(cycled_top(Some(0), 0, true), None);
}

#[test]
fn a_stroke_says_what_it_did_and_a_refused_one_says_why() {
    assert_eq!(note_for(MakerStroke::Terrain, MakerTool::Raise), "");
    assert_eq!(note_for(MakerStroke::Dressing, MakerTool::Tint), "");
    assert_eq!(note_for(MakerStroke::Entities, MakerTool::Place), "");
    assert_eq!(
        note_for(MakerStroke::Nothing, MakerTool::Place),
        "maker.note.no_room"
    );
    assert_eq!(note_for(MakerStroke::Nothing, MakerTool::Raise), "");
}

fn catalog() -> iso::entities::EntityCatalog {
    let content = include_str!("../../data/entities.json");
    serde_json::from_str(content).expect("the committed catalog parses")
}

#[test]
fn the_editor_opens_with_everything_put_away_and_no_tool_taken() {
    let session = MakerSession::new(ChunkCoord { cx: 0, cy: 0 });
    assert!(!session.menu.open);
    assert!(!session.armed);
    assert!(!session.typing());
    assert!(session.laid.widgets.is_empty());
}

#[test]
fn taking_a_tool_arms_the_editor_and_the_placing_tool_opens_the_picker() {
    let mut session = MakerSession::new(ChunkCoord { cx: 0, cy: 0 });
    session.take_tool(MakerTool::Raise);
    assert!(session.armed && !session.menu.open);
    session.take_tool(MakerTool::Place);
    assert!(session.menu.open);
    assert_eq!(session.menu.view, View::Picker);
    session.menu.typing = true;
    session.take_tool(MakerTool::Erase);
    assert_eq!(session.menu.view, View::Tab);
    assert!(!session.menu.typing);
}

#[test]
fn a_note_goes_away_after_a_while() {
    let mut session = MakerSession::new(ChunkCoord { cx: 0, cy: 0 });
    session.say("maker.note.no_room");
    assert_eq!(session.note, "maker.note.no_room");
    assert!(session.note_left > 0.0);
    session.say("");
    assert_eq!(session.note_left, 0.0);
}

#[test]
fn a_scene_opens_the_session_on_the_menu_and_tool_it_names() {
    let catalog = catalog();
    let scene = iso::testbed::SceneMaker {
        menu: iso::testbed::SceneMakerMenu::Picker,
        tool: Some("place".to_owned()),
        blueprint: Some("rock_small".to_owned()),
        search: "rock".to_owned(),
        category: Some(3),
        page: 1,
        typing: true,
        overlay: false,
    };
    let session = MakerSession::new(ChunkCoord { cx: 0, cy: 0 }).opened_by(&scene, &catalog);
    assert!(session.armed && session.menu.open && session.menu.typing);
    assert_eq!(session.menu.view, View::Picker);
    assert_eq!(session.brush.tool, MakerTool::Place);
    assert_eq!(catalog.entities[session.brush.blueprint].id, "rock_small");
    assert_eq!(
        (
            session.menu.search.as_str(),
            session.menu.category,
            session.menu.page
        ),
        ("rock", Some(3), 1)
    );
}

#[test]
fn a_scene_without_a_tool_leaves_the_editor_unarmed() {
    let scene = iso::testbed::SceneMaker {
        menu: iso::testbed::SceneMakerMenu::Settings,
        ..iso::testbed::SceneMaker::default()
    };
    let session = MakerSession::new(ChunkCoord { cx: 0, cy: 0 }).opened_by(&scene, &catalog());
    assert!(!session.armed);
    assert_eq!(session.menu.tab, Tab::Settings);
}

#[test]
fn a_press_on_the_menu_is_told_apart_from_a_press_on_the_world() {
    use crate::maker::menu::{Action, Look, Widget};
    let widget = Widget {
        rect: Rect::new(10.0, 10.0, 50.0, 50.0),
        look: Look::Chip,
        label: String::new(),
        action: Action::Close,
        on: false,
        sprite: None,
    };
    let widgets = [widget];
    assert!(press_lands_on_menu(&widgets, &[(20.0, 20.0)]));
    assert!(press_lands_on_menu(
        &widgets,
        &[(500.0, 500.0), (59.0, 59.0)]
    ));
    assert!(!press_lands_on_menu(&widgets, &[(500.0, 500.0)]));
    assert!(!press_lands_on_menu(&widgets, &[]));
}

#[test]
fn a_started_world_takes_the_seed_in_the_field_or_a_random_one() {
    let mut session = MakerSession::new(ChunkCoord { cx: 0, cy: 0 });
    session.menu.seed = "777".to_owned();
    assert_eq!(session.start_seed(), 777);
    session.menu.seed.clear();
    let _ = session.start_seed();
}

#[test]
fn a_press_the_menu_took_is_still_the_menus_after_it_closed() {
    let mut session = MakerSession::new(ChunkCoord { cx: 0, cy: 0 });
    assert!(!session.covers(5.0, 5.0));
    session.eaten.push((5.0, 5.0));
    assert!(session.covers(5.0, 5.0));
    assert!(!session.covers(6.0, 5.0));
}

#[test]
fn the_editor_menu_is_open_only_while_its_panel_is() {
    let mut session = MakerSession::new(ChunkCoord { cx: 0, cy: 0 });
    assert!(!session.menu_open());
    session.menu.open = true;
    assert!(session.menu_open());
    session.menu.close();
    assert!(!session.menu_open());
}
