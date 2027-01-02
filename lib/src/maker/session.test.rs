use super::*;

#[test]
fn each_number_key_takes_its_tool_in_hand() {
    let keys = [
        (Control::Tool(0), MakerTool::Raise),
        (Control::Tool(1), MakerTool::Lower),
        (Control::Tool(2), MakerTool::Surface),
        (Control::Tool(3), MakerTool::Tint),
        (Control::Tool(4), MakerTool::Top),
        (Control::Tool(5), MakerTool::Place),
        (Control::Tool(6), MakerTool::Erase),
    ];
    for (key, tool) in keys {
        assert_eq!(tool_for_key(|pressed| pressed == key), Some(tool));
    }
}

#[test]
fn a_key_that_is_not_a_tool_changes_nothing() {
    assert_eq!(tool_for_key(|pressed| pressed == Control::Tool(7)), None);
    assert_eq!(tool_for_key(|_| false), None);
}

#[test]
fn an_entity_is_held_only_with_the_placing_tool_in_hand() {
    let catalog = catalog();
    let mut session = fresh();
    let mut manager = world();
    let mut dressing = iso::maker::Dressing::default();
    let mut edited = EditedWorld {
        manager: &mut manager,
        dressing: &mut dressing,
    };
    assert_eq!(session.held_blueprint(&catalog), None);
    let hall = catalog
        .entities
        .iter()
        .position(|blueprint| blueprint.id == "mead_hall_x")
        .expect("the hall is in the catalog");
    session.menu.open_picker();
    pressing(&mut session, Action::Blueprint(hall));
    assert!(!session.menu.open, "choosing one leaves the world in sight");
    let held = |session: &MakerSession| session.held_blueprint(&catalog);
    assert_eq!(held(&session).as_deref(), Some("mead_hall_x"));
    assert!(session.turn(&mut edited));
    assert_eq!(held(&session).as_deref(), Some("mead_hall_y"));
    session.put_down();
    assert_eq!(held(&session), None);
    session.take_tool(MakerTool::Raise);
    assert_eq!(held(&session), None);
}

#[test]
fn a_finger_walks_while_an_entity_is_being_placed() {
    let mut session = fresh();
    session.editor.brush.tool = MakerTool::Place;
    session.editor.armed = true;
    assert!(session.touch_blocks(true).is_empty());
}

#[test]
fn an_entity_with_no_room_says_so() {
    let mut session = fresh();
    session.refuse_place();
    assert_eq!(session.note, "maker.note.no_room");
}

fn catalog() -> iso::entities::EntityCatalog {
    let content = include_str!("../../data/entities.json");
    serde_json::from_str(content).expect("the committed catalog parses")
}

#[test]
fn the_editor_opens_with_everything_put_away_and_no_tool_taken() {
    let session = MakerSession::new(ChunkCoord { cx: 0, cy: 0 });
    assert!(!session.menu.open);
    assert!(!session.editor.armed);
    assert!(!session.typing());
    assert!(session.laid.widgets.is_empty());
}

