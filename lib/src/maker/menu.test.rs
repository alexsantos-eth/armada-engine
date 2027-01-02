use super::*;
use iso::entities::{EntityAsset, EntityBlueprint, EntityPlacement, EntityShape};
use iso::maker::MAKER_BRUSH;

fn blueprint(id: &str, folder: &str) -> EntityBlueprint {
    EntityBlueprint {
        npc: None,
        id: id.to_owned(),
        asset: EntityAsset {
            sprite: format!("/assets/{folder}/{id}.png"),
            reflection: None,
            color_replacements: None,
            sway: None,
            contact_shadow: None,
            draw_under_player: false,
            fire: false,
            effect: None,
            light: None,
        },
        shape: EntityShape {
            whole_collision: false,
            arms: Vec::new(),
            height: 2,
            length: 1,
            width: 1,
            axis: Default::default(),
            collision: vec![1.0],
        },
        placement: EntityPlacement {
            surfaces: vec![],
            additional_surfaces: vec![],
            road_access: false,
            excluded_surfaces: vec![],
            by_hand: false,
        },
    }
}

/// Forty trees and twenty houses: more than one page of any size.
fn catalog() -> EntityCatalog {
    let mut entities = Vec::new();
    for number in 0..40 {
        entities.push(blueprint(&format!("tree_{number}"), "tree"));
    }
    for number in 0..20 {
        entities.push(blueprint(&format!("house_{number}"), "house"));
    }
    EntityCatalog {
        schema_version: 1,
        entities,
    }
}

const SETTINGS: Settings = Settings {
    phase: None,
    jetpack: false,
    terrain: true,
    overlay: false,
    finger_paints: true,
};

fn laid(menu: &Menu, brush: &MakerBrush, touch: bool, armed: bool, screen: (f32, f32)) -> Laid {
    let catalog = catalog();
    let content = Content {
        brush,
        catalog: &catalog,
        counts: Counts { tints: 5, tops: 4 },
        settings: SETTINGS,
        touch,
        armed,
        backpack: false,
        raiding: false,
        night: false,
    };
    lay_out(menu, &content, screen)
}

/// The windows the editor has to fit: a phone upright and on its side, a tablet, a laptop.
const SCREENS: [(f32, f32); 5] = [
    (360.0, 640.0),
    (390.0, 844.0),
    (844.0, 390.0),
    (1024.0, 768.0),
    (1440.0, 900.0),
];

/// Every view the open menu can be in.
fn views() -> Vec<Menu> {
    let open = Menu {
        open: true,
        ..Menu::default()
    };
    vec![
        open.clone(),
        Menu {
            tab: Tab::Settings,
            ..open.clone()
        },
        Menu {
            view: View::Picker,
            ..open.clone()
        },
        Menu {
            view: View::Picker,
            typing: true,
            search: "tre".to_owned(),
            ..open.clone()
        },
        Menu {
            tab: Tab::World,
            ..open.clone()
        },
        Menu {
            tab: Tab::World,
            typing: true,
            on_seed: true,
            seed: "42".to_owned(),
            ..open.clone()
        },
        Menu {
            tab: Tab::Raids,
            ..open
        },
    ]
}

fn brush_with(tool: MakerTool) -> MakerBrush {
    MakerBrush {
        tool,
        ..MAKER_BRUSH
    }
}

fn acts(widget: &Widget) -> bool {
    widget.action != Action::Nothing
}

#[test]
fn a_closed_editor_shows_only_the_gear_in_the_top_right_corner() {
    for screen in SCREENS {
        let laid = laid(&Menu::default(), &MAKER_BRUSH, false, false, screen);
        assert_eq!(laid.widgets.len(), 1);
        let gear = &laid.widgets[0];
        assert_eq!((gear.look, gear.action), (Look::Gear, Action::Open));
        assert!(gear.rect.w >= 44.0 && gear.rect.h >= 44.0);
        assert!(gear.rect.x + gear.rect.w <= screen.0);
        assert!(gear.rect.y >= 0.0 && gear.rect.x > screen.0 / 2.0);
    }
}

