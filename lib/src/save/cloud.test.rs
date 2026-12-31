use super::*;

#[test]
fn the_pages_codes_read_as_off_anonymous_or_linked() {
    assert_eq!(status_of(0), CloudStatus::Off);
    assert_eq!(status_of(1), CloudStatus::Anonymous);
    assert_eq!(status_of(2), CloudStatus::Linked);
    assert_eq!(status_of(-3), CloudStatus::Off);
}

#[test]
fn a_native_run_has_no_online_save() {
    assert_eq!(cloud_status(), CloudStatus::Off);
}
