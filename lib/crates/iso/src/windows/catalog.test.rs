use super::*;

const SAMPLE: &str = r#"{"schemaVersion":1,"voxelsPerTile":128,"voxelsPerBlock":85,
"entities":{"house/block_a":{"tiles":[1,1,2],"openings":[
{"kind":"window","at":[0.0,42.5,34.0],"face":"y","size":[10.0,12.0]},
{"kind":"door","at":[42.5,0.0,14.0],"face":"x","size":[14.0,28.0]}]}}}"#;

#[test]
fn finds_the_windows_of_a_sprite() {
    let catalog = parse_windows(SAMPLE).unwrap();
    let windows = catalog.of_sprite("/assets/house/block_a.png");
    assert_eq!(windows.len(), 2);
    assert!((windows[0].height - 0.4).abs() < 1e-9);
    assert!((windows[0].width - 10.0 / 128.0).abs() < 1e-9);
    assert!((windows[0].tall - 12.0 / 85.0).abs() < 1e-9);
    assert!(!windows[0].door && windows[1].door);
    assert!(catalog.of_sprite("/assets/house/other.png").is_empty());
}

#[test]
fn puts_the_window_on_the_grid_like_the_parts_do() {
    let catalog = parse_windows(SAMPLE).unwrap();
    let at = catalog.of_sprite("house/block_a")[0].at;
    assert!((at.x + 42.5 / 128.0).abs() < 1e-9);
    assert!(at.y.abs() < 1e-9);
}

#[test]
fn rejects_other_units() {
    let json = SAMPLE.replace("128", "64");
    assert!(matches!(parse_windows(&json), Err(WindowsError::Units)));
}

#[test]
fn ships_windows_for_the_buildings() {
    let catalog =
        parse_windows(include_str!("../../../../content/json/entity-windows.json")).unwrap();
    assert!(!catalog.is_empty());
}

#[test]
fn light_goes_out_of_the_wall_it_is_pressed_on() {
    let catalog = parse_windows(SAMPLE).unwrap();
    let openings = catalog.of_sprite("house/block_a");
    assert_eq!(openings[0].out, GridPoint { x: -1.0, y: 0.0 });
    assert_eq!(openings[1].out, GridPoint { x: 0.0, y: -1.0 });
}