#[test]
fn once_a_tool_is_in_hand_the_closed_editor_adds_a_quick_bar() {
    let laid = laid(
        &Menu::default(),
        &brush_with(MakerTool::Raise),
        false,
        true,
        (390.0, 844.0),
    );
    let actions: Vec<Action> = laid.widgets.iter().map(|widget| widget.action).collect();
    assert_eq!(actions, vec![Action::Open, Action::Open, Action::Undo]);
    let placing = laid_for(MakerTool::Place);
    let actions: Vec<Action> = placing.widgets.iter().map(|widget| widget.action).collect();
    assert!(actions.contains(&Action::Undo));
    assert!(
        !actions.contains(&Action::Turn),
        "the button beside the ghost turns it"
    );
    assert!(placing.widgets.iter().any(|widget| widget.sprite.is_some()));
}

fn laid_for(tool: MakerTool) -> Laid {
    laid(
        &Menu::default(),
        &brush_with(tool),
        false,
        true,
        (390.0, 844.0),
    )
}

#[test]
fn the_quick_bar_never_runs_under_the_gear() {
    for screen in SCREENS {
        let laid = laid(
            &Menu::default(),
            &brush_with(MakerTool::Place),
            true,
            true,
            screen,
        );
        let gear = laid.widgets[0].rect;
        for widget in &laid.widgets[1..] {
            assert!(
                !widget.rect.overlaps(&gear),
                "{:?} on {screen:?}",
                widget.action
            );
            assert!(widget.rect.x >= 0.0 && widget.rect.x + widget.rect.w <= screen.0);
        }
    }
}

