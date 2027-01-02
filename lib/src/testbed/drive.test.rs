use super::*;
use iso::services::AudioService;

#[test]
fn a_report_says_what_was_heard() {
    let mut audio = MacroquadAudio::default();
    let silent = heard(&audio);
    assert_eq!(silent["sounds"], serde_json::json!([]));
    assert_eq!(silent["ambience"], serde_json::json!({}));

    audio.set_ambient(AmbientLoop::Wind, 0.25);
    let windy = heard(&audio);
    assert_eq!(windy["ambience"], serde_json::json!({ "Wind": 0.25 }));
}