#[test]
fn taking_a_tool_arms_the_editor_and_the_placing_tool_opens_the_picker() {
    let mut session = MakerSession::new(ChunkCoord { cx: 0, cy: 0 });
    session.take_tool(MakerTool::Raise);
    assert!(session.editor.armed && !session.menu.open);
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
    assert!(session.editor.armed && session.menu.open && session.menu.typing);
    assert_eq!(session.menu.view, View::Picker);
    assert_eq!(session.editor.brush.tool, MakerTool::Place);
    assert_eq!(
        catalog.entities[session.editor.brush.blueprint].id,
        "rock_small"
    );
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
    assert!(!session.editor.armed);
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

fn world() -> ChunkManager {
    use iso::terrain::{TerrainConfig, terrain_generator};
    let generator =
        terrain_generator(TerrainConfig::default()).expect("the default terrain is valid");
    ChunkManager::new(generator, catalog())
}

fn pressing(session: &mut MakerSession, action: Action) -> MakerOutcome {
    let mut manager = world();
    let (mut look, _) = TerrainLook::new(1, |_| None, None);
    let mut world = EditedWorld {
        manager: &mut manager,
        dressing: look.dressing_mut(),
    };
    let mut outcome = MakerOutcome::default();
    session.press(action, &mut world, &mut outcome);
    outcome
}

fn fresh() -> MakerSession {
    MakerSession::new(ChunkCoord { cx: 0, cy: 0 })
}

#[test]
fn the_gear_and_the_close_button_open_and_put_away_the_menu() {
    let mut session = fresh();
    pressing(&mut session, Action::Open);
    assert!(session.menu.open);
    session.menu.typing = true;
    pressing(&mut session, Action::Close);
    assert!(!session.menu.open && !session.menu.typing);
}

#[test]
fn tabs_and_back_move_between_the_menu_pages() {
    let mut session = fresh();
    pressing(&mut session, Action::Tab(Tab::World));
    assert_eq!(
        (session.menu.tab, session.menu.view),
        (Tab::World, View::Tab)
    );
    session.menu.open_picker();
    pressing(&mut session, Action::Back);
    assert_eq!(
        (session.menu.tab, session.menu.view),
        (Tab::Tools, View::Tab)
    );
}

#[test]
fn the_raids_tab_keeps_a_raid_and_calling_it_asks_the_game_and_puts_the_menu_away() {
    use iso::combat::RaiderKind;
    let mut session = fresh();
    pressing(&mut session, Action::Open);
    pressing(&mut session, Action::Tab(Tab::Raids));
    pressing(&mut session, Action::RaidWave(3));
    pressing(&mut session, Action::RaidCrowd(-2));
    pressing(&mut session, Action::RaidKind(RaiderKind::Brute));
    let muster = session.menu.muster;
    assert_eq!(muster.wave, 4);
    assert!(!muster.allows(RaiderKind::Brute));
    assert_eq!(muster.crowd, Some(iso::combat::crowd_of(4, false) - 2));
    let stop = pressing(&mut session, Action::RaidStop);
    assert_eq!(stop.raid, Some(RaidCall::Stop));
    assert!(session.menu.open);
    let call = pressing(&mut session, Action::RaidCall);
    assert_eq!(call.raid, Some(RaidCall::Call(muster)));
    assert!(!session.menu.open);
}

#[test]
fn choosing_a_brush_arms_the_editor() {
    let mut session = fresh();
    pressing(&mut session, Action::Surface(TerrainMaterial::Sand));
    assert_eq!(session.editor.brush.surface, TerrainMaterial::Sand);
    assert_eq!(session.editor.brush.tool, MakerTool::Surface);
    assert!(session.editor.armed);
    pressing(&mut session, Action::Tint(3));
    pressing(&mut session, Action::Top(Some(2)));
    assert_eq!(
        (session.editor.brush.tint, session.editor.brush.top),
        (3, Some(2))
    );
    pressing(&mut session, Action::Tool(MakerTool::Raise));
    assert_eq!(session.editor.brush.tool, MakerTool::Raise);
}

#[test]
fn the_placing_tool_pressed_with_the_menu_shut_opens_the_picker() {
    let mut session = fresh();
    pressing(&mut session, Action::Tool(MakerTool::Place));
    assert!(session.menu.open && session.editor.armed);
    assert_eq!(session.menu.view, View::Picker);
}

#[test]
fn the_picker_filters_by_category_and_cycles_through_them() {
    let mut session = fresh();
    session.menu.page = 4;
    pressing(&mut session, Action::Category(Some(2)));
    assert_eq!((session.menu.category, session.menu.page), (Some(2), 0));
    session.menu.category = None;
    pressing(&mut session, Action::NextCategory);
    assert_eq!(session.menu.category, Some(0));
    session.menu.category = Some(iso::maker::ENTITY_CATEGORIES.len() - 1);
    pressing(&mut session, Action::NextCategory);
    assert_eq!(
        session.menu.category, None,
        "after the last, all of them again"
    );
}

#[test]
fn pages_stay_inside_the_picker() {
    let mut session = fresh();
    session.laid.pages = 3;
    pressing(&mut session, Action::Page(5));
    assert_eq!(session.menu.page, 2);
    pressing(&mut session, Action::Page(-9));
    assert_eq!(session.menu.page, 0);
}

#[test]
fn the_search_and_seed_fields_take_the_keys_they_are_focused_for() {
    let mut session = fresh();
    pressing(&mut session, Action::Focus);
    assert!(session.menu.typing && !session.menu.on_seed);
    pressing(&mut session, Action::Type('r'));
    pressing(&mut session, Action::Type('x'));
    pressing(&mut session, Action::Backspace);
    assert_eq!(session.menu.search, "r");
    session.menu.page = 2;
    pressing(&mut session, Action::ClearSearch);
    assert_eq!((session.menu.search.as_str(), session.menu.page), ("", 0));
    pressing(&mut session, Action::FocusSeed);
    assert!(session.menu.typing && session.menu.on_seed);
    session.menu.seed = "42".to_owned();
    pressing(&mut session, Action::ClearSearch);
    assert!(session.menu.seed.is_empty());
    pressing(&mut session, Action::DoneTyping);
    assert!(!session.menu.typing && !session.menu.on_seed);
}

#[test]
fn starting_or_editing_a_world_carries_the_seed_out() {
    let mut session = fresh();
    session.menu.seed = "99".to_owned();
    let play = pressing(&mut session, Action::StartWorld);
    assert_eq!(
        play.start,
        Some(WorldStart {
            seed: 99,
            edit: false
        })
    );
    let edit = pressing(&mut session, Action::EditWorld);
    assert_eq!(
        edit.start,
        Some(WorldStart {
            seed: 99,
            edit: true
        })
    );
}

#[test]
fn a_random_seed_fills_the_field_with_a_number() {
    let mut session = fresh();
    pressing(&mut session, Action::RandomSeed);
    assert!(session.menu.seed.parse::<u64>().is_ok());
}

#[test]
fn the_settings_buttons_are_handed_to_the_game_and_finger_painting_toggles() {
    let mut session = fresh();
    let outcome = pressing(&mut session, Action::Jetpack);
    assert_eq!(outcome.changes, vec![Change::Jetpack]);
    assert_eq!(
        pressing(&mut session, Action::Terrain).changes,
        vec![Change::Terrain]
    );
    assert_eq!(
        pressing(&mut session, Action::Overlay).changes,
        vec![Change::Overlay]
    );
    assert_eq!(
        pressing(&mut session, Action::Phase(None)).changes,
        vec![Change::Phase(None)]
    );
    let before = session.finger_paints;
    pressing(&mut session, Action::FingerPaints);
    assert_eq!(session.finger_paints, !before);
    assert!(pressing(&mut session, Action::Nothing).changes.is_empty());
}

#[test]
fn undoing_with_nothing_done_says_so_and_asks_for_no_rebake() {
    let mut session = fresh();
    let outcome = pressing(&mut session, Action::Undo);
    assert!(outcome.rebake.is_empty());
    assert_eq!(session.note, "maker.note.nothing_to_undo");
}
