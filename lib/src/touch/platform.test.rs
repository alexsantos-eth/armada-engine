#[test]
#[cfg(not(target_arch = "wasm32"))]
fn native_builds_report_a_fine_pointer() {
    assert!(!super::coarse_pointer());
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn native_builds_never_wait_for_audio() {
    assert!(super::audio_unlocked());
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn native_builds_have_no_intro_to_wait_for() {
    super::intro_start();
    super::reveal_intro();
    super::loading_done();
    assert!(super::intro_ready());
    assert!(super::intro_finished());
}
