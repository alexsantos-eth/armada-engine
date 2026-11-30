//! Tests for the disk side of a scripted run: the folders and the report.

use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("armada-drive-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn the_report_is_written_with_its_folders() {
    let dir = scratch("nested");
    let path = dir.join("a").join("b").join("report.json");
    save_report(&path, "{\"ok\":true}").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{\"ok\":true}");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn writing_the_report_again_replaces_it() {
    let dir = scratch("again");
    let path = dir.join("report.json");
    save_report(&path, "first").unwrap();
    save_report(&path, "second").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "second");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_folder_that_cannot_be_made_is_reported_not_raised() {
    let dir = scratch("blocked");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("file");
    std::fs::write(&file, "x").unwrap();
    let reason = save_report(&file.join("report.json"), "{}").unwrap_err();
    assert!(reason.contains("could not make"), "{reason}");
    write_report(&file.join("report.json"), "{}");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_path_without_a_folder_needs_none_made() {
    assert!(make_parent(Path::new("report.json")).is_ok());
    assert!(make_parent(Path::new("")).is_ok());
}
