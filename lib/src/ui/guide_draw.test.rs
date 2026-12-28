use super::*;

#[test]
fn it_fits_a_phone_and_keeps_its_parts_apart() {
    for (width, height) in [(320.0, 568.0), (390.0, 844.0), (1280.0, 720.0)] {
        let wide = text_room(width);
        let layout = chip_layout((width, height), (wide, 42.0));
        assert!(layout.panel.x >= MARGIN - 0.1 && layout.panel.right() <= width - MARGIN + 0.1);
        assert!(layout.panel.bottom() <= height - MARGIN + 0.1);
        assert!(layout.icon.right() < layout.text.x && layout.text.right() < layout.close.x);
        assert!(layout.close.right() < layout.panel.right());
    }
}

#[test]
fn it_comes_up_and_stays() {
    assert!(rise_of(0.0) > rise_of(100.0));
    assert_eq!(rise_of(RISE_MS), 0.0);
    assert_eq!(rise_of(9000.0), 0.0);
}
