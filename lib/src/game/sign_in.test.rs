use super::*;

#[test]
fn the_dialog_comes_up_once_for_an_anonymous_online_save() {
    assert!(should_offer(true, false, CloudStatus::Anonymous));
    assert!(!should_offer(true, true, CloudStatus::Anonymous));
}

#[test]
fn it_never_comes_up_without_a_saving_run_or_an_anonymous_account() {
    assert!(!should_offer(false, false, CloudStatus::Anonymous));
    assert!(!should_offer(true, false, CloudStatus::Off));
    assert!(!should_offer(true, false, CloudStatus::Linked));
}
