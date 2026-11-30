//! Tests for the UI event contract.

use super::*;

#[derive(Default)]
struct Log(Vec<UiEvent>);

impl UiService for Log {
    fn push(&mut self, event: UiEvent) {
        self.0.push(event);
    }
}

#[test]
fn a_sink_receives_the_events_in_order() {
    let mut log = Log::default();
    log.push(UiEvent::Message { text: "hi".into() });
    log.push(UiEvent::ChunkDiscovered { cx: 1, cy: -2 });
    assert_eq!(
        log.0,
        vec![
            UiEvent::Message { text: "hi".into() },
            UiEvent::ChunkDiscovered { cx: 1, cy: -2 },
        ]
    );
}

#[test]
fn events_compare_by_their_content() {
    assert_ne!(
        UiEvent::ChunkDiscovered { cx: 0, cy: 0 },
        UiEvent::ChunkDiscovered { cx: 0, cy: 1 }
    );
}