#[test]
fn every_piece_of_every_view_fits_on_every_screen() {
    for screen in SCREENS {
        for touch in [false, true] {
            for menu in views() {
                for tool in MakerTool::ALL {
                    let laid = laid(&menu, &brush_with(tool), touch, true, screen);
                    for widget in &laid.widgets {
                        let Rect { x, y, w, h } = widget.rect;
                        let what = format!(
                            "{:?} {:?} {tool:?} {screen:?} touch {touch}",
                            menu.view, widget.label
                        );
                        assert!(x >= -0.01 && y >= -0.01, "{what}");
                        assert!(
                            x + w <= screen.0 + 0.01 && y + h <= screen.1 + 0.01,
                            "{what} {:?}",
                            widget.rect
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn nothing_the_player_can_press_overlaps_something_else() {
    for screen in SCREENS {
        for touch in [false, true] {
            for menu in views() {
                for tool in MakerTool::ALL {
                    let laid = laid(&menu, &brush_with(tool), touch, true, screen);
                    let pieces: Vec<&Widget> = laid
                        .widgets
                        .iter()
                        .filter(|widget| widget.look != Look::Panel)
                        .collect();
                    for (index, first) in pieces.iter().enumerate() {
                        for second in &pieces[index + 1..] {
                            assert!(
                                !first.rect.overlaps(&second.rect),
                                "{:?} and {:?} on {screen:?} touch {touch} {:?} {tool:?}",
                                first.label,
                                second.label,
                                menu.view
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn what_the_player_presses_is_big_enough_for_a_finger() {
    for screen in SCREENS {
        for menu in views() {
            for tool in MakerTool::ALL {
                let laid = laid(&menu, &brush_with(tool), true, true, screen);
                for widget in laid.widgets.iter().filter(|widget| acts(widget)) {
                    let (minimum_height, minimum_width) = if widget.look == Look::Key {
                        (34.0, 26.0)
                    } else {
                        (36.0, 36.0)
                    };
                    assert!(
                        widget.rect.h >= minimum_height && widget.rect.w >= minimum_width,
                        "{:?} is {:?} on {screen:?}",
                        widget.label,
                        widget.rect
                    );
                }
            }
        }
    }
}

#[test]
fn the_panel_docks_right_on_a_wide_window_and_is_a_sheet_on_a_tall_one() {
    let dock = panel_rect(1440.0, 900.0);
    assert!(dock.x > 1440.0 / 2.0 && dock.h > 800.0);
    let sheet = panel_rect(390.0, 844.0);
    assert!(sheet.w > 350.0 && sheet.y + sheet.h > 800.0 && sheet.y > 100.0);
    let landscape_phone = panel_rect(844.0, 390.0);
    assert!(landscape_phone.x > 844.0 / 2.0);
}

#[test]
fn the_tools_tab_lists_every_tool_and_undo() {
    let laid = laid(&views()[0], &MAKER_BRUSH, false, true, (1440.0, 900.0));
    for tool in MakerTool::ALL {
        assert!(
            laid.widgets
                .iter()
                .any(|widget| widget.action == Action::Tool(tool))
        );
    }
    assert!(
        laid.widgets
            .iter()
            .any(|widget| widget.action == Action::Undo)
    );
}

#[test]
fn only_the_tool_in_hand_is_lit_and_none_before_one_is_taken() {
    let lit = |armed| {
        laid(&views()[0], &MAKER_BRUSH, false, armed, (1440.0, 900.0))
            .widgets
            .iter()
            .filter(|widget| widget.on && matches!(widget.action, Action::Tool(_)))
            .count()
    };
    assert_eq!(lit(true), 1);
    assert_eq!(lit(false), 0);
}

#[test]
fn the_choices_follow_the_tool_in_hand() {
    let count = |tool, wanted: fn(&Action) -> bool| {
        laid(&views()[0], &brush_with(tool), false, true, (1440.0, 900.0))
            .widgets
            .iter()
            .filter(|widget| wanted(&widget.action))
            .count()
    };
    assert_eq!(
        count(MakerTool::Surface, |action| matches!(
            action,
            Action::Surface(_)
        )),
        6
    );
    assert_eq!(
        count(MakerTool::Tint, |action| matches!(action, Action::Tint(_))),
        5
    );
    assert_eq!(
        count(MakerTool::Top, |action| matches!(action, Action::Top(_))),
        5
    );
    assert_eq!(
        count(MakerTool::Raise, |action| matches!(
            action,
            Action::Surface(_)
        )),
        0
    );
}

#[test]
fn the_settings_group_the_light_the_world_and_the_readout() {
    let laid = laid(&views()[1], &MAKER_BRUSH, false, true, (1440.0, 900.0));
    let phases = laid
        .widgets
        .iter()
        .filter(|widget| matches!(widget.action, Action::Phase(_)))
        .count();
    assert_eq!(phases, 8);
    for action in [Action::Terrain, Action::Jetpack, Action::Overlay] {
        assert!(laid.widgets.iter().any(|widget| widget.action == action));
    }
    assert!(
        !laid
            .widgets
            .iter()
            .any(|widget| widget.action == Action::FingerPaints)
    );
}

#[test]
fn the_finger_switch_is_only_for_touch_screens() {
    let laid = laid(&views()[1], &MAKER_BRUSH, true, true, (390.0, 844.0));
    let finger = laid
        .widgets
        .iter()
        .find(|widget| widget.action == Action::FingerPaints)
        .expect("a touch screen offers it");
    assert!(finger.on);
}

#[test]
fn the_switches_and_the_light_show_the_settings_as_they_stand() {
    let catalog = catalog();
    let brush = MAKER_BRUSH;
    let content = Content {
        brush: &brush,
        catalog: &catalog,
        counts: Counts { tints: 1, tops: 0 },
        settings: Settings {
            phase: Some(BakePhase::Night),
            jetpack: true,
            terrain: false,
            overlay: true,
            finger_paints: false,
        },
        touch: false,
        armed: true,
        backpack: false,
        raiding: false,
        night: false,
    };
    let laid = lay_out(&views()[1], &content, (1440.0, 900.0));
    let on = |action| {
        laid.widgets
            .iter()
            .find(|widget| widget.action == action)
            .is_some_and(|widget| widget.on)
    };
    assert!(on(Action::Phase(Some(BakePhase::Night))));
    assert!(!on(Action::Phase(None)));
    assert!(on(Action::Jetpack) && on(Action::Overlay) && !on(Action::Terrain));
}

fn tiles(laid: &Laid) -> Vec<&Widget> {
    laid.widgets
        .iter()
        .filter(|widget| matches!(widget.action, Action::Blueprint(_)))
        .collect()
}

#[test]
fn the_picker_shows_a_preview_for_each_result_and_pages_the_rest() {
    let menu = Menu {
        view: View::Picker,
        ..views()[0].clone()
    };
    let first = laid(&menu, &MAKER_BRUSH, false, true, (1440.0, 900.0));
    let shown = tiles(&first);
    assert!(!shown.is_empty() && shown.len() < 60);
    assert!(shown.iter().all(|tile| tile.sprite.is_some()));
    assert!(first.pages > 1);
    let second = laid(
        &Menu {
            page: 1,
            ..menu.clone()
        },
        &MAKER_BRUSH,
        false,
        true,
        (1440.0, 900.0),
    );
    assert_ne!(tiles(&first)[0].action, tiles(&second)[0].action);
    let every = (0..first.pages)
        .map(|page| {
            let page = laid(
                &Menu {
                    page,
                    ..menu.clone()
                },
                &MAKER_BRUSH,
                false,
                true,
                (1440.0, 900.0),
            );
            tiles(&page).len()
        })
        .sum::<usize>();
    assert_eq!(every, 60);
}

#[test]
fn a_search_narrows_the_picker_and_a_category_does_too() {
    let base = Menu {
        view: View::Picker,
        ..views()[0].clone()
    };
    let screen = (1440.0, 900.0);
    let searched = Menu {
        search: "house_1".to_owned(),
        ..base.clone()
    };
    let found = laid(&searched, &MAKER_BRUSH, false, true, screen);
    assert_eq!(tiles(&found).len(), 11);
    let by_category = Menu {
        category: Some(1),
        ..base.clone()
    };
    let trees = laid(&by_category, &MAKER_BRUSH, false, true, screen);
    assert!(
        tiles(&trees)
            .iter()
            .all(|tile| tile.label.starts_with("Tree"))
    );
    let nothing = Menu {
        search: "zzz".to_owned(),
        ..base
    };
    let none = laid(&nothing, &MAKER_BRUSH, false, true, screen);
    assert!(tiles(&none).is_empty());
    assert!(
        none.widgets
            .iter()
            .any(|widget| widget.label == "Nothing with that name")
    );
}

#[test]
fn the_entity_in_hand_is_the_lit_tile() {
    let menu = Menu {
        view: View::Picker,
        ..views()[0].clone()
    };
    let brush = MakerBrush {
        tool: MakerTool::Place,
        blueprint: 2,
        ..MAKER_BRUSH
    };
    let shown = laid(&menu, &brush, false, true, (1440.0, 900.0));
    let lit: Vec<&Widget> = tiles(&shown).into_iter().filter(|tile| tile.on).collect();
    assert_eq!(lit.len(), 1);
    assert_eq!(lit[0].action, Action::Blueprint(2));
}

#[test]
fn the_on_screen_keyboard_is_for_touch_screens_with_the_field_focused() {
    let typing = &views()[3];
    let keys = |touch| {
        laid(typing, &MAKER_BRUSH, touch, true, (390.0, 844.0))
            .widgets
            .iter()
            .filter(|widget| matches!(widget.look, Look::Key | Look::KeyAccent))
            .count()
    };
    assert_eq!(keys(false), 0);
    // Ten digits, ten letters of the top row, nine of the second and `_`, seven and delete,
    // then clear, space and done.
    assert_eq!(keys(true), 10 + 10 + 10 + 7 + 1 + 3);
}

#[test]
fn the_keyboard_types_what_it_says_and_ends_with_done() {
    let laid = laid(&views()[3], &MAKER_BRUSH, true, true, (390.0, 844.0));
    for letter in ['q', 'a', 'z', '1', '_', ' '] {
        assert!(
            laid.widgets
                .iter()
                .any(|widget| widget.action == Action::Type(letter)),
            "{letter:?}"
        );
    }
    for action in [Action::Backspace, Action::ClearSearch, Action::DoneTyping] {
        assert!(laid.widgets.iter().any(|widget| widget.action == action));
    }
}

#[test]
fn a_short_panel_puts_the_category_beside_the_field_and_drops_the_detail() {
    let picker = &views()[2];
    let tall = laid(picker, &MAKER_BRUSH, false, true, (1440.0, 900.0));
    let short = laid(picker, &MAKER_BRUSH, false, true, (844.0, 390.0));
    let chips = |laid: &Laid| {
        laid.widgets
            .iter()
            .filter(|widget| matches!(widget.action, Action::Category(_) | Action::NextCategory))
            .count()
    };
    assert_eq!(chips(&tall), 7);
    assert_eq!(chips(&short), 1);
    assert!(!tiles(&short).is_empty());
}

#[test]
fn typing_keeps_letters_digits_space_and_underscore_in_lowercase() {
    let mut menu = Menu::default();
    for letter in "Tree_2 é!?\n".chars() {
        menu.push_char(letter);
    }
    assert_eq!(menu.search, "tree_2 é");
    menu.pop_char();
    assert_eq!(menu.search, "tree_2 ");
    for _ in 0..40 {
        menu.push_char('a');
    }
    assert_eq!(menu.search.chars().count(), 24);
}

#[test]
fn a_new_search_goes_back_to_the_first_page() {
    let mut menu = Menu {
        page: 3,
        ..Menu::default()
    };
    menu.push_char('a');
    assert_eq!(menu.page, 0);
    menu.page = 2;
    menu.pop_char();
    assert_eq!(menu.page, 0);
}

#[test]
fn closing_puts_the_keyboard_and_the_picker_away() {
    let mut menu = Menu::default();
    menu.open_picker();
    menu.typing = true;
    menu.close();
    assert_eq!(
        (menu.open, menu.typing, menu.view),
        (false, false, View::Tab)
    );
}

#[test]
fn the_panel_eats_a_press_but_a_closed_editor_lets_the_world_through() {
    let open = laid(&views()[0], &MAKER_BRUSH, false, true, (1440.0, 900.0));
    let panel = open.widgets[0].rect;
    assert!(covers(
        &open.widgets,
        panel.x + 3.0,
        panel.y + panel.h - 3.0
    ));
    assert!(!covers(&open.widgets, 10.0, 450.0));
    let closed = laid(
        &Menu::default(),
        &MAKER_BRUSH,
        false,
        false,
        (1440.0, 900.0),
    );
    assert!(covers(&closed.widgets, 1440.0 - 40.0, 40.0));
    assert!(!covers(&closed.widgets, 700.0, 450.0));
}

#[test]
fn the_topmost_widget_under_a_point_answers() {
    let open = laid(&views()[0], &MAKER_BRUSH, false, true, (1440.0, 900.0));
    let undo = open
        .widgets
        .iter()
        .find(|widget| widget.action == Action::Undo)
        .unwrap();
    let at = widget_at(&open.widgets, undo.rect.x + 4.0, undo.rect.y + 4.0).unwrap();
    assert_eq!(at.action, Action::Undo);
}

#[test]
fn the_rectangles_a_touch_cannot_walk_through_follow_what_is_open() {
    let open = laid(&views()[0], &MAKER_BRUSH, true, true, (390.0, 844.0));
    assert_eq!(blocked(&open.widgets, true), vec![open.widgets[0].rect]);
    let closed = laid(
        &Menu::default(),
        &brush_with(MakerTool::Raise),
        true,
        true,
        (390.0, 844.0),
    );
    assert_eq!(blocked(&closed.widgets, false).len(), closed.widgets.len());
}

#[test]
fn the_labels_come_from_the_catalog() {
    assert_eq!(tool_label(MakerTool::Place), "Place");
    assert_eq!(surface_label(TerrainMaterial::Water), "Water");
}

#[test]
fn a_seed_is_a_number_or_the_hash_of_a_word() {
    assert_eq!(seed_from_text(""), None);
    assert_eq!(seed_from_text("  "), None);
    assert_eq!(seed_from_text("12345"), Some(12345));
    assert_eq!(seed_from_text("armada"), seed_from_text("ARMADA"));
    assert_ne!(seed_from_text("armada"), seed_from_text("armadas"));
    assert!(seed_from_text("99999999999999999999999").is_some());
}

#[test]
fn the_seed_field_takes_its_own_keys_and_keeps_the_search() {
    let mut menu = Menu {
        on_seed: true,
        ..Menu::default()
    };
    for letter in "A 7!".chars() {
        menu.push_char(letter);
    }
    assert_eq!(menu.seed, "a7");
    assert!(menu.search.is_empty());
    menu.pop_char();
    assert_eq!(menu.seed, "a");
    for _ in 0..40 {
        menu.push_char('1');
    }
    assert_eq!(menu.seed.chars().count(), 20);
}

#[test]
fn the_world_tab_offers_the_seed_a_random_one_and_start() {
    let menu = Menu {
        open: true,
        tab: Tab::World,
        ..Menu::default()
    };
    let laid = laid(
        &menu,
        &brush_with(MakerTool::Raise),
        false,
        true,
        (1024.0, 768.0),
    );
    let has = |action| laid.widgets.iter().any(|widget| widget.action == action);
    assert!(has(Action::FocusSeed) && has(Action::RandomSeed) && has(Action::StartWorld));
}

#[test]
fn the_keyboard_serves_the_seed_field_on_touch() {
    let menu = Menu {
        open: true,
        tab: Tab::World,
        typing: true,
        on_seed: true,
        ..Menu::default()
    };
    let laid = laid(
        &menu,
        &brush_with(MakerTool::Raise),
        true,
        true,
        (390.0, 844.0),
    );
    assert!(laid.widgets.iter().any(|w| w.action == Action::Type('7')));
    assert!(!laid.widgets.iter().any(|w| w.action == Action::StartWorld));
}

#[test]
fn the_world_tab_can_play_or_edit_the_seed() {
    let menu = Menu {
        open: true,
        tab: Tab::World,
        ..Menu::default()
    };
    let laid = laid(
        &menu,
        &brush_with(MakerTool::Raise),
        false,
        true,
        (390.0, 844.0),
    );
    let has = |action| laid.widgets.iter().any(|widget| widget.action == action);
    assert!(has(Action::StartWorld) && has(Action::EditWorld));
}

#[test]
fn the_raids_tab_sets_the_wave_the_crowd_and_who_comes_before_calling() {
    let menu = Menu {
        open: true,
        tab: Tab::Raids,
        ..Menu::default()
    };
    let laid = laid(
        &menu,
        &brush_with(MakerTool::Raise),
        false,
        true,
        (390.0, 844.0),
    );
    let has = |action| laid.widgets.iter().any(|widget| widget.action == action);
    assert!(has(Action::RaidWave(-1)) && has(Action::RaidWave(1)));
    assert!(has(Action::RaidCrowd(-CROWD_STEP)) && has(Action::RaidCrowd(CROWD_STEP)));
    assert!(
        RAIDER_KINDS
            .into_iter()
            .all(|kind| has(Action::RaidKind(kind)))
    );
    assert!(has(Action::RaidCall) && has(Action::RaidStop));
    let call = laid
        .widgets
        .iter()
        .find(|widget| widget.action == Action::RaidCall)
        .expect("the call button");
    assert!(!call.on, "nothing is under way yet");
}

#[test]
fn the_gear_sits_left_of_the_backpack_when_the_hud_has_one() {
    let width = 1280.0;
    let clear = gear_rect(width, false);
    let beside = gear_rect(width, true);
    // The HUD's backpack: 56 px square at a 20 px margin from the corner.
    let backpack = Rect::new(width - 20.0 - 56.0, 20.0, 56.0, 56.0);
    assert!(clear.overlaps(&backpack), "that is the overlap being fixed");
    assert!(!beside.overlaps(&backpack));
    assert!(beside.x + beside.w <= backpack.x);
}
