//! Tests for the HUD frame data.

use super::*;

fn stack(count: u32) -> UiStack {
    UiStack {
        item: "wood".into(),
        name: "Wood".into(),
        count,
        rarity: ItemRarity::Common,
    }
}

#[test]
fn a_stack_compares_by_what_it_holds() {
    assert_eq!(stack(2), stack(2));
    assert_ne!(stack(2), stack(3));
}

#[test]
fn a_frame_clones_with_its_slots_and_progress() {
    let frame = UiFrame {
        visible: true,
        touch: false,
        slots: vec![Some(stack(1)), None],
        tools: vec![UiTool {
            icon: "flint_axe".into(),
            name: "Axe".into(),
            tier: 1,
            count: 1,
        }],
        progress: Some(0.5),
        progress_at: Some((10.0, 20.0)),
        progress_name: Some("Oak".into()),
        action: Some(UiAction {
            tool: "flint_axe".into(),
            verb: "Chop".into(),
        }),
        note: None,
    };
    assert_eq!(frame.clone(), frame);
    assert_eq!(frame.slots.len(), 2);
}

#[test]
fn a_gain_names_its_slot() {
    let gain = UiGain {
        slot: 3,
        item: "wood".into(),
        name: "Wood".into(),
        amount: 2,
        x: 0.5,
        y: 0.5,
    };
    assert_eq!(gain.clone().slot, 3);
}
