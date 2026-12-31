use super::*;

fn centre(rect: Rect) -> (f32, f32) {
    (rect.center().x, rect.center().y)
}

#[test]
fn the_dialog_fits_a_small_screen_and_keeps_its_buttons_inside() {
    for (width, height) in [(1280.0, 720.0), (640.0, 360.0), (320.0, 300.0)] {
        let layout = sign_in_layout(width, height);
        assert!(layout.panel.x >= 0.0 && layout.panel.right() <= width);
        assert!(layout.panel.y >= 0.0 && layout.panel.bottom() <= height);
        assert!(layout.google.bottom() <= layout.later.y);
        assert!(layout.later.bottom() <= layout.panel.bottom());
        assert!(layout.title.bottom() <= layout.body.y);
    }
}

#[test]
fn a_point_on_a_button_picks_it_and_one_elsewhere_picks_nothing() {
    let layout = sign_in_layout(1280.0, 720.0);
    let (x, y) = centre(layout.google);
    assert_eq!(sign_in_at(&layout, x, y), Some(SignInChoice::Google));
    let (x, y) = centre(layout.later);
    assert_eq!(sign_in_at(&layout, x, y), Some(SignInChoice::Later));
    assert_eq!(sign_in_at(&layout, 1.0, 1.0), None);
}

#[test]
fn a_press_counts_only_when_it_began_and_ended_on_the_same_button() {
    let layout = sign_in_layout(1280.0, 720.0);
    let google = centre(layout.google);
    let later = centre(layout.later);
    let mut picker = SignInPicker::default();
    assert_eq!(picker.settle(&layout, Some(google), None), None);
    assert_eq!(
        picker.settle(&layout, None, Some(google)),
        Some(SignInChoice::Google)
    );
    picker.settle(&layout, Some(google), None);
    assert_eq!(picker.settle(&layout, None, Some(later)), None);
    assert_eq!(picker.settle(&layout, None, Some(later)), None);
}
