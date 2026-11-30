use super::is_deferred;

#[test]
fn the_sheets_of_the_first_frame_load_at_boot() {
    for name in ["idle", "walk", "jump", "jetpack"] {
        assert!(!is_deferred(&format!(
            "content/images/player-16_{name}.png"
        )));
    }
}

#[test]
fn the_rarer_player_sheets_wait() {
    for name in ["chop_bone_axe", "gather", "flip", "swim", "climb"] {
        assert!(is_deferred(&format!("content/images/player-16_{name}.png")));
    }
}

#[test]
fn creatures_and_the_atlas_load_at_boot() {
    for path in ["content/images/crab_walk.png", "content/images/atlas.png"] {
        assert!(!is_deferred(path));
    }
}
